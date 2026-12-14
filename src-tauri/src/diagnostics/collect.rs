use super::redact::{RedactionContext, REDACTED};
use super::DiagnosticsPaths;
use crate::config_gen::ConfigGenerator;
use crate::db::cloudflared_repo::CloudflaredRepository;
use crate::db::proxy_repo::ProxyRepository;
use crate::db::server_repo::ServerRepository;
use crate::db::tunnel_repo::{TunnelRepository, DEFAULT_TUNNEL_ID, PROVIDER_CLOUDFLARED};
use crate::db::DbManager;
use crate::models::{CloudflaredSettings, Tunnel};
use crate::process::RuntimeManager;
use chrono::{Duration, Local, NaiveDateTime};
use serde::Serialize;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const MAX_LOG_READ_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub platform: String,
    pub arch: String,
    pub os_version: String,
    pub kernel_version: String,
    pub hostname: String,
    pub username: String,
    pub home_dir: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceConfig {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub config_toml: String,
    pub running: bool,
    pub frpc_version: Option<i64>,
    pub cloudflared_version: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct LogFile {
    pub zip_path: String,
    pub content: Vec<u8>,
    pub original_bytes: usize,
    pub log_range_applied: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInfo {
    pub name: String,
    #[serde(rename = "type")]
    pub plugin_type: String,
    pub version: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct CollectedExport {
    pub app_version: String,
    pub generated_at: String,
    pub system: SystemInfo,
    pub language: String,
    pub app_log_level: String,
    pub redactor: RedactionContext,
    pub instances: Vec<InstanceConfig>,
    pub logs: Vec<LogFile>,
    pub plugins: Vec<PluginInfo>,
    pub redacted_fields: usize,
}

pub async fn collect(
    db: &DbManager,
    runtime: &RuntimeManager,
    paths: &DiagnosticsPaths,
    request: &super::ExportRequest,
) -> Result<CollectedExport, String> {
    let (username, home_dir, hostname) = system_identifiers();
    let redactor = RedactionContext {
        username,
        home_dir,
        hostname,
        strict_privacy: request.strict_privacy,
    };

    let tunnels = {
        let conn = db.conn();
        TunnelRepository::list(&conn).map_err(|e| e.to_string())?
    };
    let statuses = runtime.get_statuses().await;
    let included = select_instances(&tunnels, request)?;

    let mut instances = Vec::new();
    let mut plugins = Vec::new();
    let mut logs = Vec::new();
    let mut redacted_fields = 0;

    for tunnel in &included {
        let running = statuses
            .iter()
            .find(|status| status.tunnel_id == tunnel.id)
            .map_or(false, |status| status.running);

        if tunnel.provider == PROVIDER_CLOUDFLARED {
            let settings = {
                let conn = db.conn();
                CloudflaredRepository::get(&conn, &tunnel.id)
                    .map_err(|e| e.to_string())?
                    .unwrap_or_else(|| CloudflaredSettings::new(&tunnel.id))
            };
            let config_toml = cloudflared_config_toml(&tunnel, &settings);
            let (config_toml, count) = redactor.redact_toml(&config_toml)?;
            redacted_fields += count;
            instances.push(InstanceConfig {
                id: tunnel.id.clone(),
                name: tunnel.name.clone(),
                provider: tunnel.provider.clone(),
                config_toml,
                running,
                frpc_version: None,
                cloudflared_version: settings.cloudflared_version,
            });
        } else {
            let (server, proxies) = {
                let conn = db.conn();
                let server = ServerRepository::get_server_config(&conn, &tunnel.id)
                    .map_err(|e| e.to_string())?;
                let proxies = ProxyRepository::get_proxies_by_server(&conn, &tunnel.id)
                    .map_err(|e| e.to_string())?;
                (server, proxies)
            };
            let (redacted_server, server_count) = redactor.redact_server(&server);
            redacted_fields += server_count;
            let mut redacted_proxies = Vec::with_capacity(proxies.len());
            for proxy in &proxies {
                let (redacted, count) = redactor.redact_proxy(proxy);
                redacted_fields += count;
                collect_plugins(&mut plugins, proxy);
                redacted_proxies.push(redacted);
            }
            let log_path = instance_log_path(paths, tunnel);
            let raw_toml =
                ConfigGenerator::gen_toml_config(&redacted_server, &redacted_proxies, &log_path);
            let (config_toml, count) = redactor.redact_toml(&raw_toml)?;
            redacted_fields += count;
            instances.push(InstanceConfig {
                id: tunnel.id.clone(),
                name: tunnel.name.clone(),
                provider: tunnel.provider.clone(),
                config_toml,
                running,
                frpc_version: redacted_server.frpc_version,
                cloudflared_version: None,
            });
        }
    }

    let cutoff = Local::now() - Duration::hours(request.log_range_hours());
    redacted_fields += collect_logs(
        &mut logs,
        &redactor,
        paths.app_log_path.clone(),
        "logs/app/main.log".to_string(),
        cutoff,
    )?;
    let old_app_log = paths.app_log_path.with_extension("old.log");
    redacted_fields += collect_logs(
        &mut logs,
        &redactor,
        old_app_log,
        "logs/app/main.old.log".to_string(),
        cutoff,
    )?;
    for tunnel in &included {
        let zip_path = format!("logs/instances/{}/{}", tunnel.id, instance_log_name(tunnel));
        redacted_fields += collect_logs(
            &mut logs,
            &redactor,
            instance_log_path(paths, tunnel),
            zip_path,
            cutoff,
        )?;
    }

    let (language, app_log_level) = {
        let conn = db.conn();
        match crate::db::app_config_repo::AppConfigRepository::get_system_config(&conn) {
            Ok(config) => (config.language, config.app_log_level),
            Err(_) => ("en-US".to_string(), "info".to_string()),
        }
    };

    Ok(CollectedExport {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        generated_at: Local::now().to_rfc3339(),
        system: SystemInfo {
            platform: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            os_version: os_version(),
            kernel_version: kernel_version(),
            hostname: "<host>".to_string(),
            username: "<user>".to_string(),
            home_dir: "~".to_string(),
        },
        language,
        app_log_level,
        redactor,
        instances,
        logs,
        plugins,
        redacted_fields,
    })
}

fn select_instances(
    tunnels: &[Tunnel],
    request: &super::ExportRequest,
) -> Result<Vec<Tunnel>, String> {
    match request.scope.as_str() {
        "all" => Ok(tunnels.to_vec()),
        _ => {
            let id = request
                .instance_id
                .as_deref()
                .unwrap_or(DEFAULT_TUNNEL_ID)
                .to_string();
            if !TunnelRepository::is_valid_id(&id) {
                return Err("Tunnel not found".to_string());
            }
            tunnels
                .iter()
                .find(|tunnel| tunnel.id == id)
                .cloned()
                .map(|tunnel| vec![tunnel])
                .ok_or_else(|| "Tunnel not found".to_string())
        }
    }
}

fn instance_log_name(tunnel: &Tunnel) -> String {
    if tunnel.provider == PROVIDER_CLOUDFLARED {
        "cloudflared.log".to_string()
    } else {
        "frpc.log".to_string()
    }
}

fn instance_log_path(paths: &DiagnosticsPaths, tunnel: &Tunnel) -> PathBuf {
    if tunnel.id == DEFAULT_TUNNEL_ID {
        if tunnel.provider == PROVIDER_CLOUDFLARED {
            paths.log_dir.join("cloudflared.log")
        } else {
            paths.log_dir.join("frpc.log")
        }
    } else {
        paths
            .log_dir
            .join("tunnels")
            .join(&tunnel.id)
            .join(instance_log_name(tunnel))
    }
}

fn cloudflared_config_toml(tunnel: &Tunnel, settings: &CloudflaredSettings) -> String {
    let mut table = toml::map::Map::new();
    for (key, value) in [
        ("provider", "cloudflared"),
        ("name", tunnel.name.as_str()),
        ("tunnelId", tunnel.id.as_str()),
        (
            "customCloudflaredPath",
            settings.custom_cloudflared_path.as_str(),
        ),
        ("token", REDACTED),
        ("protocol", settings.protocol.as_str()),
        ("edgeIpVersion", settings.edge_ip_version.as_str()),
        ("logLevel", settings.log_level.as_str()),
    ] {
        table.insert(key.to_string(), toml::Value::String(value.to_string()));
    }
    if let Some(version) = settings.cloudflared_version {
        table.insert(
            "cloudflaredVersion".to_string(),
            toml::Value::Integer(version),
        );
    }
    toml::to_string(&table).unwrap_or_default()
}

fn collect_plugins(output: &mut Vec<PluginInfo>, proxy: &crate::models::FrpcProxy) {
    let plugin_type = match proxy.proxy_type.as_str() {
        "tcp" if proxy.tls2raw => Some("tls2raw"),
        "https" if proxy.tls2raw => Some("tls2raw"),
        "https" if proxy.https2http => Some("https2http"),
        _ => None,
    };
    if let Some(plugin_type) = plugin_type {
        output.push(PluginInfo {
            name: proxy.name.clone(),
            plugin_type: plugin_type.to_string(),
            version: None,
            enabled: proxy.status == 1,
        });
    }
}

fn collect_logs(
    logs: &mut Vec<LogFile>,
    redactor: &RedactionContext,
    fs_path: PathBuf,
    zip_path: String,
    cutoff: chrono::DateTime<Local>,
) -> Result<usize, String> {
    let Some(bytes) = read_tail_bytes(&fs_path, MAX_LOG_READ_BYTES) else {
        return Ok(0);
    };
    let text = String::from_utf8_lossy(&bytes);
    let (filtered, log_range_applied) = filter_log_lines(&text, cutoff);
    let (redacted, count) = redactor.redact_text(&filtered);
    logs.push(LogFile {
        zip_path,
        content: redacted.into_bytes(),
        original_bytes: bytes.len(),
        log_range_applied,
    });
    Ok(count)
}

fn read_tail_bytes(path: &Path, max_bytes: u64) -> Option<Vec<u8>> {
    let mut file = File::open(path).ok()?;
    let size = file.metadata().ok()?.len();
    let start = size.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start)).ok()?;
    let mut buffer = Vec::with_capacity((size - start).min(max_bytes) as usize);
    file.read_to_end(&mut buffer).ok()?;
    Some(buffer)
}

fn filter_log_lines(text: &str, cutoff: chrono::DateTime<Local>) -> (String, bool) {
    let cutoff_naive = cutoff.naive_local();
    let mut saw_timestamp = false;
    let mut kept = Vec::new();
    let mut keep_record = false;
    for line in text.lines() {
        match parse_log_timestamp(line) {
            Some(parsed) => {
                saw_timestamp = true;
                keep_record = parsed >= cutoff_naive;
                if keep_record {
                    kept.push(line.to_string());
                }
            }
            None if keep_record => kept.push(line.to_string()),
            None => {}
        }
    }
    if !saw_timestamp {
        return (text.to_string(), false);
    }
    (kept.join("\n"), true)
}

fn parse_log_timestamp(line: &str) -> Option<NaiveDateTime> {
    let formats = [
        "%Y-%m-%d %H:%M:%S%.3f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S%.3f",
        "%Y-%m-%dT%H:%M:%S",
    ];
    let timestamp = if let Some(rest) = line.strip_prefix('[') {
        rest.split_once(']')?.0
    } else {
        let prefix = line.get(..19)?;
        let suffix = &line[19..];
        if suffix.starts_with('.') {
            let digits = suffix
                .chars()
                .skip(1)
                .take_while(|ch| ch.is_ascii_digit())
                .count();
            line.get(..20 + digits)?
        } else {
            prefix
        }
    };
    for format in formats {
        if let Ok(parsed) = NaiveDateTime::parse_from_str(timestamp, format) {
            return Some(parsed);
        }
    }
    None
}

fn system_identifiers() -> (String, String, String) {
    let username = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "unknown".to_string());
    let home_dir = dirs::home_dir()
        .map(|path| path.to_string_lossy().to_string())
        .unwrap_or_else(|| "~".to_string());
    let hostname = hostname();
    (username, home_dir, hostname)
}

fn hostname() -> String {
    if let Ok(name) = std::env::var("HOSTNAME").or_else(|_| std::env::var("COMPUTERNAME")) {
        if !name.trim().is_empty() {
            return name;
        }
    }
    if let Ok(output) = std::process::Command::new("hostname").output() {
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !name.is_empty() {
            return name;
        }
    }
    "unknown".to_string()
}

fn os_version() -> String {
    sysinfo::System::long_os_version()
        .or_else(sysinfo::System::os_version)
        .unwrap_or_else(|| std::env::consts::OS.to_string())
}

fn kernel_version() -> String {
    sysinfo::System::kernel_version().unwrap_or_else(|| "".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_timestamped_records_with_continuations() {
        let cutoff = Local::now() - Duration::hours(1);
        let old = (cutoff - Duration::hours(1)).format("%Y-%m-%d %H:%M:%S%.3f");
        let recent = (cutoff + Duration::minutes(30)).format("%Y-%m-%d %H:%M:%S%.3f");
        let input = format!("[{old}] [info] old\nold stack\n[{recent}] [error] new\nnew stack");
        let (filtered, applied) = filter_log_lines(&input, cutoff);
        assert!(applied);
        assert!(!filtered.contains("old"));
        assert!(filtered.contains("new stack"));
        assert_eq!(
            filter_log_lines("no timestamp", cutoff),
            ("no timestamp".to_string(), false)
        );
    }

    #[test]
    fn all_supported_time_windows_filter_older_records() {
        let now = Local::now();
        for hours in [1, 24, 168] {
            let cutoff = now - Duration::hours(hours);
            let old = (cutoff - Duration::minutes(10)).format("%Y-%m-%d %H:%M:%S%.3f");
            let recent = (cutoff + Duration::minutes(10)).format("%Y-%m-%d %H:%M:%S%.3f");
            let input = format!(
                "[{old}] [info] old\nold continuation\n[{recent}] [error] current\ncontinuation"
            );
            let (filtered, applied) = filter_log_lines(&input, cutoff);
            assert!(applied);
            assert!(!filtered.contains("old"));
            assert!(filtered.contains("current\ncontinuation"));
        }
    }
}
