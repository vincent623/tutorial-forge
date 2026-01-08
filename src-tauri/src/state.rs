//! Application state management

use anyhow::Result;
use forge_capture::{InputMonitor, ScreenCapturer};
use forge_core::{AppSettings, Tutorial};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct AppState {
    pub tutorial: Mutex<Tutorial>,
    pub settings: Mutex<AppSettings>,
    pub capturer: Mutex<ScreenCapturer>,
    pub is_monitoring: Mutex<bool>,
    pub input_monitor: Mutex<InputMonitor>,
}

impl AppState {
    pub fn new() -> Result<Self> {
        let settings = AppSettings::default();
        let output_dir = Self::get_output_dir(&settings.output_directory)?;

        Ok(Self {
            tutorial: Mutex::new(Tutorial::new("New Tutorial".to_string())),
            settings: Mutex::new(settings),
            capturer: Mutex::new(ScreenCapturer::new(output_dir)?),
            is_monitoring: Mutex::new(false),
            input_monitor: Mutex::new(InputMonitor::new()),
        })
    }

    fn get_output_dir(path: &str) -> Result<PathBuf> {
        let expanded = if path.starts_with("~/") {
            let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
            home.join(&path[2..])
        } else {
            PathBuf::from(path)
        };
        std::fs::create_dir_all(&expanded)?;
        Ok(expanded)
    }
}
