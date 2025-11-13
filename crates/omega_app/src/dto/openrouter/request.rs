// SPDX-License-Identifier: AGPL-3.0-or-later
use derive_setters::Setters;
use serde::{Deserialize, Serialize};

use crate::dto::openai::request::{Message as OpenaiMessage, Request as OpenaiRequest, Tool as OpenaiTool};
use crate::dto::openai::tool_choice::ToolChoice;

// OpenRouter extensions: routing, fallbacks, custom headers
#[derive(Debug, Clone, Serialize, Deserialize, Setters, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenRouterRequest {
    // Core OpenAI fields
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<OpenaiMessage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<OpenaiTool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presence_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency_penalty: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logit_bias: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,

    // OpenRouter-specific routing params (passed via headers or query in API)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<SortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_preference: Option<String>, // e.g., "xai", "anthropic"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_models: Option<Vec<String>>, // List of fallback model ids
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routing_strategy: Option<RoutingStrategy>,

    // Custom headers for OpenRouter (e.g., for credits, referer)
    #[serde(skip_serializing)]
    pub extra_headers: std::collections::HashMap<String, String>, // Not serialized, for client use
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "price")]
    Price,
    #[serde(rename = "speed")]
    Speed,
    #[serde(rename = "quality")]
    Quality,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RoutingStrategy {
    Fallback,
    LoadBalance,
    LowestLatency,
}

impl OpenRouterRequest {
    /// Sets OpenRouter-specific headers (e.g., HTTP-Referer for attribution)
    pub fn with_headers(mut self, referer: impl Into<String>, title: impl Into<String>) -> Self {
        self.extra_headers.insert("HTTP-Referer".to_string(), referer.into());
        self.extra_headers.insert("HTTP-Title".to_string(), title.into());
        self
    }

    /// Adds fallback models for routing resilience
    pub fn with_fallbacks(mut self, models: Vec<String>) -> Self {
        self.fallback_models = Some(models);
        self
    }
}

impl From<OpenaiRequest> for OpenRouterRequest {
    fn from(oai_req: OpenaiRequest) -> Self {
        Self {
            messages: oai_req.messages,
            model: oai_req.model.map(|m| m.to_string()),
            tools: oai_req.tools,
            tool_choice: oai_req.tool_choice,
            max_tokens: oai_req.max_tokens,
            temperature: oai_req.temperature,
            top_p: oai_req.top_p,
            stream: oai_req.stream,
            n: None,
            presence_penalty: oai_req.presence_penalty,
            frequency_penalty: oai_req.frequency_penalty,
            logit_bias: None,
            user: None,
            sort: None,
            provider_preference: None,
            fallback_models: None,
            routing_strategy: None,
            extra_headers: std::collections::HashMap::new(),
        }
    }
}

impl From<OpenRouterRequest> for OpenaiRequest {
    fn from(or_req: OpenRouterRequest) -> Self {
        Self {
            messages: or_req.messages,
            model: or_req.model.map(|s| crate::domain::ModelId::new(s)),
            tools: or_req.tools,
            tool_choice: or_req.tool_choice,
            max_tokens: or_req.max_tokens,
            temperature: or_req.temperature,
            top_p: or_req.top_p,
            stream: or_req.stream,
            presence_penalty: or_req.presence_penalty,
            frequency_penalty: or_req.frequency_penalty,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::openai::request::{Message, Role};

    #[test]
    fn test_from_openai() {
        let oai_req = OpenaiRequest {
            messages: Some(vec![Message {
                role: Role::User,
                content: None,
                ..Default::default()
            }]),
            model: Some("gpt-4".to_string()),
            ..Default::default()
        };

        let or_req: OpenRouterRequest = oai_req.into();
        assert_eq!(or_req.model, Some("gpt-4".to_string()));
        assert!(or_req.extra_headers.is_empty());
    }

    #[test]
    fn test_with_headers() {
        let req = OpenRouterRequest::default().with_headers("https://example.com", "Test Page");
        assert_eq!(req.extra_headers.get("HTTP-Referer").unwrap(), "https://example.com");
    }

    #[test]
    fn test_fallbacks() {
        let req = OpenRouterRequest::default().with_fallbacks(vec!["model1".to_string(), "model2".to_string()]);
        assert_eq!(req.fallback_models.as_ref().unwrap().len(), 2);
    }
}