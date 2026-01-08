//! AI service integration for generating tutorial descriptions

mod provider;
mod ollama;
mod siliconflow;

pub use provider::*;
pub use ollama::OllamaProvider;
pub use siliconflow::SiliconFlowProvider;

use anyhow::Result;
use forge_core::{AiConfig, AiProvider};

/// Create an AI provider based on configuration
pub fn create_provider(config: &AiConfig) -> Box<dyn AiProviderTrait + Send + Sync> {
    match config.provider {
        AiProvider::Ollama => Box::new(OllamaProvider::new(
            config.endpoint.clone(),
            config.model.clone(),
        )),
        AiProvider::SiliconFlow => Box::new(SiliconFlowProvider::new(
            config.api_key.clone().unwrap_or_default(),
            config.model.clone(),
        )),
        AiProvider::OpenAI => Box::new(SiliconFlowProvider::with_endpoint(
            config.api_key.clone().unwrap_or_default(),
            config.model.clone(),
            "https://api.openai.com/v1".to_string(),
        )),
        AiProvider::Custom => Box::new(SiliconFlowProvider::with_endpoint(
            config.api_key.clone().unwrap_or_default(),
            config.model.clone(),
            config.endpoint.clone(),
        )),
    }
}
