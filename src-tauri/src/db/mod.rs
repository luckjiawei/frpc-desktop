pub mod app_config_repo;
pub mod cloudflared_repo;
pub mod config_import;
pub mod nedb_import;
pub mod proxy_repo;
pub mod server_repo;
pub mod tunnel_repo;
pub mod version_repo;

use app_config_repo::AppConfigRepository;

use rusqlite::Connection;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const MIGRATION_001: &str = include_str!("../../migrations/001_initial_schema.sql");
pub const MIGRATION_002: &str = include_str!("../../migrations/002_tls2raw_plugin.sql");
pub const MIGRATION_003: &str = include_str!("../../migrations/003_custom_frpc_path.sql");
pub const MIGRATION_004: &str = include_str!("../../migrations/004_multi_tunnel.sql");
pub const MIGRATION_005: &str = include_str!("../../migrations/005_cloudflared_tunnel.sql");
pub const MIGRATION_006: &str = include_str!("../../migrations/006_transport_defaults.sql");

/// Decode a JSON column without discarding the whole object when one field
/// has an unexpected shape (e.g. `null` or a value written by Electron 1.x).
/// Nulls fall back to field defaults; fields that still fail are dropped
/// individually and the remaining stored values are kept.
pub fn from_json_lenient<T: DeserializeOwned + Default>(raw: &str) -> T {
    let mut value: Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => {
            log::warn!("Invalid JSON column, using defaults: {}", e);
            return T::default();
        }
    };
    strip_nulls(&mut value);

    if let Ok(parsed) = serde_json::from_value::<T>(value.clone()) {
        return parsed;
    }

    let Value::Object(stored) = value else {
        return T::default();
    };
    let mut kept = Map::new();
    for (key, field) in stored {
        let mut trial = kept.clone();
        trial.insert(key.clone(), field);
        if serde_json::from_value::<T>(Value::Object(trial.clone())).is_ok() {
            kept = trial;
        } else {
            log::warn!("Ignoring incompatible JSON field: {}", key);
        }
    }
    serde_json::from_value(Value::Object(kept)).unwrap_or_default()
}

fn strip_nulls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|_, v| !v.is_null());
            map.values_mut().for_each(strip_nulls);
        }
        Value::Array(items) => {
            items.retain(|v| !v.is_null());
            items.iter_mut().for_each(strip_nulls);
        }
        _ => {}
    }
}

#[derive(Clone)]
pub struct DbManager {
    conn: Arc<Mutex<Connection>>,
    db_path: PathBuf,
}

impl DbManager {
    pub fn init<P: AsRef<Path>>(storage_dir: P) -> anyhow::Result<Self> {
        let dir = storage_dir.as_ref();
        if !dir.exists() {
            fs::create_dir_all(dir)?;
        }
        let db_path = dir.join("frpc-desktop.sqlite3");
        let mut conn = Connection::open(&db_path)?;

        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )?;

        // Run migrations
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS t_frpcd_schema_migrations (
                version INTEGER CONSTRAINT pk_t_frpcd_schema_migrations PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at TEXT NOT NULL
             );",
        )?;

        let applied_versions: Vec<i64> = {
            let mut stmt =
                conn.prepare("SELECT version FROM t_frpcd_schema_migrations ORDER BY version")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.filter_map(|r| r.ok()).collect()
        };

        if !applied_versions.contains(&1) {
            conn.execute_batch(MIGRATION_001)?;
            conn.execute(
                "INSERT INTO t_frpcd_schema_migrations (version, name, applied_at) VALUES (1, '001_initial_schema', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
                [],
            )?;
        }

        if !applied_versions.contains(&2) {
            conn.execute_batch(MIGRATION_002)?;
            conn.execute(
                "INSERT INTO t_frpcd_schema_migrations (version, name, applied_at) VALUES (2, '002_tls2raw_plugin', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
                [],
            )?;
        }

        if !applied_versions.contains(&3) {
            conn.execute_batch(MIGRATION_003)?;
            conn.execute(
                "INSERT INTO t_frpcd_schema_migrations (version, name, applied_at) VALUES (3, '003_custom_frpc_path', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
                [],
            )?;
        }

        if !applied_versions.contains(&4) {
            Self::run_table_rebuild_migration(&mut conn, 4, "004_multi_tunnel", MIGRATION_004)?;
        }

        if !applied_versions.contains(&5) {
            Self::run_table_rebuild_migration(
                &mut conn,
                5,
                "005_cloudflared_tunnel",
                MIGRATION_005,
            )?;
        }

        if !applied_versions.contains(&6) {
            conn.execute_batch(MIGRATION_006)?;
            conn.execute(
                "INSERT INTO t_frpcd_schema_migrations (version, name, applied_at) VALUES (6, '006_transport_defaults', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
                [],
            )?;
        }

        // Electron <= 1.2.6 stored data in NeDB; keep the files on failure so
        // the import can be retried on the next start.
        let nedb_imported = match nedb_import::import_if_needed(&mut conn, dir) {
            Ok(imported) => imported,
            Err(e) => {
                log::error!("NeDB import failed, original files kept: {}", e);
                false
            }
        };

        // The guide flag used to live in webview localStorage, which does not
        // survive the Electron -> Tauri upgrade; don't replay it for existing users.
        let existing_install = applied_versions.contains(&1) || nedb_imported;
        if existing_install && !AppConfigRepository::is_guide_completed(&conn).unwrap_or(false) {
            let _ = AppConfigRepository::save_guide_completed(&conn);
        }

        // Initialize settings only if the migrated default tunnel still exists.
        // get_server_config must not restore a tunnel deleted by the user.
        let _ =
            server_repo::ServerRepository::get_server_config(&conn, tunnel_repo::DEFAULT_TUNNEL_ID);

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path,
        })
    }

    /// Runs a migration that rebuilds tables. SQLite ignores
    /// `PRAGMA foreign_keys` inside a transaction, so it is switched off first
    /// and the result is verified with `foreign_key_check` before committing.
    fn run_table_rebuild_migration(
        conn: &mut Connection,
        version: i64,
        name: &str,
        sql: &str,
    ) -> anyhow::Result<()> {
        conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
        let result = (|| -> anyhow::Result<()> {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            let violations: i64 =
                tx.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
                    r.get(0)
                })?;
            if violations > 0 {
                anyhow::bail!(
                    "Migration {} left {} foreign key violations",
                    name,
                    violations
                );
            }
            tx.execute(
                "INSERT INTO t_frpcd_schema_migrations (version, name, applied_at) VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
                rusqlite::params![version, name],
            )?;
            tx.commit()?;
            Ok(())
        })();
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        result
    }

    pub fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("Failed to lock db connection")
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::proxy_repo::ProxyRepository;
    use crate::db::server_repo::ServerRepository;
    use crate::db::tunnel_repo::TunnelRepository;
    use crate::db::version_repo::VersionRepository;
    use crate::downloader::VersionManager;
    use crate::models::FrpcProxy;
    use crate::models::TransportConfig;

    /// Build a database exactly as Electron v1.2.7 left it (only migration 001,
    /// recorded without the numeric prefix, rows written by its repositories)
    /// and make sure Tauri upgrades and reads it back without losing anything.
    #[test]
    fn opens_electron_v1_2_7_database_without_data_loss() {
        let dir = std::env::temp_dir().join(format!("frpc_legacy_db_{}", uuid::Uuid::new_v4()));
        let db_dir = dir.join("db");
        let version_dir = dir
            .join(format!("{:x}", md5::compute("frpc")))
            .join("v0.61.0");
        fs::create_dir_all(&db_dir).unwrap();
        fs::create_dir_all(&version_dir).unwrap();
        let legacy_bin_name = if cfg!(target_os = "windows") {
            format!("{:x}.exe", md5::compute("frpc"))
        } else {
            format!("{:x}", md5::compute("frpc"))
        };
        fs::write(version_dir.join(&legacy_bin_name), b"bin").unwrap();

        {
            let conn = Connection::open(db_dir.join("frpc-desktop.sqlite3")).unwrap();
            conn.execute_batch(MIGRATION_001).unwrap();
            conn.execute_batch(
                "INSERT INTO t_frpcd_schema_migrations VALUES
                   (1, 'initial_schema', '2026-01-01T00:00:00.000Z');",
            )
            .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_servers (
                   id, frpc_version, multiuser, user, server_addr, server_port,
                   login_fail_exit, udp_packet_size, auth_json, log_json,
                   web_server_json, transport_json, metadatas_json
                 ) VALUES ('1', 160000001, 0, 'u', 'frps.example.com', 7001, 1, 1500,
                   '{\"method\":\"token\",\"token\":\"example-token\"}',
                   '{\"to\":\"\",\"level\":\"debug\",\"maxDays\":7,\"disablePrintColor\":false}',
                   '{\"addr\":\"127.0.0.1\",\"port\":57400,\"user\":\"\",\"password\":\"\",\"pprofEnable\":false}',
                   ?1, '{\"token\":\"\"}')",
                [r#"{"dialServerTimeout":10,"dialServerKeepalive":7200,"poolCount":0,
                    "tcpMux":true,"tcpMuxKeepaliveInterval":30,"protocol":"tcp",
                    "connectServerLocalIP":"10.0.0.2","proxyURL":"http://proxy.example.com:8080",
                    "tls":{"enable":true,"certFile":"","keyFile":"","trustedCaFile":"",
                           "serverName":null,"disableCustomTLSFirstByte":true},
                    "heartbeatInterval":null,"heartbeatTimeout":90}"#],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_proxies (id, name, type, local_ip, local_port, remote_port,
                   transport_json)
                 VALUES ('p1', 'web', 'tcp', '127.0.0.1', '8080', '6000',
                   '{\"useEncryption\":true,\"useCompression\":false,\"proxyProtocolVersion\":null}')",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_versions (id, github_release_id, github_asset_id,
                   github_created_at, name, asset_name, browser_download_url, downloaded, local_path)
                 VALUES ('v1', 160000001, 1, '2026-01-01T00:00:00Z', 'v0.61.0',
                   'frp_0.61.0.tar.gz', 'https://example.com/frp.tar.gz', 1, ?1)",
                [version_dir.to_str().unwrap()],
            )
            .unwrap();
            conn.execute_batch(
                "INSERT INTO t_frpcd_app_config (id, namespace, config_key, value_type, config_value)
                 VALUES ('c1', 'desktop', 'launch_at_startup', 'boolean', 'true'),
                        ('c2', 'desktop', 'language', 'string', 'zh-CN'),
                        ('c3', 'migration', 'nedb_v2_imported', 'boolean', 'true');",
            )
            .unwrap();
        }

        let db = DbManager::init(&db_dir).unwrap();
        let conn = db.conn();

        let server = ServerRepository::get_server_config(&conn, "1").unwrap();
        assert_eq!(server.server_addr, "frps.example.com");
        assert_eq!(server.server_port, 7001);
        assert_eq!(server.frpc_version, Some(160000001));
        assert_eq!(server.auth.token, "example-token");
        assert_eq!(server.log.level, "debug");
        assert_eq!(server.log.max_days, 7);
        assert!(server.web_server.enable);
        assert_eq!(server.transport.connect_server_local_ip, "10.0.0.2");
        assert_eq!(server.transport.proxy_url, "http://proxy.example.com:8080");
        assert!(server.transport.tls.enable);
        assert!(server.transport.tls.disable_custom_tls_first_byte);
        assert_eq!(server.transport.heartbeat_timeout, 90);
        assert!(server.system.launch_at_startup);
        assert_eq!(server.system.language, "zh-CN");
        assert_eq!(server.custom_frpc_path, "");

        let proxies = ProxyRepository::get_all_proxies(&conn).unwrap();
        assert_eq!(proxies.len(), 1);
        assert!(proxies[0].transport.use_encryption);

        let version = VersionRepository::find_by_github_release_id(&conn, 160000001)
            .unwrap()
            .expect("downloaded version must be kept");
        let bin = VersionManager::resolve_frpc_binary(version.local_path.unwrap());
        assert_eq!(bin, Some(version_dir.join(&legacy_bin_name)));

        // Saving through Tauri must round-trip the Electron field names.
        ServerRepository::save_server_config(&conn, &server).unwrap();
        let transport_json: String = conn
            .query_row("SELECT transport_json FROM t_frpcd_servers", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(transport_json.contains("\"proxyURL\""));
        assert!(transport_json.contains("\"connectServerLocalIP\""));
        assert!(transport_json.contains("\"disableCustomTLSFirstByte\""));

        let applied: i64 = conn
            .query_row("SELECT COUNT(*) FROM t_frpcd_schema_migrations", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(applied, 6);

        // Migration 004 turned the single server into the default tunnel and
        // kept the proxy attached to it.
        let tunnels = TunnelRepository::list(&conn).unwrap();
        assert_eq!(tunnels.len(), 1);
        assert_eq!(tunnels[0].id, "1");
        assert_eq!(tunnels[0].name, "默认");
        assert!(tunnels[0].auto_start);
        assert_eq!(
            ProxyRepository::get_proxies_by_server(&conn, "1")
                .unwrap()
                .len(),
            1
        );
        let fk_violations: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(fk_violations, 0);
        let integrity: String = conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");

        // Upgraded users already saw the guide in Electron (localStorage is gone).
        assert!(AppConfigRepository::is_guide_completed(&conn).unwrap());

        drop(conn);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn imports_electron_nedb_files_once() {
        let dir = std::env::temp_dir().join(format!("frpc_nedb_{}", uuid::Uuid::new_v4()));
        let db_dir = dir.join("db");
        fs::create_dir_all(&db_dir).unwrap();
        fs::write(
            db_dir.join("server-v2.db"),
            concat!(
                r#"{"_id":"1","serverAddr":"old.example.com","serverPort":7000,"auth":{"method":"token","token":"example-token"},"transport":{"proxyURL":"socks5://127.0.0.1:1080","tls":{"enable":false}},"system":{"launchAtStartup":true,"language":"zh-CN"}}"#, "\n",
                r#"{"_id":"1","serverAddr":"frps.example.com","serverPort":7001,"auth":{"method":"token","token":"example-token"},"transport":{"proxyURL":"socks5://127.0.0.1:1080","tls":{"enable":false}},"system":{"launchAtStartup":true,"language":"zh-CN"}}"#, "\n",
                r#"{"$$indexCreated":{"fieldName":"serverAddr"}}"#, "\n",
            ),
        )
        .unwrap();
        fs::write(
            db_dir.join("proxy-v2.db"),
            concat!(
                r#"{"_id":"p1","name":"web","type":"http","localIP":"127.0.0.1","localPort":8080,"remotePort":"80","customDomains":["a.example.com"],"status":0}"#, "\n",
                r#"{"_id":"p2","name":"gone","type":"tcp"}"#, "\n",
                r#"{"_id":"p2","$$deleted":true}"#, "\n",
                "not json\n",
            ),
        )
        .unwrap();

        {
            let db = DbManager::init(&db_dir).unwrap();
            let conn = db.conn();
            let server = ServerRepository::get_server_config(&conn, "1").unwrap();
            assert_eq!(server.server_addr, "frps.example.com");
            assert_eq!(server.server_port, 7001);
            assert_eq!(server.auth.token, "example-token");
            assert_eq!(server.transport.proxy_url, "socks5://127.0.0.1:1080");
            assert!(!server.transport.tls.enable);
            // Not present in NeDB: keep the new-install default.
            assert!(server.transport.tls.disable_custom_tls_first_byte);
            assert_eq!(server.web_server.port, 57400);
            assert!(server.system.launch_at_startup);
            assert_eq!(server.system.language, "zh-CN");

            let proxies = ProxyRepository::get_all_proxies(&conn).unwrap();
            assert_eq!(proxies.len(), 1);
            assert_eq!(proxies[0].id, "p1");
            assert_eq!(proxies[0].status, 0);
            assert_eq!(proxies[0].custom_domains, vec!["a.example.com"]);
        }
        assert!(
            AppConfigRepository::is_guide_completed(&DbManager::init(&db_dir).unwrap().conn())
                .unwrap()
        );
        assert!(!db_dir.join("server-v2.db").exists());
        assert!(!db_dir.join("proxy-v2.db").exists());

        // A stray NeDB file after a successful import must not be re-imported.
        fs::write(
            db_dir.join("proxy-v2.db"),
            r#"{"_id":"p3","name":"late","type":"tcp"}"#,
        )
        .unwrap();
        let db = DbManager::init(&db_dir).unwrap();
        assert_eq!(
            ProxyRepository::get_all_proxies(&db.conn()).unwrap().len(),
            1
        );

        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn guide_state_for_new_install_survives_config_reset() {
        let dir = std::env::temp_dir().join(format!("frpc_guide_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let conn = db.conn();
        assert!(!AppConfigRepository::is_guide_completed(&conn).unwrap());

        AppConfigRepository::save_guide_completed(&conn).unwrap();
        AppConfigRepository::save_guide_completed(&conn).unwrap();
        ServerRepository::reset_all_config(&conn).unwrap();
        assert!(AppConfigRepository::is_guide_completed(&conn).unwrap());

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn theme_defaults_to_auto_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("frpc_theme_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let conn = db.conn();
        assert_eq!(AppConfigRepository::get_theme(&conn).unwrap(), "auto");
        AppConfigRepository::save_theme(&conn, "dark").unwrap();
        assert_eq!(AppConfigRepository::get_theme(&conn).unwrap(), "dark");
        assert!(!AppConfigRepository::is_valid_theme("purple"));

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tunnels_keep_their_own_settings_and_proxies() {
        let dir = std::env::temp_dir().join(format!("frpc_tunnels_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let mut conn = db.conn();

        let second = TunnelRepository::create(&mut conn, "Office", "frpc").unwrap();
        assert!(TunnelRepository::is_valid_id(&second.id));
        assert!(!second.auto_start);

        let mut default_server = ServerRepository::get_server_config(&conn, "1").unwrap();
        let mut second_server = ServerRepository::get_server_config(&conn, &second.id).unwrap();
        assert_eq!(second_server.id, second.id);
        // New tunnels get their own admin port.
        assert_ne!(
            second_server.web_server.port,
            default_server.web_server.port
        );

        default_server.server_addr = "home.example.com".to_string();
        second_server.server_addr = "office.example.com".to_string();
        ServerRepository::save_server_config(&conn, &default_server).unwrap();
        ServerRepository::save_server_config(&conn, &second_server).unwrap();

        let proxy = |server_id: &str, name: &str| FrpcProxy {
            server_id: server_id.to_string(),
            name: name.to_string(),
            proxy_type: "tcp".to_string(),
            ..Default::default()
        };
        ProxyRepository::create_proxy(&conn, proxy("1", "home-ssh")).unwrap();
        ProxyRepository::create_proxy(&conn, proxy(&second.id, "office-rdp")).unwrap();
        // Modifying must not move a proxy to another tunnel.
        let mut moved = ProxyRepository::get_proxies_by_server(&conn, &second.id)
            .unwrap()
            .remove(0);
        moved.server_id = "1".to_string();
        ProxyRepository::modify_proxy(&conn, moved).unwrap();

        assert_eq!(
            ServerRepository::get_server_config(&conn, "1")
                .unwrap()
                .server_addr,
            "home.example.com"
        );
        assert_eq!(
            ServerRepository::get_server_config(&conn, &second.id)
                .unwrap()
                .server_addr,
            "office.example.com"
        );
        let home = ProxyRepository::get_proxies_by_server(&conn, "1").unwrap();
        let office = ProxyRepository::get_proxies_by_server(&conn, &second.id).unwrap();
        assert_eq!(home.len(), 1);
        assert_eq!(home[0].name, "home-ssh");
        assert_eq!(office.len(), 1);
        assert_eq!(office[0].server_id, second.id);

        let summaries = TunnelRepository::list_summaries(&conn).unwrap();
        assert_eq!(summaries.len(), 2);
        assert_eq!(summaries[1].server_addr, "office.example.com");

        let renamed = TunnelRepository::update(&conn, &second.id, Some("Branch"), Some(true))
            .unwrap()
            .unwrap();
        assert_eq!(renamed.name, "Branch");
        assert!(renamed.auto_start);

        // Deleting a tunnel cascades to its settings and proxies.
        assert!(TunnelRepository::delete(&conn, &second.id).unwrap());
        assert!(ServerRepository::get_server_config(&conn, &second.id).is_err());
        assert!(ProxyRepository::get_proxies_by_server(&conn, &second.id)
            .unwrap()
            .is_empty());
        assert_eq!(ProxyRepository::get_all_proxies(&conn).unwrap().len(), 1);

        let third = TunnelRepository::create(&mut conn, "Lab", "frpc").unwrap();
        ProxyRepository::create_proxy(&conn, proxy(&third.id, "lab-web")).unwrap();
        ServerRepository::reset_all_config(&conn).unwrap();
        let tunnels = TunnelRepository::list(&conn).unwrap();
        assert_eq!(tunnels.len(), 1);
        assert_eq!(tunnels[0].id, "1");
        assert!(ProxyRepository::get_all_proxies(&conn).unwrap().is_empty());
        assert_eq!(
            ServerRepository::get_server_config(&conn, "1")
                .unwrap()
                .server_addr,
            ""
        );

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn deleted_default_tunnel_stays_deleted_after_restart() {
        // Cover an empty installation and installations retaining either provider.
        for remaining_provider in [None, Some("frpc"), Some("cloudflared")] {
            let dir =
                std::env::temp_dir().join(format!("frpc_delete_default_{}", uuid::Uuid::new_v4()));
            let remaining_id;
            {
                let db = DbManager::init(&dir).unwrap();
                let mut conn = db.conn();
                assert_eq!(TunnelRepository::list(&conn).unwrap().len(), 1);
                let server = ServerRepository::get_server_config(&conn, "1").unwrap();
                ProxyRepository::create_proxy(
                    &conn,
                    FrpcProxy {
                        server_id: "1".to_string(),
                        name: "test-proxy".to_string(),
                        proxy_type: "tcp".to_string(),
                        ..Default::default()
                    },
                )
                .unwrap();
                remaining_id = remaining_provider.map(|provider| {
                    TunnelRepository::create(&mut conn, "Remaining", provider)
                        .unwrap()
                        .id
                });
                AppConfigRepository::save_language(&conn, "zh-CN").unwrap();

                assert!(TunnelRepository::delete(&conn, "1").unwrap());
                assert!(!TunnelRepository::delete(&conn, "1").unwrap());
                assert!(ProxyRepository::get_proxies_by_server(&conn, "1")
                    .unwrap()
                    .is_empty());
                assert!(ServerRepository::get_server_config(&conn, "1").is_err());
                // A stale config drawer must not be able to recreate the instance.
                assert!(ServerRepository::save_server_config(&conn, &server).is_err());
                assert!(TunnelRepository::find(&conn, "1").unwrap().is_none());
                assert_eq!(
                    TunnelRepository::list_summaries(&conn).unwrap().len(),
                    remaining_id.iter().count()
                );
            }

            let db = DbManager::init(&dir).unwrap();
            let mut conn = db.conn();
            assert!(TunnelRepository::find(&conn, "1").unwrap().is_none());
            assert!(ServerRepository::get_server_config(&conn, "1").is_err());
            let summaries = TunnelRepository::list_summaries(&conn).unwrap();
            assert_eq!(summaries.len(), remaining_id.iter().count());
            if let Some(id) = &remaining_id {
                assert_eq!(&summaries[0].tunnel.id, id);
                assert_eq!(summaries[0].tunnel.provider, remaining_provider.unwrap());
            }
            assert_eq!(
                AppConfigRepository::get_system_config(&conn)
                    .unwrap()
                    .language,
                "zh-CN"
            );
            let violations: i64 = conn
                .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
                    r.get(0)
                })
                .unwrap();
            assert_eq!(violations, 0);

            // Users can create instances from empty state; only an explicit reset
            // restores the legacy default instance.
            TunnelRepository::create(&mut conn, "New", "frpc").unwrap();
            assert!(TunnelRepository::find(&conn, "1").unwrap().is_none());
            ServerRepository::reset_all_config(&conn).unwrap();
            let tunnels = TunnelRepository::list_summaries(&conn).unwrap();
            assert_eq!(tunnels.len(), 1);
            assert_eq!(tunnels[0].tunnel.id, "1");
            assert!(!tunnels[0].configured);

            drop(conn);
            drop(db);
            let _ = fs::remove_dir_all(&dir);
        }
    }

    #[test]
    fn cloudflared_tunnels_keep_their_own_settings() {
        use crate::db::cloudflared_repo::CloudflaredRepository;

        let dir = std::env::temp_dir().join(format!("frpc_cloudflared_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let mut conn = db.conn();

        let cf = TunnelRepository::create(&mut conn, "Cloudflare", "cloudflared").unwrap();
        assert_eq!(cf.provider, "cloudflared");
        let mut settings = CloudflaredRepository::get(&conn, &cf.id).unwrap().unwrap();
        assert_eq!(settings.protocol, "auto");
        assert!(settings.token.is_empty());
        // No frpc settings are created for (or leaked into) a cloudflared tunnel.
        assert!(ServerRepository::get_server_config(&conn, &cf.id).is_err());
        let servers: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM t_frpcd_servers WHERE id = ?1",
                [&cf.id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(servers, 0);
        assert!(CloudflaredRepository::get(&conn, "1").unwrap().is_none());

        let summary = TunnelRepository::list_summaries(&conn)
            .unwrap()
            .into_iter()
            .find(|s| s.tunnel.id == cf.id)
            .unwrap();
        assert!(!summary.configured);

        settings.token = "eyJhIjoiYWNjb3VudCIsInQiOiJ0dW5uZWwiLCJzIjoic2VjcmV0In0=".to_string();
        settings.protocol = "http2".to_string();
        assert!(CloudflaredRepository::validate(&settings).is_ok());
        CloudflaredRepository::save(&conn, &settings).unwrap();
        let saved = CloudflaredRepository::get(&conn, &cf.id).unwrap().unwrap();
        assert_eq!(saved.protocol, "http2");
        assert!(TunnelRepository::list_summaries(&conn)
            .unwrap()
            .iter()
            .any(|s| s.tunnel.id == cf.id && s.configured));

        // Enum columns and token are validated before saving.
        let mut bad = saved.clone();
        bad.protocol = "tcp".to_string();
        assert_eq!(CloudflaredRepository::validate(&bad), Err("protocol"));
        bad = saved.clone();
        bad.token = "abc --url http://evil".to_string();
        assert_eq!(CloudflaredRepository::validate(&bad), Err("token"));
        bad.protocol = "tcp".to_string();
        assert!(CloudflaredRepository::save(&conn, &bad).is_err());

        assert!(TunnelRepository::delete(&conn, &cf.id).unwrap());
        assert!(CloudflaredRepository::get(&conn, &cf.id).unwrap().is_none());

        TunnelRepository::create(&mut conn, "Cloudflare 2", "cloudflared").unwrap();
        ServerRepository::reset_all_config(&conn).unwrap();
        let rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM t_frpcd_cloudflared_tunnels",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(rows, 0);

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A database at migration 004 (multi-tunnel frpc only) keeps its tunnels,
    /// servers, proxies and downloaded versions when 005 rebuilds the tunnel table.
    #[test]
    fn migration_005_keeps_existing_tunnels() {
        let dir = std::env::temp_dir().join(format!("frpc_mig005_{}", uuid::Uuid::new_v4()));
        let db_dir = dir.join("db");
        fs::create_dir_all(&db_dir).unwrap();
        let second_id = uuid::Uuid::new_v4().to_string();
        {
            let mut conn = Connection::open(db_dir.join("frpc-desktop.sqlite3")).unwrap();
            conn.execute_batch(MIGRATION_001).unwrap();
            conn.execute_batch(MIGRATION_002).unwrap();
            conn.execute_batch(MIGRATION_003).unwrap();
            conn.execute_batch(
                "INSERT INTO t_frpcd_schema_migrations VALUES
                   (1, '001_initial_schema', '2026-01-01T00:00:00.000Z'),
                   (2, '002_tls2raw_plugin', '2026-01-01T00:00:00.000Z'),
                   (3, '003_custom_frpc_path', '2026-01-01T00:00:00.000Z');",
            )
            .unwrap();
            DbManager::run_table_rebuild_migration(&mut conn, 4, "004_multi_tunnel", MIGRATION_004)
                .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_tunnels (id, name, provider, auto_start, sort_order)
                 VALUES (?1, 'Office', 'frpc', 1, 1)",
                [&second_id],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_servers (id, server_addr, auth_json, log_json,
                   web_server_json, transport_json)
                 VALUES (?1, 'office.example.com', '{}', '{}', '{}', '{}')",
                [&second_id],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_proxies (id, server_id, name, type, transport_json)
                 VALUES ('p1', ?1, 'rdp', 'tcp', '{}')",
                [&second_id],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO t_frpcd_versions (id, github_release_id, github_asset_id,
                   github_created_at, name, asset_name, browser_download_url)
                 VALUES ('v1', 1, 1, '2026-01-01T00:00:00Z', 'v0.61.0', 'frp.tar.gz', 'https://example.com')",
                [],
            )
            .unwrap();
        }

        let db = DbManager::init(&db_dir).unwrap();
        let mut conn = db.conn();
        let tunnels = TunnelRepository::list(&conn).unwrap();
        assert_eq!(tunnels.len(), 2);
        let office = tunnels.iter().find(|t| t.id == second_id).unwrap();
        assert_eq!(office.name, "Office");
        assert!(office.auto_start);
        assert_eq!(
            ServerRepository::get_server_config(&conn, &second_id)
                .unwrap()
                .server_addr,
            "office.example.com"
        );
        assert_eq!(
            ProxyRepository::get_proxies_by_server(&conn, &second_id)
                .unwrap()
                .len(),
            1
        );
        let version = VersionRepository::find_by_github_release_id(&conn, 1)
            .unwrap()
            .unwrap();
        assert_eq!(version.provider, "frpc");

        // The rebuilt table still cascades to frpc settings and proxies.
        assert!(TunnelRepository::delete(&conn, &second_id).unwrap());
        assert!(ProxyRepository::get_proxies_by_server(&conn, &second_id)
            .unwrap()
            .is_empty());
        assert!(TunnelRepository::create(&mut conn, "CF", "cloudflared").is_ok());
        assert!(TunnelRepository::create(&mut conn, "Other", "ngrok").is_err());

        let fk_violations: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(fk_violations, 0);

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn tunnel_ids_are_safe_for_paths() {
        assert!(TunnelRepository::is_valid_id("1"));
        assert!(TunnelRepository::is_valid_id(
            "6f9619ff-8b86-4d01-b42d-00cf4fc964ff"
        ));
        assert!(!TunnelRepository::is_valid_id(
            "6F9619FF-8B86-4D01-B42D-00CF4FC964FF"
        ));
        assert!(!TunnelRepository::is_valid_id(
            "6f9619ff8b864d01b42d00cf4fc964ff"
        ));
        assert!(!TunnelRepository::is_valid_id("../1"));
        assert!(!TunnelRepository::is_valid_id(""));
    }

    #[test]
    fn lenient_json_keeps_valid_fields_when_one_is_incompatible() {
        let transport: TransportConfig =
            from_json_lenient(r#"{"poolCount":"many","protocol":"kcp","tls":{"enable":true}}"#);
        assert_eq!(transport.protocol, "kcp");
        assert!(transport.tls.enable);
        assert_eq!(transport.pool_count, 0);
    }

    /// Issue #171: instances created through `tunnel/create` stored a derived
    /// `TransportConfig::default()`, so they generated `tcpMux = false` and
    /// every connection to an frps that keeps its default `transport.tcpMux =
    /// true` was dropped with EOF.
    #[test]
    fn new_tunnel_stores_frpc_transport_defaults() {
        let dir = std::env::temp_dir().join(format!("frpc_new_tunnel_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let mut conn = db.conn();

        let tunnel = TunnelRepository::create(&mut conn, "Second", "frpc").unwrap();
        let server = ServerRepository::get_server_config(&conn, &tunnel.id).unwrap();
        assert!(server.transport.tcp_mux);
        assert_eq!(server.transport.tcp_mux_keepalive_interval, 30);
        assert_eq!(server.transport.protocol, "tcp");
        assert_eq!(server.transport.dial_server_timeout, 10);
        assert_eq!(server.transport.dial_server_keepalive, 7200);

        let stored: String = conn
            .query_row(
                "SELECT transport_json FROM t_frpcd_servers WHERE id = ?1",
                [&tunnel.id],
                |r| r.get(0),
            )
            .unwrap();
        assert!(stored.contains("\"tcpMux\":true"), "{}", stored);

        let toml = crate::config_gen::ConfigGenerator::gen_toml_config(
            &server,
            &[],
            std::path::Path::new("/tmp/frpc.log"),
        );
        assert!(toml.contains("tcpMux = true"), "{}", toml);
        assert!(toml.contains("tcpMuxKeepaliveInterval = 30"), "{}", toml);

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }

    /// Migration 006 must repair the rows written by the broken defaults and
    /// leave a deliberately disabled TCP mux alone.
    #[test]
    fn migration_006_repairs_only_broken_transport_defaults() {
        let dir = std::env::temp_dir().join(format!("frpc_mig006_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let mut conn = db.conn();

        let broken = TunnelRepository::create(&mut conn, "Broken", "frpc").unwrap();
        let deliberate = TunnelRepository::create(&mut conn, "Deliberate", "frpc").unwrap();
        let partial = TunnelRepository::create(&mut conn, "Partial", "frpc").unwrap();

        // Exactly what the derived Default produced before the fix.
        conn.execute(
            "UPDATE t_frpcd_servers SET transport_json = ?2 WHERE id = ?1",
            [
                broken.id.as_str(),
                r#"{"dialServerTimeout":0,"dialServerKeepalive":0,"poolCount":0,"tcpMux":false,
                    "tcpMuxKeepaliveInterval":0,"protocol":"","wireProtocol":"",
                    "connectServerLocalIP":"","proxyURL":"",
                    "tls":{"enable":true,"certFile":"","keyFile":"","trustedCaFile":"",
                           "serverName":"","disableCustomTLSFirstByte":true},
                    "heartbeatInterval":30,"heartbeatTimeout":90}"#,
            ],
        )
        .unwrap();
        // A user who turned TCP mux off on purpose keeps their values.
        conn.execute(
            "UPDATE t_frpcd_servers SET transport_json = ?2 WHERE id = ?1",
            [
                deliberate.id.as_str(),
                r#"{"dialServerTimeout":10,"dialServerKeepalive":7200,"poolCount":0,
                    "tcpMux":false,"tcpMuxKeepaliveInterval":45,"protocol":"tcp",
                    "wireProtocol":"","connectServerLocalIP":"","proxyURL":"",
                    "tls":{"enable":true,"certFile":"","keyFile":"","trustedCaFile":"",
                           "serverName":"","disableCustomTLSFirstByte":true},
                    "heartbeatInterval":30,"heartbeatTimeout":90}"#,
            ],
        )
        .unwrap();
        // Broken fingerprint except for a hand-edited dial timeout.
        conn.execute(
            "UPDATE t_frpcd_servers SET transport_json = ?2 WHERE id = ?1",
            [
                partial.id.as_str(),
                r#"{"dialServerTimeout":25,"dialServerKeepalive":0,"poolCount":0,
                    "tcpMux":false,"tcpMuxKeepaliveInterval":0,"protocol":"",
                    "tls":{"enable":true}}"#,
            ],
        )
        .unwrap();

        conn.execute_batch(MIGRATION_006).unwrap();

        let repaired = ServerRepository::get_server_config(&conn, &broken.id).unwrap();
        assert!(repaired.transport.tcp_mux);
        assert_eq!(repaired.transport.tcp_mux_keepalive_interval, 30);
        assert_eq!(repaired.transport.protocol, "tcp");
        assert_eq!(repaired.transport.dial_server_timeout, 10);
        assert_eq!(repaired.transport.dial_server_keepalive, 7200);
        assert!(repaired.transport.tls.enable);

        let untouched = ServerRepository::get_server_config(&conn, &deliberate.id).unwrap();
        assert!(!untouched.transport.tcp_mux);
        assert_eq!(untouched.transport.tcp_mux_keepalive_interval, 45);

        let patched = ServerRepository::get_server_config(&conn, &partial.id).unwrap();
        assert!(patched.transport.tcp_mux);
        assert_eq!(patched.transport.tcp_mux_keepalive_interval, 30);
        assert_eq!(patched.transport.protocol, "tcp");
        assert_eq!(patched.transport.dial_server_timeout, 25);
        assert_eq!(patched.transport.dial_server_keepalive, 7200);

        drop(conn);
        drop(db);
        let _ = fs::remove_dir_all(&dir);
    }
}
