// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::domain::Model as DomainModel;
use crate::dto::openai::model::Pricing;

// OpenRouter model from /v1/models endpoint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenRouterModel {
    pub id: String, // e.g., "openai/gpt-4", "xai/grok-beta"
    pub name: String,
    pub description: Option<String>,
    pub context_length: u32,
    pub max_completion_tokens: Option<u32>,
    pub pricing: Pricing, // Reuse OpenAI pricing struct
    pub supported_parameters: Option<Vec<String>>, // e.g., ["temperature", "tools"]
    pub provider: Option<String>, // Underlying provider
    pub availability: Availability,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Availability {
    pub status: Status,
    pub queued: Option<u32>,
    pub running: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Available,
    Limited,
    Unavailable,
}

impl OpenRouterModel {
    /// Checks if model supports tools (e.g., function calling)
    pub fn supports_tools(&self) -> bool {
        self.supported_parameters.as_ref().map_or(false, |params| 
            params.iter().any(|p| p == "tools" || p == "tool_calls")
        )
    }
}

impl From<OpenRouterModel> for DomainModel {
    fn from(orm: OpenRouterModel) -> Self {
        DomainModel {
            id: orm.id.clone().into(),
            name: Some(orm.name.clone()),
            description: orm.description.clone(),
            context_length: Some(orm.context_length as u64),
            tools_supported: Some(orm.supports_tools()),
            supports_parallel_tool_calls: Some(true), // Assume for most
            supports_reasoning: None, // Infer from provider/model
        }
    }
}

/// Simple in-memory cache for models with TTL (e.g., 1 hour)
#[derive(Debug, Default)]
pub struct ModelCache {
    cache: HashMap<String, (Vec<OpenRouterModel>, Instant)>,
    ttl: Duration,
}

impl ModelCache {
    pub fn new(ttl_minutes: u64) -> Self {
        Self {
            cache: HashMap::new(),
            ttl: Duration::from_secs(60 * ttl_minutes),
        }
    }

    pub fn get(&self, key: &str) -> Option<&Vec<OpenRouterModel>> {
        if let Some((models, timestamp)) = self.cache.get(key) {
            if Instant::now().duration_since(*timestamp) < self.ttl {
                return Some(models);
            }
        }
        None
    }

    pub fn insert(&mut self, key: String, models: Vec<OpenRouterModel>) {
        self.cache.insert(key, (models, Instant::now()));
    }
}

/// Fetches models from OpenRouter API
pub async fn fetch_models(
    client: &reqwest::Client,
    api_key: &str,
) -> Result<Vec<OpenRouterModel>, reqwest::Error> {
    let url = "https://openrouter.ai/api/v1/models";
    let resp = client
        .get(url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("HTTP-Referer", "https://yourapp.com")
        .header("X-Title", "Your App")
        .send()
        .await?;

    if resp.status().is_success() {
        let models: Vec<OpenRouterModel> = resp.json().await?;
        Ok(models)
    } else {
        Err(resp.error_for_status().unwrap_err())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_supports_tools() {
        let model = OpenRouterModel {
            id: "test".to_string(),
            name: "Test Model".to_string(),
            context_length: 4096,
            pricing: Pricing::default(),
            supported_parameters: Some(vec!["tools".to_string()]),
            ..Default::default()
        };
        assert!(model.supports_tools());

        let no_tools = OpenRouterModel {
            supported_parameters: Some(vec!["temperature".to_string()]),
            ..model.clone()
        };
        assert!(!no_tools.supports_tools());
    }

    #[test]
    fn test_from_domain() {
        let orm = OpenRouterModel {
            id: "xai/grok".to_string(),
            name: "Grok".to_string(),
            context_length: 131072,
            supported_parameters: Some(vec!["tools".to_string(), "vision".to_string()]),
            ..Default::default()
        };
        let domain: DomainModel = orm.into();
        assert_eq!(domain.id.as_str(), "xai/grok");
        assert!(domain.tools_supported.unwrap());
        assert!(domain.supports_vision.unwrap());
    }

    #[test]
    fn test_cache() {
        let mut cache = ModelCache::new(60);
        let models = vec![OpenRouterModel::default()];
        cache.insert("test".to_string(), models.clone());
        assert_eq!(cache.get("test").unwrap(), &models);
    }
}
