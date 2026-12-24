pub mod commands;
pub mod config_gen;
pub mod db;
pub mod diagnostics;
pub mod discovery;
pub mod downloader;
pub mod log_stream;
pub mod models;
pub mod process;
pub mod providers;
pub mod system;

use commands::{ipc_send, AppState};
use db::DbManager;
use downloader::VersionManager;
use process::RuntimeManager;
use std::fs;
use std::path::PathBuf;
use system::SystemService;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};

/// Tray menu labels follow the language saved in the app config.
fn tray_labels(
    language: &str,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    if language == "zh-CN" {
        ("显示主窗口", "全部启动", "全部停止", "锁定", "退出")
    } else if language == "zh-TW" {
        ("顯示主視窗", "全部啟動", "全部停止", "鎖定", "結束")
    } else {
        ("Show Window", "Start All", "Stop All", "Lock", "Quit")
    }
}

/// Rebuild the tray menu so its labels match `language`. The lock entry is
/// only present once an app-lock password has been configured. While `locked`,
/// the tunnel actions stay visible but disabled.
pub fn refresh_tray_menu(
    app: &tauri::AppHandle,
    language: &str,
    lock_enabled: bool,
    locked: bool,
) -> tauri::Result<()> {
    let (show, start_all, stop_all, lock, quit) = tray_labels(language);
    let show_i = MenuItem::with_id(app, "show", show, true, None::<&str>)?;
    let start_all_i = MenuItem::with_id(app, "startAll", start_all, !locked, None::<&str>)?;
    let stop_all_i = MenuItem::with_id(app, "stopAll", stop_all, !locked, None::<&str>)?;
    let lock_i = MenuItem::with_id(app, "lock", lock, true, None::<&str>)?;
    let quit_i = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
    let menu = if lock_enabled {
        Menu::with_items(app, &[&show_i, &start_all_i, &stop_all_i, &lock_i, &quit_i])?
    } else {
        Menu::with_items(app, &[&show_i, &start_all_i, &stop_all_i, &quit_i])?
    };
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu))?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--silent"]),
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
                #[cfg(target_os = "macos")]
                {
                    let app = window.app_handle();
                    let _ = app.set_dock_visibility(false);
                    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
                }
            }
        })
        .setup(|app| {
            // Keep the same data dir as Electron's app.getPath("userData") so
            // 1.x users keep their SQLite database, logs and downloaded frpc.
            let base_dir = dirs::config_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Frpc-Desktop");
            let _ = fs::create_dir_all(&base_dir);

            let db_dir = base_dir.join("db");
            let config_dir = base_dir.join("config");
            let log_dir = base_dir.join("log");
            let _ = fs::create_dir_all(&config_dir);
            let _ = fs::create_dir_all(&log_dir);

            let app_log_path = log_dir.join("main.log");
            system::logger::init(&app_log_path);
            log::info!("Frpc-Desktop v{} starting", env!("CARGO_PKG_VERSION"));

            let db = DbManager::init(&db_dir)?;
            let version_mgr = VersionManager::new(&base_dir);

            let app_state = AppState {
                db,
                runtime: RuntimeManager::new(),
                discovery: std::sync::Arc::new(discovery::DiscoveryManager::new()),
                version_mgr,
                app_data_dir: base_dir,
                config_dir,
                log_dir,
                app_log_path,
                locked: std::sync::atomic::AtomicBool::new(false),
            };

            app.manage(app_state);
            log_stream::attach(app.handle().clone());

            // The logger starts with the build default; apply the level saved
            // in desktop settings now that the database is available.
            {
                let state = app.state::<AppState>();
                let conn = state.db.conn();
                if let Ok(config) =
                    db::app_config_repo::AppConfigRepository::get_system_config(&conn)
                {
                    system::logger::set_level(&config.app_log_level);
                }
            }

            // Start background system usage poller
            SystemService::start_usage_poller(app.handle().clone());

            // Build Tray: labels follow the language saved in the app config
            let (language, lock_enabled, lock_on_startup) = {
                let state = app.state::<AppState>();
                let conn = state.db.conn();
                let system = db::app_config_repo::AppConfigRepository::get_system_config(&conn);
                let language = system
                    .as_ref()
                    .map(|config| config.language.clone())
                    .unwrap_or_else(|_| "en-US".to_string());
                let lock_on_startup = system
                    .as_ref()
                    .map(|config| config.lock_on_startup)
                    .unwrap_or(true);
                let lock_enabled =
                    db::app_config_repo::AppConfigRepository::has_app_lock(&conn).unwrap_or(false);
                (language, lock_enabled, lock_on_startup)
            };
            // The renderer owns the lock screen, but starting locked here stops
            // tray start/stop actions until it reports the real state.
            let locked = lock_enabled && lock_on_startup;
            app.state::<AppState>().set_locked(locked);
            let (show, start_all, stop_all, lock, quit) = tray_labels(&language);
            let show_i = MenuItem::with_id(app, "show", show, true, None::<&str>)?;
            let start_all_i = MenuItem::with_id(app, "startAll", start_all, !locked, None::<&str>)?;
            let stop_all_i = MenuItem::with_id(app, "stopAll", stop_all, !locked, None::<&str>)?;
            let lock_i = MenuItem::with_id(app, "lock", lock, true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", quit, true, None::<&str>)?;
            let menu = if lock_enabled {
                Menu::with_items(app, &[&show_i, &start_all_i, &stop_all_i, &lock_i, &quit_i])?
            } else {
                Menu::with_items(app, &[&show_i, &start_all_i, &stop_all_i, &quit_i])?
            };

            let tray_builder = TrayIconBuilder::with_id("main")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show" => {
                        #[cfg(target_os = "macos")]
                        {
                            let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
                            let _ = app.set_dock_visibility(true);
                        }
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "startAll" => {
                        // The lock screen owns the UI; do not let the tray
                        // change tunnel state behind it.
                        if app.state::<AppState>().is_locked() {
                            return;
                        }
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            let state = app_handle.state::<AppState>();
                            for result in state.launch_all(&app_handle, false).await {
                                if let Err((id, code, msg)) = result {
                                    log::warn!("Start tunnel {} failed: [{}]: {}", id, code, msg);
                                }
                            }
                        });
                    }
                    "stopAll" => {
                        if app.state::<AppState>().is_locked() {
                            return;
                        }
                        let runtime = app.state::<AppState>().runtime.clone();
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Err(err) = runtime.stop_all(&app_handle).await {
                                log::warn!("Failed to stop all tunnels: {}", err);
                            }
                        });
                    }
                    "lock" => {
                        // The renderer owns the locked state; this only asks it
                        // to cover the UI. It is a no-op before the window has
                        // finished loading its listeners.
                        app.state::<AppState>().set_locked(true);
                        let _ = crate::refresh_tray_menu(app, &language, lock_enabled, true);
                        let _ = app.emit(
                            "app:lock",
                            crate::models::ApiResponse::<serde_json::Value>::success(
                                serde_json::Value::Null,
                            ),
                        );
                    }
                    "quit" => {
                        let runtime = app.state::<AppState>().runtime.clone();
                        let app_handle = app.clone();
                        tauri::async_runtime::spawn(async move {
                            if let Err(err) = runtime.stop_all(&app_handle).await {
                                log::warn!("Failed to stop all tunnels: {}", err);
                            }
                            app_handle.exit(0);
                        });
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        #[cfg(target_os = "macos")]
                        {
                            let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
                            let _ = app.set_dock_visibility(true);
                        }
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                });

            // macOS menu bar icons are template images: the alpha mask is drawn in
            // the menu bar's own color, so the icon stays monochrome and adapts to
            // light/dark mode. Other platforms keep the full-color logo.
            #[cfg(target_os = "macos")]
            let tray_icon =
                tauri::image::Image::from_bytes(include_bytes!("../../public/logo/only/64x64.png"))
                    .ok();
            #[cfg(not(target_os = "macos"))]
            let tray_icon =
                tauri::image::Image::from_bytes(include_bytes!("../../public/logo/only/32x32.png"))
                    .ok();
            let icon_ref = tray_icon.as_ref().or_else(|| app.default_window_icon());

            if let Some(icon) = icon_ref {
                #[cfg(target_os = "macos")]
                let tray_builder = tray_builder.icon_as_template(true);
                let _ = tray_builder.icon(icon.clone()).build(app)?;
            } else {
                let _ = tray_builder.build(app)?;
            }
            let system_cfg = {
                let state = app.state::<AppState>();
                let conn = state.db.conn();
                db::app_config_repo::AppConfigRepository::get_system_config(&conn).ok()
            };

            let is_silent = std::env::args().any(|a| a == "--silent");
            if let Some(system) = system_cfg {
                use tauri_plugin_autostart::ManagerExt;
                if system.launch_at_startup {
                    let _ = app.autolaunch().enable();
                } else {
                    let _ = app.autolaunch().disable();
                }

                if !is_silent && !system.silent_startup {
                    #[cfg(target_os = "macos")]
                    {
                        let _ = app
                            .handle()
                            .set_activation_policy(tauri::ActivationPolicy::Regular);
                        let _ = app.handle().set_dock_visibility(true);
                    }
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                } else {
                    #[cfg(target_os = "macos")]
                    {
                        let _ = app.handle().set_dock_visibility(false);
                        let _ = app
                            .handle()
                            .set_activation_policy(tauri::ActivationPolicy::Accessory);
                    }
                }

                if system.auto_connect_on_startup {
                    let app_handle = app.handle().clone();
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                        let state = app_handle.state::<AppState>();
                        for result in state.launch_all(&app_handle, true).await {
                            if let Err((id, code, msg)) = result {
                                log::warn!(
                                    "Auto connect tunnel {} on startup failed: [{}]: {}",
                                    id,
                                    code,
                                    msg
                                );
                            }
                        }
                    });
                }
            } else if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "macos")]
                {
                    let _ = app
                        .handle()
                        .set_activation_policy(tauri::ActivationPolicy::Regular);
                    let _ = app.handle().set_dock_visibility(true);
                }
                let _ = window.show();
                let _ = window.set_focus();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![ipc_send])
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(|app_handle, event| {
            if let tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit = event {
                let runtime = app_handle.state::<AppState>().runtime.clone();
                let discovery = app_handle.state::<AppState>().discovery.clone();
                let app = app_handle.clone();
                tauri::async_runtime::block_on(async move {
                    discovery.shutdown().await;
                    if let Err(err) = runtime.stop_all(&app).await {
                        log::warn!("Failed to stop all tunnels: {}", err);
                    }
                });
            }
        });
}
