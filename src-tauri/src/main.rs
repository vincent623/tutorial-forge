// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod state;

use state::AppState;
use std::sync::Arc;
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut};
use tracing::{error, info};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(EnvFilter::from_default_env().add_directive("tutorial_forge=debug".parse().unwrap()))
        .init();

    info!("Starting TutorialForge...");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let app_state = Arc::new(AppState::new()?);
            app.manage(app_state.clone());

            // Register global shortcut for screenshot (Cmd+Shift+S on Mac)
            let shortcut = Shortcut::new(Some(Modifiers::SUPER | Modifiers::SHIFT), Code::KeyS);
            let app_handle = app.handle().clone();
            let state_for_shortcut = app_state.clone();

            if let Err(e) = app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, _event| {
                info!("Screenshot shortcut triggered");

                // Capture screenshot
                let result = {
                    let mut capturer = state_for_shortcut.capturer.lock().unwrap();
                    capturer.capture_primary()
                };

                match result {
                    Ok(step) => {
                        {
                            let mut tutorial = state_for_shortcut.tutorial.lock().unwrap();
                            tutorial.add_step(step.clone());
                        }
                        // Emit event to frontend
                        let _ = app_handle.emit("shortcut-capture", step);
                        info!("Screenshot captured via shortcut");
                    }
                    Err(e) => {
                        error!("Shortcut capture failed: {}", e);
                    }
                }
            }) {
                error!("Failed to register shortcut: {}", e);
            } else {
                info!("Global shortcut registered: Cmd+Shift+S");
            }

            info!("TutorialForge initialized successfully");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::capture_screenshot,
            commands::start_monitoring,
            commands::stop_monitoring,
            commands::get_tutorial,
            commands::save_tutorial,
            commands::load_tutorial,
            commands::update_step_description,
            commands::delete_step,
            commands::reorder_steps,
            commands::generate_ai_description,
            commands::export_tutorial,
            commands::get_settings,
            commands::save_settings,
            commands::list_screens,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
