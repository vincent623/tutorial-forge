//! Tauri commands

use crate::state::AppState;
use forge_ai::{create_provider, DescriptionRequest};
use forge_capture::{ScreenCapturer, ScreenInfo};
use forge_core::{AppSettings, Tutorial, TutorialStep};
use forge_export::{export_tutorial_to_string, ExportFormat};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::{Emitter, State};
use tracing::{debug, error, info};
use uuid::Uuid;

#[derive(Serialize)]
pub struct CommandResult<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

impl<T> CommandResult<T> {
    fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    fn err(msg: impl ToString) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.to_string()),
        }
    }
}

/// Capture a screenshot manually
#[tauri::command]
pub async fn capture_screenshot(
    state: State<'_, Arc<AppState>>,
) -> Result<CommandResult<TutorialStep>, ()> {
    info!("Manual screenshot capture requested");

    let result = {
        let mut capturer = state.capturer.lock().unwrap();
        capturer.capture_primary()
    };

    match result {
        Ok(step) => {
            let mut tutorial = state.tutorial.lock().unwrap();
            let step_clone = step.clone();
            tutorial.add_step(step);
            info!("Screenshot captured and added to tutorial");
            Ok(CommandResult::ok(step_clone))
        }
        Err(e) => {
            error!("Failed to capture screenshot: {}", e);
            Ok(CommandResult::err(format!("Capture failed: {}", e)))
        }
    }
}

/// Start input monitoring for auto-capture
#[tauri::command]
pub async fn start_monitoring(
    state: State<'_, Arc<AppState>>,
    app_handle: tauri::AppHandle,
) -> Result<CommandResult<bool>, ()> {
    {
        let mut is_monitoring = state.is_monitoring.lock().unwrap();
        if *is_monitoring {
            return Ok(CommandResult::ok(true));
        }
        *is_monitoring = true;
    }

    // Start the input monitor
    let receiver = {
        let mut monitor = state.input_monitor.lock().unwrap();
        monitor.start();
        monitor.take_receiver()
    };

    if let Some(rx) = receiver {
        let state_clone = state.inner().clone();
        let app_handle_clone = app_handle.clone();

        // Spawn a thread to listen for input events and trigger captures
        std::thread::spawn(move || {
            info!("Input event listener started");
            while let Ok(event) = rx.recv() {
                // Check if still monitoring
                let is_monitoring = state_clone.is_monitoring.lock().unwrap();
                if !*is_monitoring {
                    break;
                }
                drop(is_monitoring);

                debug!("Auto-capture triggered by {:?}", event.action_type);

                // Capture screenshot with deduplication
                let result = {
                    let mut capturer = state_clone.capturer.lock().unwrap();
                    capturer.capture_primary_auto()
                };

                match result {
                    Ok(mut step) => {
                        step.action_type = event.action_type;
                        if let Some(pos) = event.position {
                            step.click_position = Some(pos);
                        }

                        let step_clone = step.clone();
                        {
                            let mut tutorial = state_clone.tutorial.lock().unwrap();
                            tutorial.add_step(step);
                        }

                        // Emit event to frontend
                        let _ = app_handle_clone.emit("auto-capture", step_clone);
                        info!("Auto-capture completed");
                    }
                    Err(e) => {
                        error!("Auto-capture failed: {}", e);
                    }
                }
            }
            info!("Input event listener stopped");
        });
    }

    info!("Input monitoring started");
    Ok(CommandResult::ok(true))
}

/// Stop input monitoring
#[tauri::command]
pub async fn stop_monitoring(state: State<'_, Arc<AppState>>) -> Result<CommandResult<bool>, ()> {
    {
        let mut is_monitoring = state.is_monitoring.lock().unwrap();
        *is_monitoring = false;
    }

    {
        let mut monitor = state.input_monitor.lock().unwrap();
        monitor.stop();
    }

    info!("Input monitoring stopped");
    Ok(CommandResult::ok(false))
}

/// Get current tutorial
#[tauri::command]
pub async fn get_tutorial(state: State<'_, Arc<AppState>>) -> Result<CommandResult<Tutorial>, ()> {
    let tutorial = state.tutorial.lock().unwrap();
    Ok(CommandResult::ok(tutorial.clone()))
}

/// Save tutorial to file
#[tauri::command]
pub async fn save_tutorial(
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<CommandResult<bool>, ()> {
    let tutorial = state.tutorial.lock().unwrap();
    let json = serde_json::to_string_pretty(&*tutorial);

    match json {
        Ok(content) => match std::fs::write(&path, content) {
            Ok(_) => {
                info!("Tutorial saved to {}", path);
                Ok(CommandResult::ok(true))
            }
            Err(e) => Ok(CommandResult::err(format!("Failed to save: {}", e))),
        },
        Err(e) => Ok(CommandResult::err(format!("Serialization error: {}", e))),
    }
}

/// Load tutorial from file
#[tauri::command]
pub async fn load_tutorial(
    state: State<'_, Arc<AppState>>,
    path: String,
) -> Result<CommandResult<Tutorial>, ()> {
    match std::fs::read_to_string(&path) {
        Ok(content) => match serde_json::from_str::<Tutorial>(&content) {
            Ok(loaded) => {
                let mut tutorial = state.tutorial.lock().unwrap();
                *tutorial = loaded.clone();
                info!("Tutorial loaded from {}", path);
                Ok(CommandResult::ok(loaded))
            }
            Err(e) => Ok(CommandResult::err(format!("Parse error: {}", e))),
        },
        Err(e) => Ok(CommandResult::err(format!("Read error: {}", e))),
    }
}

/// Update step description
#[tauri::command]
pub async fn update_step_description(
    state: State<'_, Arc<AppState>>,
    step_id: String,
    description: String,
) -> Result<CommandResult<bool>, ()> {
    let uuid = match Uuid::parse_str(&step_id) {
        Ok(u) => u,
        Err(_) => return Ok(CommandResult::err("Invalid step ID")),
    };

    let mut tutorial = state.tutorial.lock().unwrap();
    if let Some(step) = tutorial.steps.iter_mut().find(|s| s.id == uuid) {
        step.description = description;
        debug!("Updated description for step {}", step_id);
        Ok(CommandResult::ok(true))
    } else {
        Ok(CommandResult::err("Step not found"))
    }
}

/// Delete a step
#[tauri::command]
pub async fn delete_step(
    state: State<'_, Arc<AppState>>,
    step_id: String,
) -> Result<CommandResult<bool>, ()> {
    let uuid = match Uuid::parse_str(&step_id) {
        Ok(u) => u,
        Err(_) => return Ok(CommandResult::err("Invalid step ID")),
    };

    let mut tutorial = state.tutorial.lock().unwrap();
    tutorial.remove_step(uuid);
    info!("Deleted step {}", step_id);
    Ok(CommandResult::ok(true))
}

/// Reorder steps
#[tauri::command]
pub async fn reorder_steps(
    state: State<'_, Arc<AppState>>,
    step_id: String,
    new_order: usize,
) -> Result<CommandResult<bool>, ()> {
    let uuid = match Uuid::parse_str(&step_id) {
        Ok(u) => u,
        Err(_) => return Ok(CommandResult::err("Invalid step ID")),
    };

    let mut tutorial = state.tutorial.lock().unwrap();
    tutorial.reorder_step(uuid, new_order);
    debug!("Reordered step {} to position {}", step_id, new_order);
    Ok(CommandResult::ok(true))
}

/// Generate AI description for a step
#[tauri::command]
pub async fn generate_ai_description(
    state: State<'_, Arc<AppState>>,
    step_id: String,
) -> Result<CommandResult<String>, ()> {
    let uuid = match Uuid::parse_str(&step_id) {
        Ok(u) => u,
        Err(_) => return Ok(CommandResult::err("Invalid step ID")),
    };

    let (image_base64, prev_desc, ai_config) = {
        let tutorial = state.tutorial.lock().unwrap();
        let settings = state.settings.lock().unwrap();

        let step = tutorial.steps.iter().find(|s| s.id == uuid);
        let step = match step {
            Some(s) => s,
            None => return Ok(CommandResult::err("Step not found")),
        };

        let prev = tutorial
            .steps
            .iter()
            .filter(|s| s.order < step.order)
            .last()
            .map(|s| s.description.clone());

        let image = step.screenshot_base64.clone().unwrap_or_default();
        (image, prev, settings.ai_config.clone())
    };

    if image_base64.is_empty() {
        return Ok(CommandResult::err("No screenshot data available"));
    }

    let provider = create_provider(&ai_config);
    let request = DescriptionRequest {
        image_base64,
        previous_description: prev_desc,
        action_hint: None,
        language: "zh".to_string(),
    };

    match provider.generate_description(request).await {
        Ok(response) => {
            // Update the step with the generated description
            let mut tutorial = state.tutorial.lock().unwrap();
            if let Some(step) = tutorial.steps.iter_mut().find(|s| s.id == uuid) {
                step.description = response.description.clone();
            }
            info!("AI generated description for step {}", step_id);
            Ok(CommandResult::ok(response.description))
        }
        Err(e) => {
            error!("AI generation failed: {}", e);
            Ok(CommandResult::err(format!("AI error: {}", e)))
        }
    }
}

#[derive(Deserialize)]
pub struct ExportOptions {
    format: String,
    path: String,
}

/// Export tutorial to file
#[tauri::command]
pub async fn export_tutorial(
    state: State<'_, Arc<AppState>>,
    options: ExportOptions,
) -> Result<CommandResult<String>, ()> {
    let tutorial = state.tutorial.lock().unwrap();

    let format = match options.format.as_str() {
        "markdown" | "md" => ExportFormat::Markdown,
        "html" => ExportFormat::Html,
        "html-self" => ExportFormat::HtmlSelfContained,
        _ => return Ok(CommandResult::err("Unknown format")),
    };

    match export_tutorial_to_string(&tutorial, format) {
        Ok(content) => match std::fs::write(&options.path, &content) {
            Ok(_) => {
                info!("Tutorial exported to {}", options.path);
                Ok(CommandResult::ok(options.path))
            }
            Err(e) => Ok(CommandResult::err(format!("Write error: {}", e))),
        },
        Err(e) => Ok(CommandResult::err(format!("Export error: {}", e))),
    }
}

/// Get application settings
#[tauri::command]
pub async fn get_settings(
    state: State<'_, Arc<AppState>>,
) -> Result<CommandResult<AppSettings>, ()> {
    let settings = state.settings.lock().unwrap();
    Ok(CommandResult::ok(settings.clone()))
}

/// Save application settings
#[tauri::command]
pub async fn save_settings(
    state: State<'_, Arc<AppState>>,
    new_settings: AppSettings,
) -> Result<CommandResult<bool>, ()> {
    let mut settings = state.settings.lock().unwrap();
    *settings = new_settings;
    info!("Settings updated");
    Ok(CommandResult::ok(true))
}

/// List available screens
#[tauri::command]
pub async fn list_screens() -> Result<CommandResult<Vec<ScreenInfo>>, ()> {
    match ScreenCapturer::list_screens() {
        Ok(screens) => Ok(CommandResult::ok(screens)),
        Err(e) => Ok(CommandResult::err(format!("Error listing screens: {}", e))),
    }
}
