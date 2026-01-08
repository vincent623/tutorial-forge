//! AI Provider trait definition

use anyhow::Result;
use async_trait::async_trait;

/// Request for generating a step description
#[derive(Debug, Clone)]
pub struct DescriptionRequest {
    /// Base64 encoded screenshot image
    pub image_base64: String,
    /// Previous step description for context
    pub previous_description: Option<String>,
    /// User-provided hint about what action was performed
    pub action_hint: Option<String>,
    /// Language for the output (e.g., "en", "zh")
    pub language: String,
}

/// Response from AI provider
#[derive(Debug, Clone)]
pub struct DescriptionResponse {
    pub description: String,
    pub confidence: f32,
}

/// Trait for AI providers
#[async_trait]
pub trait AiProviderTrait {
    /// Generate a description for a tutorial step based on screenshot
    async fn generate_description(&self, request: DescriptionRequest) -> Result<DescriptionResponse>;

    /// Check if the provider is available/configured correctly
    async fn health_check(&self) -> Result<bool>;

    /// Get the provider name
    fn name(&self) -> &str;
}
