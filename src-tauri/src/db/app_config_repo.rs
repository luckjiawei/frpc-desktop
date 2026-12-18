use crate::models::{default_app_log_level, FrpcSystemConfiguration};
use rusqlite::{params, Connection, OptionalExtension, Result};
use std::collections::HashMap;

pub struct AppConfigRepository;

impl AppConfigRepository {
    pub fn get_system_config(conn: &Connection) -> Result<FrpcSystemConfiguration> {
        let mut stmt = conn.prepare(
            "SELECT config_key, config_value FROM t_frpcd_app_config
             WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'desktop' AND deleted_at IS NULL"
        )?;

        let rows = stmt.query_map([], |row| {
            let key: String = row.get(0)?;
            let val: String = row.get(1)?;
            Ok((key, val))
        })?;

        let mut values: HashMap<String, String> = HashMap::new();
        for r in rows {
            if let Ok((k, v)) = r {
                values.insert(k, v);
            }
        }

        let launch_at_startup = values
            .get("launch_at_startup")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let silent_startup = values
            .get("silent_startup")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let auto_connect_on_startup = values
            .get("auto_connect_on_startup")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let language = values
            .get("language")
            .cloned()
            .unwrap_or_else(|| "en-US".to_string());

        let app_log_level = values
            .get("app_log_level")
            .cloned()
            .unwrap_or_else(default_app_log_level);

        let lock_on_startup = values
            .get("lock_on_startup")
            .map(|v| v != "false" && v != "0")
            .unwrap_or(true);

        let auto_lock_minutes = values
            .get("auto_lock_minutes")
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|minutes| {
                (0..=crate::system::app_lock::MAX_AUTO_LOCK_MINUTES).contains(minutes)
            })
            .unwrap_or(0);

        Ok(FrpcSystemConfiguration {
            launch_at_startup,
            silent_startup,
            auto_connect_on_startup,
            language,
            app_log_level,
            lock_on_startup,
            auto_lock_minutes,
        })
    }

    pub fn save_system_config(conn: &Connection, config: &FrpcSystemConfiguration) -> Result<()> {
        Self::upsert(
            conn,
            "desktop",
            "launch_at_startup",
            "boolean",
            &config.launch_at_startup.to_string(),
        )?;
        Self::upsert(
            conn,
            "desktop",
            "silent_startup",
            "boolean",
            &config.silent_startup.to_string(),
        )?;
        Self::upsert(
            conn,
            "desktop",
            "auto_connect_on_startup",
            "boolean",
            &config.auto_connect_on_startup.to_string(),
        )?;
        Self::upsert(conn, "desktop", "language", "string", &config.language)?;
        Self::upsert(
            conn,
            "desktop",
            "app_log_level",
            "string",
            &config.app_log_level,
        )?;
        Self::upsert(
            conn,
            "desktop",
            "lock_on_startup",
            "boolean",
            &config.lock_on_startup.to_string(),
        )?;
        Self::upsert(
            conn,
            "desktop",
            "auto_lock_minutes",
            "integer",
            &config.auto_lock_minutes.to_string(),
        )?;
        Ok(())
    }

    /// Whether an app-lock password has been configured. Only the Argon2 PHC
    /// string is stored, so the original password cannot be recovered.
    pub fn has_app_lock(conn: &Connection) -> Result<bool> {
        conn.query_row(
            "SELECT EXISTS(
               SELECT 1 FROM t_frpcd_app_config
               WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'desktop'
                 AND config_key = 'app_lock_hash' AND deleted_at IS NULL)",
            [],
            |row| row.get(0),
        )
    }

    pub fn get_app_lock_hash(conn: &Connection) -> Result<Option<String>> {
        conn.query_row(
            "SELECT config_value FROM t_frpcd_app_config
             WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'desktop'
               AND config_key = 'app_lock_hash' AND deleted_at IS NULL",
            [],
            |row| row.get(0),
        )
        .optional()
    }

    pub fn save_app_lock_hash(conn: &Connection, hash: &str) -> Result<()> {
        Self::upsert(conn, "desktop", "app_lock_hash", "string", hash)
    }

    /// Whether the app was locked when it last exited. Persisted separately
    /// from the password so killing the process cannot bypass the lock screen.
    pub fn get_app_locked(conn: &Connection) -> Result<bool> {
        let value: Option<String> = conn
            .query_row(
                "SELECT config_value FROM t_frpcd_app_config
                 WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'desktop'
                   AND config_key = 'app_locked' AND deleted_at IS NULL",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(matches!(value.as_deref(), Some("true") | Some("1")))
    }

    pub fn save_app_locked(conn: &Connection, locked: bool) -> Result<()> {
        Self::upsert(
            conn,
            "desktop",
            "app_locked",
            "boolean",
            &locked.to_string(),
        )
    }

    pub fn remove_app_lock_hash(conn: &Connection) -> Result<()> {
        conn.execute(
            "DELETE FROM t_frpcd_app_config
             WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'desktop'
               AND config_key = 'app_lock_hash'",
            [],
        )?;
        Ok(())
    }

    pub fn save_language(conn: &Connection, language: &str) -> Result<()> {
        Self::upsert(conn, "desktop", "language", "string", language)
    }

    /// Theme preference: "light", "dark" or "auto" (follow the OS).
    pub fn get_theme(conn: &Connection) -> Result<String> {
        let theme: Option<String> = conn
            .query_row(
                "SELECT config_value FROM t_frpcd_app_config
                 WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'desktop'
                   AND config_key = 'theme' AND deleted_at IS NULL",
                [],
                |row| row.get(0),
            )
            .optional()?;
        Ok(theme
            .filter(|t| Self::is_valid_theme(t))
            .unwrap_or_else(|| "auto".to_string()))
    }

    pub fn save_theme(conn: &Connection, theme: &str) -> Result<()> {
        Self::upsert(conn, "desktop", "theme", "string", theme)
    }

    pub fn is_valid_theme(theme: &str) -> bool {
        matches!(theme, "light" | "dark" | "auto")
    }

    /// Onboarding state lives outside the `desktop` namespace so that
    /// "reset all config" does not replay the guide.
    pub fn is_guide_completed(conn: &Connection) -> Result<bool> {
        conn.query_row(
            "SELECT EXISTS(
               SELECT 1 FROM t_frpcd_app_config
               WHERE scope_type = 'global' AND scope_id IS NULL AND namespace = 'onboarding'
                 AND config_key = 'guide_completed' AND config_value = 'true'
                 AND deleted_at IS NULL)",
            [],
            |row| row.get(0),
        )
    }

    pub fn save_guide_completed(conn: &Connection) -> Result<()> {
        Self::upsert(conn, "onboarding", "guide_completed", "boolean", "true")
    }

    fn upsert(
        conn: &Connection,
        namespace: &str,
        key: &str,
        val_type: &str,
        value: &str,
    ) -> Result<()> {
        let id = format!("{}_{}", namespace, key);
        conn.execute(
            "INSERT INTO t_frpcd_app_config (
                id, scope_type, scope_id, namespace, config_key, value_type, config_value, is_secret, version, created_at, updated_at
             ) VALUES (?1, 'global', NULL, ?2, ?3, ?4, ?5, 0, 1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT(scope_type, COALESCE(scope_id, ''), namespace, config_key) WHERE deleted_at IS NULL
             DO UPDATE SET
                config_value = excluded.config_value,
                value_type = excluded.value_type,
                version = t_frpcd_app_config.version + 1,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![id, namespace, key, val_type, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::DbManager;

    #[test]
    fn app_log_level_defaults_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("frpc_appcfg_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let conn = db.conn();

        let mut config = AppConfigRepository::get_system_config(&conn).unwrap();
        assert_eq!(config.app_log_level, crate::models::default_app_log_level());

        config.app_log_level = "warn".to_string();
        AppConfigRepository::save_system_config(&conn, &config).unwrap();
        assert_eq!(
            AppConfigRepository::get_system_config(&conn)
                .unwrap()
                .app_log_level,
            "warn"
        );

        drop(conn);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn app_lock_hash_round_trips_and_keeps_startup_default() {
        let dir = std::env::temp_dir().join(format!("frpc_applock_{}", uuid::Uuid::new_v4()));
        let db = DbManager::init(&dir).unwrap();
        let conn = db.conn();

        assert!(!AppConfigRepository::has_app_lock(&conn).unwrap());
        let defaults = AppConfigRepository::get_system_config(&conn).unwrap();
        assert!(defaults.lock_on_startup);
        assert_eq!(defaults.auto_lock_minutes, 0);

        AppConfigRepository::save_app_lock_hash(&conn, "$argon2id$test").unwrap();
        assert!(AppConfigRepository::has_app_lock(&conn).unwrap());
        assert_eq!(
            AppConfigRepository::get_app_lock_hash(&conn)
                .unwrap()
                .as_deref(),
            Some("$argon2id$test")
        );
        assert!(!AppConfigRepository::get_app_locked(&conn).unwrap());
        AppConfigRepository::save_app_locked(&conn, true).unwrap();
        assert!(AppConfigRepository::get_app_locked(&conn).unwrap());
        AppConfigRepository::save_app_locked(&conn, false).unwrap();
        assert!(!AppConfigRepository::get_app_locked(&conn).unwrap());

        let mut config = AppConfigRepository::get_system_config(&conn).unwrap();
        config.lock_on_startup = false;
        config.auto_lock_minutes = 15;
        AppConfigRepository::save_system_config(&conn, &config).unwrap();
        let saved = AppConfigRepository::get_system_config(&conn).unwrap();
        assert!(!saved.lock_on_startup);
        assert_eq!(saved.auto_lock_minutes, 15);

        AppConfigRepository::remove_app_lock_hash(&conn).unwrap();
        AppConfigRepository::save_app_locked(&conn, false).unwrap();
        assert!(!AppConfigRepository::has_app_lock(&conn).unwrap());
        assert!(!AppConfigRepository::get_app_locked(&conn).unwrap());

        drop(conn);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
