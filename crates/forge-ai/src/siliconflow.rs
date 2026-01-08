//! SiliconFlow (硅基流动) AI provider - OpenAI compatible API

use crate::{AiProviderTrait, DescriptionRequest, DescriptionResponse};
use anyhow::{Context, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::debug;

pub struct SiliconFlowProvider {
    client: Client,
    api_key: String,
    model: String,
    endpoint: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    max_tokens: u32,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: Vec<Content>,
}

#[derive(Serialize)]
#[serde(tag = "type")]
enum Content {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image_url")]
    ImageUrl { image_url: ImageUrl },
}

#[derive(Serialize)]
struct ImageUrl {
    url: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

impl SiliconFlowProvider {
    /// Create provider with SiliconFlow default endpoint
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model,
            endpoint: "https://api.siliconflow.cn/v1".to_string(),
        }
    }

    /// Create provider with custom endpoint (OpenAI compatible)
    pub fn with_endpoint(api_key: String, model: String, endpoint: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
            model,
            endpoint,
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
            .map(|d| format!("上一步: {}\n", d))
            .unwrap_or_default();

        let action = request
            .action_hint
            .as_ref()
            .map(|a| format!("用户操作: {}\n", a))
            .unwrap_or_default();

        format!(
            r#"你是一个技术文档撰写专家，正在创建操作教程。
{}{}
分析这张截图，为这个教程步骤撰写清晰、简洁的操作说明。
重点描述：用户应该做什么操作，以及屏幕上显示了什么内容。
说明控制在100字以内。
{}"#,
            context, action, language_instruction
        )
    }
}

#[async_trait]
impl AiProviderTrait for SiliconFlowProvider {
    async fn generate_description(&self, request: DescriptionRequest) -> Result<DescriptionResponse> {
        let prompt = self.build_prompt(&request);
        debug!("Sending request to SiliconFlow with model: {}", self.model);

        let image_url = format!("data:image/png;base64,{}", request.image_base64);

        let chat_request = ChatRequest {
            model: self.model.clone(),
            messages: vec![Message {
                role: "user".to_string(),
                content: vec![
                    Content::Text { text: prompt },
                    Content::ImageUrl {
                        image_url: ImageUrl { url: image_url },
                    },
                ],
            }],
            max_tokens: 500,
        };

        let response = self
            .client
            .post(format!("{}/chat/completions", self.endpoint))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .header("Content-Type", "application/json")
            .json(&chat_request)
            .send()
            .await
            .context("Failed to send request to SiliconFlow")?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("API request failed with status {}: {}", status, text);
        }

        let chat_response: ChatResponse = response
            .json()
            .await
            .context("Failed to parse SiliconFlow response")?;

        let description = chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        Ok(DescriptionResponse {
            description: description.trim().to_string(),
            confidence: 0.9,
        })
    }

    async fn health_check(&self) -> Result<bool> {
        let response = self
            .client
            .get(format!("{}/models", self.endpoint))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .send()
            .await;

        match response {
            Ok(r) => Ok(r.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    fn name(&self) -> &str {
        "SiliconFlow"
    }
}
