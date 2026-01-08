//! Ollama local AI provider

use crate::{AiProviderTrait, DescriptionRequest, DescriptionResponse};
use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::{debug, info};

pub struct OllamaProvider {
    client: Client,
    endpoint: String,
    model: String,
}

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    images: Vec<String>,
    stream: bool,
}

#[derive(Deserialize)]
struct OllamaResponse {
    response: String,
}

impl OllamaProvider {
    pub fn new(endpoint: String, model: String) -> Self {
        Self {
            client: Client::new(),
            endpoint,
            model,
        }
    }

    fn build_prompt(&self, request: &DescriptionRequest) -> String {
        let language_instruction = match request.language.as_str() {
            "zh" => "请用中文回答。",
            "en" => "Please respond in English.",
            _ => "",
        };

        let context = request
            .previous_description
            .as_ref()
            .map(|d| format!("Previous step: {}\n", d))
            .unwrap_or_default();

        let action = request
            .action_hint
            .as_ref()
            .map(|a| format!("Action performed: {}\n", a))
            .unwrap_or_default();

        format!(
            r#"You are a technical writer creating step-by-step tutorials.
{}
{}{}
Analyze this screenshot and write a clear, concise instruction for this tutorial step.
Focus on what the user should do and what they should see on screen.
Keep the description under 100 words.
{}"#,
            language_instruction, context, action, language_instruction
        )
    }
}

#[async_trait]
impl AiProviderTrait for OllamaProvider {
    async fn generate_description(&self, request: DescriptionRequest) -> Result<DescriptionResponse> {
        let prompt = self.build_prompt(&request);
        debug!("Sending request to Ollama with model: {}", self.model);

        let ollama_request = OllamaRequest {
            model: self.model.clone(),
            prompt,
            images: vec![request.image_base64],
            stream: false,
        };

        let response = self
            .client
            .post(format!("{}/api/generate", self.endpoint))
            .json(&ollama_request)
            .send()
            .await
            .context("Failed to send request to Ollama")?;

        let ollama_response: OllamaResponse = response
            .json()
            .await
            .context("Failed to parse Ollama response")?;

        Ok(DescriptionResponse {
            description: ollama_response.response.trim().to_string(),
            confidence: 0.8, // Ollama doesn't provide confidence scores
        })
    }

    async fn health_check(&self) -> Result<bool> {
        let response = self
            .client
            .get(format!("{}/api/tags", self.endpoint))
            .send()
            .await;

        match response {
            Ok(r) => Ok(r.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    fn name(&self) -> &str {
        "Ollama"
    }
}
