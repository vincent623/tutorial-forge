//! Core types and data structures for TutorialForge

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A single step in a tutorial
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TutorialStep {
    pub id: Uuid,
    pub order: usize,
    pub screenshot_path: String,
    pub screenshot_base64: Option<String>,
    pub description: String,
    pub action_type: ActionType,
    pub click_position: Option<(i32, i32)>,
    pub annotations: Vec<Annotation>,
    pub timestamp: DateTime<Utc>,
}

impl TutorialStep {
    pub fn new(screenshot_path: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            order: 0,
            screenshot_path,
            screenshot_base64: None,
            description: String::new(),
            action_type: ActionType::Unknown,
            click_position: None,
            annotations: Vec::new(),
            timestamp: Utc::now(),
        }
    }
}

/// Type of user action that triggered the capture
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ActionType {
    Click,
    DoubleClick,
    RightClick,
    KeyPress(String),
    Scroll,
    Manual,
    Unknown,
}

/// Annotation overlay on a screenshot
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Annotation {
    pub id: Uuid,
    pub annotation_type: AnnotationType,
    pub position: (i32, i32),
    pub size: Option<(u32, u32)>,
    pub color: String,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnnotationType {
    Arrow,
    Circle,
    Rectangle,
    Text,
    Highlight,
    StepNumber(usize),
}

/// A complete tutorial project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tutorial {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub steps: Vec<TutorialStep>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Tutorial {
    pub fn new(title: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title,
            description: String::new(),
            steps: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn add_step(&mut self, mut step: TutorialStep) {
        step.order = self.steps.len();
        self.steps.push(step);
        self.updated_at = Utc::now();
    }

    pub fn remove_step(&mut self, id: Uuid) {
        self.steps.retain(|s| s.id != id);
        // Reorder remaining steps
        for (i, step) in self.steps.iter_mut().enumerate() {
            step.order = i;
        }
        self.updated_at = Utc::now();
    }

    pub fn reorder_step(&mut self, id: Uuid, new_order: usize) {
        if let Some(pos) = self.steps.iter().position(|s| s.id == id) {
            let step = self.steps.remove(pos);
            let insert_pos = new_order.min(self.steps.len());
            self.steps.insert(insert_pos, step);
            // Update all orders
            for (i, step) in self.steps.iter_mut().enumerate() {
                step.order = i;
            }
            self.updated_at = Utc::now();
        }
    }
}

/// AI service configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: AiProvider,
    pub api_key: Option<String>,
    pub endpoint: String,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AiProvider {
    Ollama,
    SiliconFlow,
    OpenAI,
    Custom,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: AiProvider::Ollama,
            api_key: None,
            endpoint: "http://localhost:11434".to_string(),
            model: "llava".to_string(),
        }
    }
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub capture_hotkey: String,
    pub auto_capture_enabled: bool,
    pub auto_capture_on_click: bool,
    pub auto_capture_on_key: bool,
    pub ai_config: AiConfig,
    pub output_directory: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            capture_hotkey: "CommandOrControl+Shift+S".to_string(),
            auto_capture_enabled: true,
            auto_capture_on_click: true,
            auto_capture_on_key: false,
            ai_config: AiConfig::default(),
            output_directory: "~/Documents/TutorialForge".to_string(),
        }
    }
}
