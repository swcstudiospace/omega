// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::{Deserialize, Serialize};
use reqwest::Client;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenRouterConfig {
    pub api_key: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
    #[serde(default = "default_credits_url")]
    pub credits_url: String,
    #[serde(default)]
    pub default_sort: Option<String>, // e.g., "auto"
    #[serde(default)]
    pub max_retries: Option<u32>,
}

fn default_base_url() -> String {
    "https://openrouter.ai/api/v1".to_string()
}

fn default_credits_url() -> String {
    "https://openrouter.ai/api/v1/auth/key".to_string()
}

impl OpenRouterConfig {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            ..Default::default()
        }
    }

    /// Fetches current credits/balance from OpenRouter
    pub async fn get_credits(&self, client: &Client) -> Result<u64, reqwest::Error> {
        let url = &self.credits_url;
        let resp = client
            .get(url)
            .header("Authorization", format!("Bearer {}", &self.api_key))
            .send()
            .await?;

        if resp.status().is_success() {
            let data: serde_json::Value = resp.json().await?;
            let credits = data["credits_remaining"].as_u64().unwrap_or(0);
            Ok(credits)
        } else {
            Err(resp.error_for_status().unwrap_err())
        }
    }

    /// Validates config by pinging /models (lightweight)
    pub async fn validate(&self, client: &Client) -> Result<bool, reqwest::Error> {
        let url = format!("{}/models", self.base_url);
        let resp = client
            .get(&url)
            .header("Authorization", format!("Bearer {}", &self.api_key))
            .send()
            .await?;

        Ok(resp.status().is_success())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_config() {
        let config = OpenRouterConfig::new("sk-or-v1-...");
        assert_eq!(config.api_key, "sk-or-v1-...");
        assert_eq!(config.base_url, "https://openrouter.ai/api/v1");
    }

    #[test]
    fn test_default_urls() {
        let config = OpenRouterConfig::default();
        assert_eq!(config.credits_url, "https://openrouter.ai/api/v1/auth/key");
    }
}