mod app;
mod commands;
mod error;
mod gemini;
mod crypto;
mod platform;
mod security;
mod storage;
mod state;

use app::shortcuts::{register_shortcuts, shutdown_shortcuts};
use app::tray::setup_tray;
use app::windows::{
    apply_main_window_vibrancy, focus_on_second_instance, hide_panel, MAIN_WINDOW_LABEL,
    PANEL_WINDOW_LABEL,
};
use state::AppState;
use tauri::{Emitter, Manager, RunEvent, WindowEvent};

pub fn run() {
    let app = tauri::Builder::default()
        // Single-instance MUST be registered first to intercept duplicate launches immediately.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            focus_on_second_instance(app);
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_panel_state,
            commands::set_panel_mode,
            commands::hide_panel_window,
            commands::open_main_window,
            commands::get_main_state,
            commands::get_shortcut_statuses,
            commands::get_api_key_status,
            commands::save_api_key,
            commands::delete_api_key,
            commands::get_gemini_config,
            commands::set_gemini_model,
            commands::test_gemini_connection,
            commands::lookup_word,
            commands::copy_to_clipboard,
            commands::quit_app,
            commands::get_security_status,
            commands::setup_master_password,
            commands::unlock_lexora,
            commands::change_master_password,
            commands::lock_lexora,
            commands::authorize_secret_access,
            commands::set_inactivity_timeout,
            commands::record_user_activity,
        ])
        .setup(|app| {
            if let Some(main_window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
                apply_main_window_vibrancy(&main_window);
            }

            setup_tray(app.handle())?;
            register_shortcuts(app.handle());
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));
                loop {
                    interval.tick().await;
                    let state = app_handle.state::<AppState>();
                    let locked = crate::platform::workstation_is_locked();
                    if locked {
                        let _ = crate::security::auth::lock(&state);
                    }
                    if locked || crate::security::auth::lock_if_inactive(&state).unwrap_or(false) {
                        let _ = app_handle.emit("lexora://security-locked", ());
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                if window.label() == PANEL_WINDOW_LABEL {
                    let _ = hide_panel(window.app_handle());
                } else {
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building Lexora");

    app.run(|_app_handle, event| {
        if let RunEvent::Exit = event {
            shutdown_shortcuts();
        }
    });
}
