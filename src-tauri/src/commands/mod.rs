use crate::config_gen::ConfigGenerator;
use crate::db::app_config_repo::AppConfigRepository;
use crate::db::cloudflared_repo::CloudflaredRepository;
use crate::db::proxy_repo::ProxyRepository;
use crate::db::server_repo::ServerRepository;
use crate::db::tunnel_repo::{
    TunnelRepository, DEFAULT_TUNNEL_ID, MAX_TUNNEL_NAME_LEN, PROVIDER_CLOUDFLARED, PROVIDER_FRPC,
};
use crate::db::version_repo::VersionRepository;
use crate::db::DbManager;
use crate::diagnostics::{run_export, DiagnosticsPaths, ExportRequest};
use crate::discovery::DiscoveryManager;
use crate::downloader::VersionManager;
use crate::models::{
    ApiResponse, AppLockStatus, CloudflaredSettings, FrpcProxy, FrpcSystemConfiguration,
    OpenSourceFrpcDesktopServer, TunnelStatus,
};
use crate::process::RuntimeManager;
use crate::providers::{provider_for, TunnelContext};
use crate::system::{FrpcDetector, SystemService};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_updater::UpdaterExt;

pub struct AppState {
    pub db: DbManager,
    pub runtime: RuntimeManager,
    pub discovery: std::sync::Arc<DiscoveryManager>,
    pub version_mgr: VersionManager,
    pub app_data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub log_dir: PathBuf,
    pub app_log_path: PathBuf,
    /// Mirrors the renderer's app-lock state so tray actions cannot control
    /// tunnels while the lock screen is covering the UI.
    pub locked: AtomicBool,
}

impl AppState {
    pub fn is_locked(&self) -> bool {
        self.locked.load(Ordering::Relaxed)
    }

    pub fn set_locked(&self, locked: bool) {
        self.locked.store(locked, Ordering::Relaxed);
    }
}

/// Per-tunnel files. The default tunnel keeps the 1.x/2.0 locations so
/// existing logs stay visible after the upgrade; file names follow the
/// provider (`frpc.toml`/`frpc.log`, `cloudflared.log`).
pub struct TunnelPaths {
    pub config_path: PathBuf,
    pub log_path: PathBuf,
}

impl AppState {
    /// `tunnel_id` must be validated with `TunnelRepository::is_valid_id`.
    pub fn tunnel_paths(&self, tunnel_id: &str, provider: &str) -> TunnelPaths {
        if tunnel_id == DEFAULT_TUNNEL_ID {
            return TunnelPaths {
                config_path: self.config_dir.join("frpc.toml"),
                log_path: self.log_dir.join("frpc.log"),
            };
        }
        let config_dir = self.config_dir.join("tunnels").join(tunnel_id);
        let log_dir = self.log_dir.join("tunnels").join(tunnel_id);
        if provider == PROVIDER_CLOUDFLARED {
            TunnelPaths {
                config_path: config_dir.join("cloudflared.yml"),
                log_path: log_dir.join("cloudflared.log"),
            }
        } else {
            TunnelPaths {
                config_path: config_dir.join("frpc.toml"),
                log_path: log_dir.join("frpc.log"),
            }
        }
    }

    /// Paths of a stored tunnel, looking up its provider (frpc if unknown).
    fn stored_tunnel_paths(&self, tunnel_id: &str) -> TunnelPaths {
        let provider = {
            let conn = self.db.conn();
            TunnelRepository::find(&conn, tunnel_id)
                .ok()
                .flatten()
                .map(|t| t.provider)
                .unwrap_or_else(|| PROVIDER_FRPC.to_string())
        };
        self.tunnel_paths(tunnel_id, &provider)
    }

    fn remove_tunnel_files(&self, tunnel_id: &str) {
        if !TunnelRepository::is_valid_id(tunnel_id) {
            return;
        }
        if tunnel_id == DEFAULT_TUNNEL_ID {
            let paths = self.tunnel_paths(tunnel_id, PROVIDER_FRPC);
            let _ = fs::remove_file(paths.config_path);
            let _ = fs::remove_file(paths.log_path);
            return;
        }
        let _ = fs::remove_dir_all(self.config_dir.join("tunnels").join(tunnel_id));
        let _ = fs::remove_dir_all(self.log_dir.join("tunnels").join(tunnel_id));
    }

    pub async fn launch_tunnel(
        &self,
        app: &AppHandle,
        tunnel_id: &str,
    ) -> Result<TunnelStatus, (String, String)> {
        if !TunnelRepository::is_valid_id(tunnel_id) {
            return Err(("B1008".to_string(), "Tunnel not found".to_string()));
        }
        let tunnel = {
            let conn = self.db.conn();
            TunnelRepository::find(&conn, tunnel_id)
                .map_err(|e| ("B1000".to_string(), e.to_string()))?
                .ok_or(("B1008".to_string(), "Tunnel not found".to_string()))?
        };
        if self.runtime.is_running(tunnel_id).await {
            return Ok(self.runtime.get_status(tunnel_id, &tunnel.provider).await);
        }
        let provider = provider_for(&tunnel.provider).ok_or((
            "B1000".to_string(),
            format!("Unsupported provider: {}", tunnel.provider),
        ))?;
        let paths = self.tunnel_paths(tunnel_id, &tunnel.provider);
        let spec = provider.prepare(&TunnelContext {
            db: &self.db,
            tunnel: &tunnel,
            config_path: &paths.config_path,
            log_path: &paths.log_path,
        })?;
        self.runtime
            .start(
                app.clone(),
                tunnel_id,
                &tunnel.provider,
                spec,
                provider.log_classifier(),
            )
            .await
            .map_err(|e| ("B1000".to_string(), e.to_string()))
    }

    /// Starts every tunnel (or only those marked `auto_start`); failures are
    /// reported per tunnel and do not stop the others.
    pub async fn launch_all(
        &self,
        app: &AppHandle,
        only_auto_start: bool,
    ) -> Vec<Result<TunnelStatus, (String, String, String)>> {
        let tunnels = {
            let conn = self.db.conn();
            TunnelRepository::list(&conn).unwrap_or_default()
        };
        let mut results = Vec::new();
        for tunnel in tunnels {
            if only_auto_start && !tunnel.auto_start {
                continue;
            }
            results.push(
                self.launch_tunnel(app, &tunnel.id)
                    .await
                    .map_err(|(code, msg)| (tunnel.id.clone(), code, msg)),
            );
        }
        results
    }

    pub async fn all_statuses(&self) -> Vec<TunnelStatus> {
        let tunnels = {
            let conn = self.db.conn();
            TunnelRepository::list(&conn).unwrap_or_default()
        };
        let mut statuses = Vec::with_capacity(tunnels.len());
        for tunnel in tunnels {
            statuses.push(self.runtime.get_status(&tunnel.id, &tunnel.provider).await);
        }
        statuses
    }
}

/// Reads `tunnelId` from object args, defaulting to the default tunnel so
/// callers written for the single-server era keep working.
fn arg_tunnel_id(args: &Option<Value>) -> Result<String, ApiResponse<Value>> {
    let id = args
        .as_ref()
        .and_then(|v| v.get("tunnelId"))
        .and_then(|v| v.as_str())
        .unwrap_or(DEFAULT_TUNNEL_ID)
        .to_string();
    if TunnelRepository::is_valid_id(&id) {
        Ok(id)
    } else {
        Err(ApiResponse::fail("B1008", "Tunnel not found"))
    }
}

fn arg_tunnel_name(args: &Option<Value>) -> Result<Option<String>, ApiResponse<Value>> {
    match args
        .as_ref()
        .and_then(|v| v.get("name"))
        .and_then(|v| v.as_str())
    {
        None => Ok(None),
        Some(raw) => {
            let name = raw.trim();
            if name.is_empty() || name.chars().count() > MAX_TUNNEL_NAME_LEN {
                Err(ApiResponse::fail("B1000", "Invalid tunnel name"))
            } else {
                Ok(Some(name.to_string()))
            }
        }
    }
}

/// Reads the binary `provider` of version routes (defaults to frpc).
fn arg_provider(args: &Option<Value>) -> Result<String, ApiResponse<Value>> {
    let provider = args
        .as_ref()
        .and_then(|v| v.get("provider"))
        .and_then(|v| v.as_str())
        .unwrap_or(PROVIDER_FRPC);
    if TunnelRepository::is_supported_provider(provider) {
        Ok(provider.to_string())
    } else {
        Err(ApiResponse::fail(
            "B1000",
            format!("Unsupported provider: {}", provider),
        ))
    }
}

/// Reads a `path` argument given as a string or `{ path }`.
fn arg_path(args: &Option<Value>) -> String {
    match args {
        Some(Value::Object(map)) => map
            .get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    }
}

macro_rules! tunnel_id_or_return {
    ($args:expr) => {
        match arg_tunnel_id(&$args) {
            Ok(id) => id,
            Err(resp) => return resp,
        }
    };
}

/// In-app updates can only replace the install formats Tauri knows how to
/// update: the AppImage on Linux, the NSIS/MSI installers on Windows and the
/// .app bundle on macOS. Debug builds run from the dev target directory, so
/// they are never updated in place.
fn updater_supported() -> bool {
    if cfg!(debug_assertions) {
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("APPIMAGE").is_some()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

#[tauri::command]
pub async fn ipc_send(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    args: Option<Value>,
) -> Result<ApiResponse<Value>, String> {
    let result = handle_ipc_send(&app, &state, &path, args).await;
    Ok(result)
}

async fn handle_ipc_send(
    app: &AppHandle,
    state: &AppState,
    path: &str,
    args: Option<Value>,
) -> ApiResponse<Value> {
    match path {
        "discovery/getScopes" => ApiResponse::success(
            serde_json::to_value(state.discovery.scopes()).unwrap_or(Value::Null),
        ),
        "discovery/start" => {
            let request_id = args
                .as_ref()
                .and_then(|v| v.get("requestId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let scope_id = args
                .as_ref()
                .and_then(|v| v.get("scopeId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let network_version = args
                .as_ref()
                .and_then(|v| v.get("networkVersion"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let extra_networks: Vec<String> = args
                .as_ref()
                .and_then(|v| v.get("extraNetworks"))
                .and_then(Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            match state
                .discovery
                .start(request_id, scope_id, network_version, &extra_networks)
                .await
            {
                Ok(snapshot) => {
                    ApiResponse::success(serde_json::to_value(snapshot).unwrap_or(Value::Null))
                }
                Err(reason) => ApiResponse::fail_with_data(
                    "B1000",
                    "Discovery could not start",
                    serde_json::json!({"reason": reason}),
                ),
            }
        }
        "discovery/startDeep" => {
            let request_id = args
                .as_ref()
                .and_then(|v| v.get("requestId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let scope_id = args
                .as_ref()
                .and_then(|v| v.get("scopeId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let network_version = args
                .as_ref()
                .and_then(|v| v.get("networkVersion"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let target = args
                .as_ref()
                .and_then(|v| v.get("target"))
                .and_then(Value::as_str)
                .and_then(|value| value.parse::<std::net::IpAddr>().ok());
            let extra_networks: Vec<String> = args
                .as_ref()
                .and_then(|v| v.get("extraNetworks"))
                .and_then(Value::as_array)
                .map(|values| {
                    values
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let Some(target) = target else {
                return ApiResponse::fail_with_data(
                    "B1000",
                    "Discovery could not start",
                    serde_json::json!({"reason": "invalidArguments"}),
                );
            };
            match state
                .discovery
                .start_deep(
                    app.clone(),
                    request_id,
                    scope_id,
                    network_version,
                    target,
                    &extra_networks,
                )
                .await
            {
                Ok(snapshot) => {
                    ApiResponse::success(serde_json::to_value(snapshot).unwrap_or(Value::Null))
                }
                Err(reason) => ApiResponse::fail_with_data(
                    "B1000",
                    "Discovery could not start",
                    serde_json::json!({"reason": reason}),
                ),
            }
        }
        "discovery/activate" => {
            let scan_id = args
                .as_ref()
                .and_then(|v| v.get("scanId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            match state.discovery.activate(app.clone(), scan_id).await {
                Ok(snapshot) => {
                    ApiResponse::success(serde_json::to_value(snapshot).unwrap_or(Value::Null))
                }
                Err(reason) => ApiResponse::fail_with_data(
                    "B1000",
                    "Discovery could not activate",
                    serde_json::json!({"reason": reason}),
                ),
            }
        }
        "discovery/getSnapshot" => {
            let scan_id = args
                .as_ref()
                .and_then(|v| v.get("scanId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            // An empty scan id asks for the last finished round.
            let result = if scan_id.is_empty() {
                state.discovery.last().await
            } else {
                state.discovery.snapshot(scan_id).await
            };
            match result {
                Ok(snapshot) => {
                    ApiResponse::success(serde_json::to_value(snapshot).unwrap_or(Value::Null))
                }
                Err(reason) => ApiResponse::fail_with_data(
                    "B1000",
                    "Discovery snapshot unavailable",
                    serde_json::json!({"reason": reason}),
                ),
            }
        }
        "discovery/stop" => {
            let scan_id = args
                .as_ref()
                .and_then(|v| v.get("scanId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            match state.discovery.stop(app.clone(), scan_id).await {
                Ok(snapshot) => {
                    ApiResponse::success(serde_json::to_value(snapshot).unwrap_or(Value::Null))
                }
                Err(reason) => ApiResponse::fail_with_data(
                    "B1000",
                    "Discovery task unavailable",
                    serde_json::json!({"reason": reason}),
                ),
            }
        }
        // --- SERVER ---
        "server/getServerConfig" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let conn = state.db.conn();
            match ServerRepository::get_server_config(&conn, &tunnel_id) {
                Ok(cfg) => ApiResponse::success(serde_json::to_value(cfg).unwrap_or(Value::Null)),
                Err(rusqlite::Error::QueryReturnedNoRows) => {
                    ApiResponse::fail("B1008", "Tunnel not found")
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        // Saves only the tunnel's frpc settings; desktop settings are saved
        // through system/saveSystemConfig.
        "server/saveConfig" => {
            // Instance fields travel beside the frpc settings so the drawer can
            // save both with one action and one transaction.
            let name = match arg_tunnel_name(&args) {
                Ok(name) => name,
                Err(resp) => return resp,
            };
            let auto_start = args
                .as_ref()
                .and_then(|v| v.get("autoStart"))
                .and_then(|v| v.as_bool());
            if let Some(val) = args {
                match serde_json::from_value::<OpenSourceFrpcDesktopServer>(val) {
                    Ok(server) => {
                        if !TunnelRepository::is_valid_id(&server.id) {
                            return ApiResponse::fail("B1008", "Tunnel not found");
                        }
                        let mut conn = state.db.conn();
                        match ServerRepository::save_frpc_config(
                            &mut conn,
                            &server,
                            name.as_deref(),
                            auto_start,
                        ) {
                            Ok(()) => ApiResponse::success(
                                serde_json::to_value(&server).unwrap_or(Value::Null),
                            ),
                            Err(rusqlite::Error::QueryReturnedNoRows) => {
                                ApiResponse::fail("B1008", "Tunnel not found")
                            }
                            Err(e) => ApiResponse::internal_error(e.to_string()),
                        }
                    }
                    Err(e) => ApiResponse::internal_error(format!("Invalid server payload: {}", e)),
                }
            } else {
                ApiResponse::internal_error("Missing arguments for saveConfig")
            }
        }
        "server/resetAllConfig" => {
            state.runtime.stop_all(app).await;
            let removed: Vec<String> = {
                let conn = state.db.conn();
                TunnelRepository::list(&conn)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|t| t.id)
                    .filter(|id| id != DEFAULT_TUNNEL_ID)
                    .collect()
            };
            let conn = state.db.conn();
            match ServerRepository::reset_all_config(&conn) {
                Ok(()) => {
                    for id in &removed {
                        state.remove_tunnel_files(id);
                    }
                    // Resetting all config deletes the desktop namespace,
                    // including the app lock password and its locked flag.
                    state.set_locked(false);
                    let language = AppConfigRepository::get_system_config(&conn)
                        .map(|config| config.language)
                        .unwrap_or_else(|_| "en-US".to_string());
                    let _ = crate::refresh_tray_menu(app, &language, false, false);
                    match ServerRepository::get_server_config(&conn, DEFAULT_TUNNEL_ID) {
                        Ok(server) => ApiResponse::success(
                            serde_json::to_value(server).unwrap_or(Value::Null),
                        ),
                        Err(e) => ApiResponse::internal_error(e.to_string()),
                    }
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "server/exportConfig" => {
            let tunnel_id = tunnel_id_or_return!(args);
            // The SQLite guard is not Send, so keep it out of the future that
            // awaits the file dialog below.
            let (server, proxies) = {
                let conn = state.db.conn();
                let server = match ServerRepository::get_server_config(&conn, &tunnel_id) {
                    Ok(s) => s,
                    Err(e) => return ApiResponse::internal_error(e.to_string()),
                };
                let proxies = match ProxyRepository::get_proxies_by_server(&conn, &tunnel_id) {
                    Ok(p) => p,
                    Err(e) => return ApiResponse::internal_error(e.to_string()),
                };
                (server, proxies)
            };
            let log_path = state.tunnel_paths(&tunnel_id, PROVIDER_FRPC).log_path;
            let toml_str = format!(
                "# Generated by Frpc-Desktop v{}\n\
                 # Copyright (c) 2023 刘嘉伟\n\
                 # Project: https://github.com/luckjiawei/frpc-desktop\n\
                 # License: MIT\n\n{}",
                env!("CARGO_PKG_VERSION"),
                ConfigGenerator::gen_toml_config(&server, &proxies, &log_path)
            );

            // Async dialog keeps the webview responsive; the sync FileDialog
            // opens an app-modal loop and freezes the window until it closes.
            let Some(file) = rfd::AsyncFileDialog::new()
                .set_file_name("frpc.toml")
                .add_filter("TOML Config", &["toml"])
                .save_file()
                .await
            else {
                return ApiResponse::success(serde_json::json!({
                    "canceled": true,
                    "path": ""
                }));
            };
            if let Err(e) = tokio::fs::write(file.path(), &toml_str).await {
                return ApiResponse::internal_error(format!("Failed to write file: {}", e));
            }
            ApiResponse::success(serde_json::json!({
                "canceled": false,
                "path": file.path().to_string_lossy()
            }))
        }
        "tunnel/importTomlConfig" => {
            let name = match arg_tunnel_name(&args) {
                Ok(Some(name)) => name,
                Ok(None) => return ApiResponse::internal_error("Missing tunnel name"),
                Err(response) => return response,
            };
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("TOML Config", &["toml"])
                .pick_file()
                .await
            else {
                return ApiResponse::success(serde_json::json!({ "canceled": true }));
            };
            let content = match tokio::fs::read_to_string(file.path()).await {
                Ok(content) => content,
                Err(e) => {
                    // Keep reader diagnostics (including paths) out of the log.
                    log::error!("tunnel/importTomlConfig: failed to read file (B1000)");
                    return ApiResponse::internal_error(format!("Failed to read TOML file: {}", e));
                }
            };
            let mut conn = state.db.conn();
            match crate::db::config_import::import_toml_config(
                &mut conn,
                &name,
                &content,
                file.path().parent(),
            ) {
                Ok(tunnel) => ApiResponse::success(serde_json::json!({
                    "canceled": false,
                    "tunnel": tunnel
                })),
                Err(e) => {
                    // Import diagnostics may describe file contents; log only a
                    // stable code and keep the detailed message in the response.
                    log::warn!("tunnel/importTomlConfig: config import failed (B1000)");
                    ApiResponse::internal_error(e.to_string())
                }
            }
        }
        "tunnel/importLinkConfig" => {
            let name = match arg_tunnel_name(&args) {
                Ok(Some(name)) => name,
                Ok(None) => return ApiResponse::internal_error("Missing tunnel name"),
                Err(response) => return response,
            };
            let Some(payload) = args
                .as_ref()
                .and_then(|v| v.get("payload"))
                .and_then(|v| v.as_str())
            else {
                return ApiResponse::internal_error("Missing link payload");
            };
            let mut conn = state.db.conn();
            match crate::db::config_import::import_link_config(&mut conn, &name, payload) {
                Ok(tunnel) => {
                    ApiResponse::success(serde_json::to_value(tunnel).unwrap_or(Value::Null))
                }
                Err(e) if e.to_string() == "Invalid link content" => {
                    ApiResponse::fail("B1009", "Invalid link content")
                }
                Err(e) => ApiResponse::fail("B1000", e.to_string()),
            }
        }
        "system/getSystemConfig" => {
            let conn = state.db.conn();
            match AppConfigRepository::get_system_config(&conn) {
                Ok(sys) => ApiResponse::success(serde_json::to_value(sys).unwrap_or(Value::Null)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "system/saveSystemConfig" => {
            let Some(val) = args else {
                return ApiResponse::internal_error("Missing arguments for saveSystemConfig");
            };
            let config = match serde_json::from_value::<FrpcSystemConfiguration>(val) {
                Ok(c) => c,
                Err(e) => {
                    return ApiResponse::internal_error(format!("Invalid system payload: {}", e))
                }
            };
            if !matches!(config.language.as_str(), "zh-CN" | "zh-TW" | "en-US") {
                return ApiResponse::fail("B1000", "Invalid language");
            }
            if !crate::system::logger::is_valid_level(&config.app_log_level) {
                return ApiResponse::fail("B1000", "Invalid app log level");
            }
            if !crate::system::app_lock::is_valid_auto_lock_minutes(config.auto_lock_minutes) {
                return ApiResponse::fail("B1000", "Invalid auto lock minutes");
            }
            let conn = state.db.conn();
            let lock_enabled = AppConfigRepository::has_app_lock(&conn).unwrap_or(false);
            match AppConfigRepository::save_system_config(&conn, &config) {
                Ok(()) => {
                    use tauri_plugin_autostart::ManagerExt;
                    if config.launch_at_startup {
                        let _ = app.autolaunch().enable();
                    } else {
                        let _ = app.autolaunch().disable();
                    }
                    crate::system::logger::set_level(&config.app_log_level);
                    let _ = crate::refresh_tray_menu(
                        app,
                        &config.language,
                        lock_enabled,
                        state.is_locked(),
                    );
                    ApiResponse::success(serde_json::to_value(&config).unwrap_or(Value::Null))
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "server/getLanguage" => {
            let conn = state.db.conn();
            match AppConfigRepository::get_system_config(&conn) {
                Ok(sys) => ApiResponse::success(Value::String(sys.language)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "server/saveLanguage" => {
            let lang = match args {
                Some(Value::String(s)) => s,
                Some(Value::Object(map)) => map
                    .get("language")
                    .and_then(|v| v.as_str())
                    .unwrap_or("en-US")
                    .to_string(),
                _ => "en-US".to_string(),
            };
            let conn = state.db.conn();
            let lock_enabled = AppConfigRepository::has_app_lock(&conn).unwrap_or(false);
            match AppConfigRepository::save_language(&conn, &lang) {
                Ok(()) => {
                    let _ = crate::refresh_tray_menu(app, &lang, lock_enabled, state.is_locked());
                    ApiResponse::success_empty()
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }

        // --- PROXY ---
        "proxy/getAllProxies" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let conn = state.db.conn();
            match ProxyRepository::get_proxies_by_server(&conn, &tunnel_id) {
                Ok(list) => ApiResponse::success(serde_json::to_value(list).unwrap_or(Value::Null)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "proxy/createProxy" => {
            if let Some(val) = args {
                match serde_json::from_value::<FrpcProxy>(val) {
                    Ok(proxy) => {
                        if !TunnelRepository::is_valid_id(&proxy.server_id) {
                            return ApiResponse::fail("B1008", "Tunnel not found");
                        }
                        let conn = state.db.conn();
                        match ProxyRepository::create_proxy(&conn, proxy) {
                            Ok(created) => ApiResponse::success(
                                serde_json::to_value(created).unwrap_or(Value::Null),
                            ),
                            Err(e) => ApiResponse::internal_error(e.to_string()),
                        }
                    }
                    Err(e) => ApiResponse::internal_error(format!("Invalid proxy payload: {}", e)),
                }
            } else {
                ApiResponse::internal_error("Missing arguments for createProxy")
            }
        }
        "proxy/modifyProxy" => {
            if let Some(val) = args {
                match serde_json::from_value::<FrpcProxy>(val) {
                    Ok(proxy) => {
                        let conn = state.db.conn();
                        match ProxyRepository::modify_proxy(&conn, proxy) {
                            Ok(updated) => ApiResponse::success(
                                serde_json::to_value(updated).unwrap_or(Value::Null),
                            ),
                            Err(e) => ApiResponse::internal_error(e.to_string()),
                        }
                    }
                    Err(e) => ApiResponse::internal_error(format!("Invalid proxy payload: {}", e)),
                }
            } else {
                ApiResponse::internal_error("Missing arguments for modifyProxy")
            }
        }
        "proxy/deleteProxy" => {
            let proxy_id = match args {
                Some(Value::String(s)) => s,
                Some(Value::Object(map)) => map
                    .get("id")
                    .or_else(|| map.get("_id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                _ => String::new(),
            };
            if proxy_id.is_empty() {
                return ApiResponse::internal_error("Missing proxy id for deleteProxy");
            }
            let conn = state.db.conn();
            match ProxyRepository::delete_proxy(&conn, &proxy_id) {
                Ok(()) => ApiResponse::success_empty(),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "proxy/modifyProxyStatus" => {
            if let Some(Value::Object(map)) = args {
                let id = map
                    .get("id")
                    .or_else(|| map.get("_id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let status = map.get("status").and_then(|v| v.as_i64()).unwrap_or(1);
                let conn = state.db.conn();
                match ProxyRepository::modify_proxy_status(&conn, id, status) {
                    Ok(()) => ApiResponse::success_empty(),
                    Err(e) => ApiResponse::internal_error(e.to_string()),
                }
            } else {
                ApiResponse::internal_error("Invalid payload for modifyProxyStatus")
            }
        }
        // --- TUNNEL ---
        "tunnel/list" => {
            let conn = state.db.conn();
            match TunnelRepository::list_summaries(&conn) {
                Ok(list) => ApiResponse::success(serde_json::to_value(list).unwrap_or(Value::Null)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "tunnel/create" => {
            let name = match arg_tunnel_name(&args) {
                Ok(Some(name)) => name,
                Ok(None) => return ApiResponse::fail("B1000", "Invalid tunnel name"),
                Err(resp) => return resp,
            };
            let provider = match arg_provider(&args) {
                Ok(provider) => provider,
                Err(resp) => return resp,
            };
            let mut conn = state.db.conn();
            match TunnelRepository::create(&mut conn, &name, &provider) {
                Ok(tunnel) => {
                    ApiResponse::success(serde_json::to_value(tunnel).unwrap_or(Value::Null))
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "tunnel/update" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let name = match arg_tunnel_name(&args) {
                Ok(name) => name,
                Err(resp) => return resp,
            };
            let auto_start = args
                .as_ref()
                .and_then(|v| v.get("autoStart"))
                .and_then(|v| v.as_bool());
            let conn = state.db.conn();
            match TunnelRepository::update(&conn, &tunnel_id, name.as_deref(), auto_start) {
                Ok(Some(tunnel)) => {
                    ApiResponse::success(serde_json::to_value(tunnel).unwrap_or(Value::Null))
                }
                Ok(None) => ApiResponse::fail("B1008", "Tunnel not found"),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "tunnel/delete" => {
            let tunnel_id = tunnel_id_or_return!(args);
            state.runtime.stop(app, &tunnel_id).await;
            let deleted = {
                let conn = state.db.conn();
                TunnelRepository::delete(&conn, &tunnel_id)
            };
            match deleted {
                Ok(true) => {
                    state.runtime.forget(&tunnel_id).await;
                    state.remove_tunnel_files(&tunnel_id);
                    ApiResponse::success(serde_json::json!({ "tunnelId": tunnel_id }))
                }
                Ok(false) => ApiResponse::fail("B1008", "Tunnel not found"),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }

        // --- CLOUDFLARED ---
        "cloudflared/getConfig" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let conn = state.db.conn();
            match CloudflaredRepository::get(&conn, &tunnel_id) {
                Ok(Some(settings)) => {
                    ApiResponse::success(serde_json::to_value(settings).unwrap_or(Value::Null))
                }
                Ok(None) => ApiResponse::fail("B1008", "Tunnel not found"),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "cloudflared/saveConfig" => {
            let name = match arg_tunnel_name(&args) {
                Ok(name) => name,
                Err(resp) => return resp,
            };
            let auto_start = args
                .as_ref()
                .and_then(|v| v.get("autoStart"))
                .and_then(|v| v.as_bool());
            let Some(val) = args else {
                return ApiResponse::internal_error("Missing arguments for cloudflared/saveConfig");
            };
            let mut settings = match serde_json::from_value::<CloudflaredSettings>(val) {
                Ok(s) => s,
                Err(e) => {
                    return ApiResponse::internal_error(format!(
                        "Invalid cloudflared payload: {}",
                        e
                    ))
                }
            };
            if !TunnelRepository::is_valid_id(&settings.tunnel_id) {
                return ApiResponse::fail("B1008", "Tunnel not found");
            }
            settings.token = settings.token.trim().to_string();
            settings.custom_cloudflared_path = settings.custom_cloudflared_path.trim().to_string();
            if let Err(field) = CloudflaredRepository::validate(&settings) {
                return ApiResponse::fail("B1000", format!("Invalid {}", field));
            }
            let mut conn = state.db.conn();
            let result = (|| -> Result<(), rusqlite::Error> {
                let tx = conn.transaction()?;
                match TunnelRepository::find(&tx, &settings.tunnel_id)? {
                    Some(t) if t.provider == PROVIDER_CLOUDFLARED => {}
                    _ => return Err(rusqlite::Error::QueryReturnedNoRows),
                }
                CloudflaredRepository::save(&tx, &settings)?;
                if name.is_some() || auto_start.is_some() {
                    TunnelRepository::update(
                        &tx,
                        &settings.tunnel_id,
                        name.as_deref(),
                        auto_start,
                    )?;
                }
                tx.commit()
            })();
            match result {
                Ok(()) => {
                    ApiResponse::success(serde_json::json!({ "tunnelId": settings.tunnel_id }))
                }
                Err(rusqlite::Error::QueryReturnedNoRows) => {
                    ApiResponse::fail("B1008", "Tunnel not found")
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "cloudflared/detectPath" => {
            let res = FrpcDetector::detect_cloudflared();
            ApiResponse::success(serde_json::to_value(res).unwrap_or(Value::Null))
        }
        "cloudflared/validatePath" => {
            let path_str = arg_path(&args);
            if path_str.trim().is_empty() {
                return ApiResponse::success(
                    serde_json::json!({ "valid": false, "error": "路径为空" }),
                );
            }
            match FrpcDetector::validate_cloudflared_path(&path_str) {
                Ok(ver) => {
                    ApiResponse::success(serde_json::json!({ "valid": true, "version": ver }))
                }
                Err(e) => ApiResponse::success(serde_json::json!({ "valid": false, "error": e })),
            }
        }

        // --- LAUNCH ---
        "launch/getStatus" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let provider = {
                let conn = state.db.conn();
                TunnelRepository::find(&conn, &tunnel_id)
                    .ok()
                    .flatten()
                    .map(|t| t.provider)
                    .unwrap_or_else(|| PROVIDER_FRPC.to_string())
            };
            let status = state.runtime.get_status(&tunnel_id, &provider).await;
            ApiResponse::success(serde_json::to_value(status).unwrap_or(Value::Null))
        }
        "launch/getStatuses" => {
            let statuses = state.all_statuses().await;
            ApiResponse::success(serde_json::to_value(statuses).unwrap_or(Value::Null))
        }
        "launch/terminate" => {
            let tunnel_id = tunnel_id_or_return!(args);
            state.runtime.stop(app, &tunnel_id).await;
            ApiResponse::success(serde_json::json!({ "tunnelId": tunnel_id }))
        }
        "launch/launch" => {
            let tunnel_id = tunnel_id_or_return!(args);
            match state.launch_tunnel(app, &tunnel_id).await {
                Ok(status) => {
                    ApiResponse::success(serde_json::to_value(status).unwrap_or(Value::Null))
                }
                Err((code, msg)) => ApiResponse::fail_with_data(
                    code,
                    msg,
                    serde_json::json!({ "tunnelId": tunnel_id }),
                ),
            }
        }
        "launch/launchAll" => {
            let failures: Vec<Value> = state
                .launch_all(app, false)
                .await
                .into_iter()
                .filter_map(|r| r.err())
                .map(|(tunnel_id, code, message)| {
                    serde_json::json!({ "tunnelId": tunnel_id, "bizCode": code, "message": message })
                })
                .collect();
            ApiResponse::success(serde_json::json!({ "failures": failures }))
        }
        "launch/terminateAll" => {
            state.runtime.stop_all(app).await;
            ApiResponse::success_empty()
        }

        // --- VERSION ---
        "version/getVersions" => {
            let provider = match arg_provider(&args) {
                Ok(provider) => provider,
                Err(resp) => return resp,
            };
            let versions = state
                .version_mgr
                .get_catalog_versions(&state.db, &provider)
                .await;
            ApiResponse::success(serde_json::to_value(versions).unwrap_or(Value::Null))
        }
        "version/getDownloadedVersions" => {
            let conn = state.db.conn();
            match VersionRepository::get_downloaded_versions(&conn) {
                Ok(list) => ApiResponse::success(serde_json::to_value(list).unwrap_or(Value::Null)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "version/downloadVersion" => {
            let provider = match arg_provider(&args) {
                Ok(provider) => provider,
                Err(resp) => return resp,
            };
            let (rel_id, mirror) = match args {
                Some(Value::Object(ref map)) => {
                    let id = map
                        .get("githubReleaseId")
                        .or_else(|| map.get("version"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0);
                    let mirror = map
                        .get("mirrorId")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    (id, mirror)
                }
                Some(Value::Number(n)) => (n.as_i64().unwrap_or(0), None),
                _ => (0, None),
            };

            if rel_id <= 0 {
                return ApiResponse::internal_error("Invalid release ID");
            }

            let app_handle = app.clone();
            let res = state
                .version_mgr
                .download_version(&state.db, &provider, rel_id, mirror, move |percent| {
                    let _ = app_handle.emit(
                        "version/downloadVersion:hook",
                        ApiResponse::success(serde_json::json!({
                            "completed": false,
                            "percent": percent,
                            "githubReleaseId": rel_id
                        })),
                    );
                })
                .await;

            match res {
                Ok(_ver) => {
                    let resp_payload = serde_json::json!({
                        "completed": true,
                        "percent": 1.0,
                        "githubReleaseId": rel_id,
                        "provider": provider
                    });
                    let _ = app.emit(
                        "version/downloadVersion:hook",
                        ApiResponse::success(resp_payload.clone()),
                    );
                    ApiResponse::success(resp_payload)
                }
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "version/deleteDownloadedVersion" => {
            let rel_id = match args {
                Some(Value::Object(ref map)) => map
                    .get("githubReleaseId")
                    .or_else(|| map.get("version"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
                _ => 0,
            };
            if rel_id <= 0 {
                return ApiResponse::internal_error("Invalid release ID");
            }
            let conn = state.db.conn();
            match state.version_mgr.delete_version(&conn, rel_id) {
                Ok(()) => ApiResponse::success_empty(),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "version/importLocalFrpcVersion" => {
            let path_str = match args {
                Some(Value::Object(ref map)) => map
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string(),
                Some(Value::String(ref s)) => s.clone(),
                _ => String::new(),
            };

            let picked_path = if !path_str.trim().is_empty() {
                Some(PathBuf::from(path_str))
            } else {
                rfd::AsyncFileDialog::new()
                    .add_filter("Frpc Archive", &["tar.gz", "zip", "gz"])
                    .pick_file()
                    .await
                    .map(|file| file.path().to_path_buf())
            };

            match picked_path {
                Some(path_buf) => {
                    match state
                        .version_mgr
                        .import_local_file(&state.db, &path_buf)
                        .await
                    {
                        Ok(_) => ApiResponse::success(serde_json::json!({ "canceled": false })),
                        Err(e) => {
                            let msg = e.to_string();
                            if msg.starts_with("B1002:") {
                                ApiResponse::fail("B1002", msg.trim_start_matches("B1002:"))
                            } else if msg.starts_with("B1003:") {
                                ApiResponse::fail("B1003", msg.trim_start_matches("B1003:"))
                            } else if msg.starts_with("B1004:") {
                                ApiResponse::fail("B1004", msg.trim_start_matches("B1004:"))
                            } else {
                                ApiResponse::fail("B1000", msg)
                            }
                        }
                    }
                }
                None => ApiResponse::success(serde_json::json!({ "canceled": true })),
            }
        }
        "version/detectFrpcPath" => {
            let res = FrpcDetector::detect();
            ApiResponse::success(serde_json::to_value(res).unwrap_or(Value::Null))
        }
        "version/validateFrpcPath" => {
            let path_str = arg_path(&args);
            if path_str.trim().is_empty() {
                ApiResponse::success(serde_json::json!({
                    "valid": false,
                    "error": "路径为空"
                }))
            } else {
                match FrpcDetector::validate_path(&path_str) {
                    Ok(ver) => ApiResponse::success(serde_json::json!({
                        "valid": true,
                        "version": ver
                    })),
                    Err(e) => ApiResponse::success(serde_json::json!({
                        "valid": false,
                        "error": e
                    })),
                }
            }
        }

        // --- LOG ---
        "log/getFrpLogContent" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let lines =
                SystemService::read_log_tail(&state.stored_tunnel_paths(&tunnel_id).log_path, 500);
            ApiResponse::success(Value::String(lines.join("\n")))
        }
        "log/getAppLogContent" => {
            let lines = SystemService::read_log_tail(&state.app_log_path, 500);
            ApiResponse::success(Value::String(lines.join("\n")))
        }
        "log/watchFrpLog" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let path = state.stored_tunnel_paths(&tunnel_id).log_path;
            let snapshot = crate::log_stream::stream().watch_tunnel(&tunnel_id, &path);
            ApiResponse::success(serde_json::json!({
                "epoch": snapshot.epoch,
                "content": snapshot.content,
            }))
        }
        "log/unwatchFrpLog" => {
            let tunnel_id = tunnel_id_or_return!(args);
            crate::log_stream::stream().unwatch_tunnel(&tunnel_id);
            ApiResponse::success_empty()
        }
        "log/watchAppLog" => {
            let snapshot = crate::log_stream::stream().watch_app(&state.app_log_path);
            ApiResponse::success(serde_json::json!({
                "epoch": snapshot.epoch,
                "content": snapshot.content,
            }))
        }
        "log/unwatchAppLog" => {
            crate::log_stream::stream().unwatch_app();
            ApiResponse::success_empty()
        }
        "log/openFrpcLogFile" => {
            let tunnel_id = tunnel_id_or_return!(args);
            let _ = SystemService::open_path(&state.stored_tunnel_paths(&tunnel_id).log_path);
            ApiResponse::success_empty()
        }
        "log/openAppLogFile" => {
            let _ = SystemService::open_path(&state.app_log_path);
            ApiResponse::success_empty()
        }

        // --- SYSTEM ---
        "system/openUrl" => {
            if let Some(Value::Object(map)) = args {
                if let Some(url) = map.get("url").and_then(|v| v.as_str()) {
                    let _ = SystemService::open_url(url);
                }
            }
            ApiResponse::success_empty()
        }
        "system/relaunchApp" => {
            app.restart();
        }
        "server/getTheme" => {
            let conn = state.db.conn();
            match AppConfigRepository::get_theme(&conn) {
                Ok(theme) => ApiResponse::success(Value::String(theme)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "server/saveTheme" => {
            let theme = match args {
                Some(Value::String(s)) => s,
                Some(Value::Object(map)) => map
                    .get("theme")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                _ => String::new(),
            };
            if !AppConfigRepository::is_valid_theme(&theme) {
                return ApiResponse::fail("B1000", "Invalid theme");
            }
            let conn = state.db.conn();
            match AppConfigRepository::save_theme(&conn, &theme) {
                Ok(()) => ApiResponse::success(Value::String(theme)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "system/getGuideStatus" => {
            let conn = state.db.conn();
            match AppConfigRepository::is_guide_completed(&conn) {
                Ok(completed) => ApiResponse::success(Value::Bool(completed)),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "system/completeGuide" => {
            let conn = state.db.conn();
            match AppConfigRepository::save_guide_completed(&conn) {
                Ok(()) => ApiResponse::success_empty(),
                Err(e) => ApiResponse::internal_error(e.to_string()),
            }
        }
        "system/getAppLockStatus" => {
            let conn = state.db.conn();
            let enabled = AppConfigRepository::has_app_lock(&conn).unwrap_or(false);
            let config = AppConfigRepository::get_system_config(&conn).ok();
            let lock_on_startup = config
                .as_ref()
                .map(|config| config.lock_on_startup)
                .unwrap_or(true);
            let auto_lock_minutes = config
                .as_ref()
                .map(|config| config.auto_lock_minutes)
                .unwrap_or(0);
            ApiResponse::success(
                serde_json::to_value(AppLockStatus {
                    enabled,
                    lock_on_startup,
                    auto_lock_minutes,
                    locked: state.is_locked(),
                })
                .unwrap_or(Value::Null),
            )
        }
        "system/setAppLockState" => {
            let Some(requested) = args
                .as_ref()
                .and_then(|v| v.get("locked"))
                .and_then(Value::as_bool)
            else {
                return ApiResponse::fail("B1000", "Missing lock state");
            };
            let conn = state.db.conn();
            let lock_enabled = AppConfigRepository::has_app_lock(&conn).unwrap_or(false);
            // Locking without a password configured would leave no way to
            // unlock, so a lock request is ignored until a password exists.
            let locked = requested && lock_enabled;
            state.set_locked(locked);
            if lock_enabled {
                if let Err(e) = AppConfigRepository::save_app_locked(&conn, locked) {
                    log::warn!("Failed to persist app lock state: {}", e);
                }
            }
            let language = AppConfigRepository::get_system_config(&conn)
                .map(|config| config.language)
                .unwrap_or_else(|_| "en-US".to_string());
            let _ = crate::refresh_tray_menu(app, &language, lock_enabled, locked);
            ApiResponse::success_empty()
        }
        "system/setAppLockPassword" => {
            let new_password = args
                .as_ref()
                .and_then(|v| v.get("newPassword"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if let Err(message) = crate::system::app_lock::validate_new_password(new_password) {
                return ApiResponse::fail("B1000", message);
            }
            let current_password = args
                .as_ref()
                .and_then(|v| v.get("currentPassword"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let (existing_hash, language) = {
                let conn = state.db.conn();
                let hash = match AppConfigRepository::get_app_lock_hash(&conn) {
                    Ok(hash) => hash,
                    Err(e) => return ApiResponse::internal_error(e.to_string()),
                };
                let language = AppConfigRepository::get_system_config(&conn)
                    .map(|config| config.language)
                    .unwrap_or_else(|_| "en-US".to_string());
                (hash, language)
            };
            if let Some(hash) = existing_hash {
                if !crate::system::app_lock::verify_password(current_password, &hash) {
                    return ApiResponse::fail("B1009", "Incorrect password");
                }
            }
            let hash = match crate::system::app_lock::hash_password(new_password) {
                Ok(hash) => hash,
                Err(e) => return ApiResponse::internal_error(e),
            };
            {
                let conn = state.db.conn();
                if let Err(e) = AppConfigRepository::save_app_lock_hash(&conn, &hash) {
                    return ApiResponse::internal_error(e.to_string());
                }
            }
            let _ = crate::refresh_tray_menu(app, &language, true, state.is_locked());
            ApiResponse::success_empty()
        }
        "system/removeAppLockPassword" => {
            let password = args
                .as_ref()
                .and_then(|v| v.get("password"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let (existing_hash, language) = {
                let conn = state.db.conn();
                let hash = match AppConfigRepository::get_app_lock_hash(&conn) {
                    Ok(hash) => hash,
                    Err(e) => return ApiResponse::internal_error(e.to_string()),
                };
                let language = AppConfigRepository::get_system_config(&conn)
                    .map(|config| config.language)
                    .unwrap_or_else(|_| "en-US".to_string());
                (hash, language)
            };
            let Some(hash) = existing_hash else {
                return ApiResponse::fail("B1000", "App lock is not set");
            };
            if !crate::system::app_lock::verify_password(password, &hash) {
                return ApiResponse::fail("B1009", "Incorrect password");
            }
            {
                let conn = state.db.conn();
                if let Err(e) = AppConfigRepository::remove_app_lock_hash(&conn) {
                    return ApiResponse::internal_error(e.to_string());
                }
                if let Err(e) = AppConfigRepository::save_app_locked(&conn, false) {
                    return ApiResponse::internal_error(e.to_string());
                }
            }
            state.set_locked(false);
            let _ = crate::refresh_tray_menu(app, &language, false, false);
            ApiResponse::success_empty()
        }
        "system/verifyAppLockPassword" => {
            let password = args
                .as_ref()
                .and_then(|v| v.get("password"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let existing_hash = {
                let conn = state.db.conn();
                match AppConfigRepository::get_app_lock_hash(&conn) {
                    Ok(hash) => hash,
                    Err(e) => return ApiResponse::internal_error(e.to_string()),
                }
            };
            let Some(hash) = existing_hash else {
                return ApiResponse::fail("B1000", "App lock is not set");
            };
            if crate::system::app_lock::verify_password(password, &hash) {
                ApiResponse::success(Value::Bool(true))
            } else {
                ApiResponse::fail("B1009", "Incorrect password")
            }
        }
        "system/openAppData" => {
            let _ = SystemService::open_path(&state.app_data_dir);
            ApiResponse::success_empty()
        }
        "system/selectLocalFile" => {
            // Async dialog keeps the webview responsive while the picker is open.
            let mut dialog = rfd::AsyncFileDialog::new();
            if let Some(Value::Object(map)) = args {
                let name = map.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if let Some(Value::Array(exts)) = map.get("extensions") {
                    let ext_strs: Vec<&str> = exts.iter().filter_map(|e| e.as_str()).collect();
                    if !ext_strs.is_empty() {
                        dialog = dialog.add_filter(name, &ext_strs);
                    }
                }
            }
            if let Some(file) = dialog.pick_file().await {
                ApiResponse::success(serde_json::json!({
                    "canceled": false,
                    "path": file.path().to_string_lossy()
                }))
            } else {
                ApiResponse::success(serde_json::json!({
                    "canceled": true,
                    "path": ""
                }))
            }
        }
        "system/updater/check" => {
            if !updater_supported() {
                return ApiResponse::success(serde_json::json!({
                    "supported": false,
                    "available": false
                }));
            }

            let updater = match app.updater() {
                Ok(updater) => updater,
                Err(e) => return ApiResponse::internal_error(e.to_string()),
            };

            match updater.check().await {
                Ok(Some(update)) => ApiResponse::success(serde_json::json!({
                    "supported": true,
                    "available": true,
                    "currentVersion": update.current_version,
                    "version": update.version,
                    "body": update.body
                })),
                Ok(None) => ApiResponse::success(serde_json::json!({
                    "supported": true,
                    "available": false,
                    "currentVersion": env!("CARGO_PKG_VERSION")
                })),
                Err(e) => {
                    log::warn!("Failed to check for updates: {}", e);
                    ApiResponse::internal_error(e.to_string())
                }
            }
        }
        "system/updater/install" => {
            if !updater_supported() {
                return ApiResponse::fail(
                    "B1010",
                    "This installation does not support in-app updates",
                );
            }

            let updater = match app.updater() {
                Ok(updater) => updater,
                Err(e) => return ApiResponse::internal_error(e.to_string()),
            };

            let update = match updater.check().await {
                Ok(Some(update)) => update,
                Ok(None) => {
                    return ApiResponse::success(serde_json::json!({
                        "installed": false,
                        "reason": "upToDate"
                    }))
                }
                Err(e) => {
                    log::warn!("Failed to check for updates before install: {}", e);
                    return ApiResponse::internal_error(e.to_string());
                }
            };

            let chunk_app = app.clone();
            let finish_app = app.clone();
            let bytes = match update
                .download(
                    move |chunk_length, content_length| {
                        let _ = chunk_app.emit(
                            "updater:progress",
                            ApiResponse::success(serde_json::json!({
                                "event": "progress",
                                "chunkLength": chunk_length,
                                "contentLength": content_length
                            })),
                        );
                    },
                    move || {
                        let _ = finish_app.emit(
                            "updater:progress",
                            ApiResponse::success(serde_json::json!({
                                "event": "installing"
                            })),
                        );
                    },
                )
                .await
            {
                Ok(bytes) => bytes,
                Err(e) => {
                    log::warn!("Failed to download update: {}", e);
                    return ApiResponse::internal_error(e.to_string());
                }
            };

            // Windows installs replace the app and terminate the process with
            // std::process::exit, so the regular RunEvent cleanup would not
            // run. Stop frpc/cloudflared children first for every platform.
            state.discovery.shutdown().await;
            state.runtime.stop_all(app).await;

            match update.install(bytes) {
                Ok(()) => {
                    let _ = app.emit(
                        "updater:progress",
                        ApiResponse::success(serde_json::json!({ "event": "installed" })),
                    );
                    ApiResponse::success(serde_json::json!({ "installed": true }))
                }
                Err(e) => {
                    log::warn!("Failed to install update: {}", e);
                    ApiResponse::internal_error(e.to_string())
                }
            }
        }
        "system/getFrpcDesktopGithubLastRelease" => {
            let manual = args
                .as_ref()
                .and_then(|v| v.get("manual"))
                .and_then(|m| m.as_bool())
                .unwrap_or(false);

            if let Some(release) = SystemService::check_latest_release().await {
                ApiResponse::success(serde_json::json!({
                    "manual": manual,
                    "version": release
                }))
            } else {
                ApiResponse::success(serde_json::json!({
                    "manual": manual,
                    "version": serde_json::Value::Null
                }))
            }
        }
        // --- DIAGNOSTICS ---
        "diagnostics/export" => {
            let Some(val) = args else {
                return ApiResponse::internal_error("Missing arguments for diagnostics/export");
            };
            let request = match serde_json::from_value::<ExportRequest>(val) {
                Ok(request) => request,
                Err(e) => {
                    return ApiResponse::fail(
                        "B1000",
                        format!("Invalid diagnostics payload: {}", e),
                    )
                }
            };
            let paths = DiagnosticsPaths {
                config_dir: state.config_dir.clone(),
                log_dir: state.log_dir.clone(),
                app_log_path: state.app_log_path.clone(),
                downloads_dir: dirs::download_dir()
                    .or_else(dirs::home_dir)
                    .unwrap_or_else(|| PathBuf::from(".")),
            };
            match run_export(app.clone(), &state.db, &state.runtime, paths, request).await {
                Ok(result) => {
                    ApiResponse::success(serde_json::to_value(result).unwrap_or(Value::Null))
                }
                Err(message) if message == "Tunnel not found" => {
                    ApiResponse::fail("B1008", message)
                }
                Err(message) => ApiResponse::internal_error(message),
            }
        }

        unknown => {
            log::warn!("Unhandled IPC path: {}", unknown);
            ApiResponse::internal_error(format!("Unhandled path: {}", unknown))
        }
    }
}
