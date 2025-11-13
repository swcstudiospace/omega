// SPDX-License-Identifier: AGPL-3.0-or-later
use std::str::FromStr;
use serde::{Deserialize, Serialize};

use crate::domain::FinishReason;
use crate::domain::Usage;
use crate::dto::openai::response::{Choice, Response as OpenaiResponse};

// OpenRouter extensions for response: aggregated metrics, provider info, errors
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AggregatedUsage {
    pub total_prompt_tokens: Option<u64>,
    pub total_completion_tokens: Option<u64>,
    pub total_cost_usd: Option<f64>, // Aggregated across providers
    pub providers_used: Vec<ProviderUsage>, // Breakdown by provider
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderUsage {
    pub provider: String, // e.g., "xai", "openai"
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cost_usd: f64,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderError {
    pub message: String,
    pub code: String,
    pub provider: String,
    pub fallback_used: bool, // Whether routed to alternative
    pub retry_after: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenRouterChoice {
    pub index: u32,
    pub message: super::super::openai::response::ResponseMessage, // Reuse OpenAI message
    pub finish_reason: Option<FinishReason>,
    pub logprobs: Option<serde_json::Value>,
    pub provider: Option<String>, // Which provider served this choice
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenRouterResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<OpenRouterChoice>,
    pub usage: Option<AggregatedUsage>,
    pub system_fingerprint: Option<String>,
    
    // OpenRouter specifics
    pub provider_used: Option<String>,
    pub fallback_used: Option<bool>,
    pub credits_remaining: Option<u64>,
    pub error: Option<ProviderError>,
}

impl OpenRouterResponse {
    /// Aggregates usage from multiple providers if fallback occurred
    pub fn aggregate_usage(&mut self, additional: Option<Usage>) {
        if let Some(agg) = &mut self.usage {
            if let Some(add) = additional {
                // Extract token counts from TokenCount enum
                let add_prompt = match add.prompt_tokens {
                    omega_domain::TokenCount::Actual(n) | omega_domain::TokenCount::Approx(n) => n as u64,
                };
                let add_completion = match add.completion_tokens {
                    omega_domain::TokenCount::Actual(n) | omega_domain::TokenCount::Approx(n) => n as u64,
                };
                
                agg.total_prompt_tokens = Some(agg.total_prompt_tokens.unwrap_or(0) + add_prompt);
                agg.total_completion_tokens = Some(agg.total_completion_tokens.unwrap_or(0) + add_completion);
                // Cost calculation would require pricing data
            }
        }
    }

    /// Checks if fallback was used and logs provider error
    pub fn handle_provider_error(&mut self, err: ProviderError) {
        self.error = Some(err);
        if self.fallback_used.unwrap_or(false) {
            // Log or adjust usage
        }
    }
}

impl From<OpenaiResponse> for OpenRouterResponse {
    fn from(oai_resp: OpenaiResponse) -> Self {
        match oai_resp {
            OpenaiResponse::Success {
                id,
                provider,
                model,
                choices,
                created,
                object,
                system_fingerprint,
                usage,
            } => {
                Self {
                    id: id.clone(),
                    object: object.clone(),
                    created,
                    model: model.clone(),
                    choices: choices.into_iter().filter_map(|c| match c {
                        Choice::NonStreaming { index, message, finish_reason, logprobs, .. } => Some(OpenRouterChoice {
                            index,
                            message,
                            finish_reason: finish_reason.and_then(|fr| FinishReason::from_str(&fr).ok()),
                            logprobs,
                            provider: provider.clone(), // Use the provider from the original response
                        }),
                        _ => None, // Skip other variants for now
                    }).collect(),
                    usage: usage.map(|u| AggregatedUsage {
                        total_prompt_tokens: Some(u.prompt_tokens as u64),
                        total_completion_tokens: Some(u.completion_tokens as u64),
                        total_cost_usd: u.cost,
                        providers_used: vec![ProviderUsage {
                            provider: provider.clone().unwrap_or_else(|| "openrouter".to_string()),
                            prompt_tokens: u.prompt_tokens as u64,
                            completion_tokens: u.completion_tokens as u64,
                            cost_usd: u.cost.unwrap_or(0.0),
                            model: model.clone(),
                        }],
                    }),
                    system_fingerprint: system_fingerprint.clone(),
                    provider_used: provider.or_else(|| Some("openrouter".to_string())),
                    fallback_used: None,
                    credits_remaining: None,
                    error: None,
                }
            }
            OpenaiResponse::Failure { error } => {
                Self {
                    id: String::new(),
                    object: String::new(),
                    created: 0,
                    model: String::new(),
                    choices: vec![],
                    usage: None,
                    system_fingerprint: None,
                    provider_used: Some("openrouter".to_string()),
                    fallback_used: None,
                    credits_remaining: None,
                    error: error.message.map(|msg| ProviderError { 
                        message: msg, 
                        code: String::new(), 
                        provider: String::new(), 
                        fallback_used: false, 
                        retry_after: None 
                    }),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::openai::response::ResponseMessage;
use crate::dto::openai::request::Role;

    #[test]
    fn test_from_openai() {
        let oai_resp = OpenaiResponse {
            id: "resp-123".to_string(),
            object: "chat.completion".to_string(),
            created: 1234567890,
            model: "gpt-4".to_string(),
            choices: vec![OpenaiChoice {
                index: 0,
                message: ResponseMessage {
                    role: Some(Role::Assistant),
                    content: Some("Hello".to_string()),
                    ..Default::default()
                },
                finish_reason: Some(FinishReason::Stop),
                logprobs: None,
            }],
            usage: Some(Usage {
                prompt_tokens: Some(10),
                completion_tokens: Some(5),
                ..Default::default()
            }),
            ..Default::default()
        };

        let or_resp: OpenRouterResponse = oai_resp.into();
        assert_eq!(or_resp.model, "gpt-4".to_string());
        assert_eq!(or_resp.choices.len(), 1);
        if let Some(agg) = &or_resp.usage {
            assert_eq!(agg.total_prompt_tokens, Some(10));
            assert_eq!(agg.providers_used.len(), 1);
        }
    }

    #[test]
    fn test_aggregate_usage() {
        let mut resp = OpenRouterResponse::default();
        resp.usage = Some(AggregatedUsage::default());
        let add_usage = Usage {
            prompt_tokens: Some(20),
            completion_tokens: Some(10),
            ..Default::default()
        };
        resp.aggregate_usage(Some(add_usage));
        assert_eq!(resp.usage.as_ref().unwrap().total_prompt_tokens, Some(20));
    }

    #[test]
    fn test_handle_error() {
        let mut resp = OpenRouterResponse::default();
        let err = ProviderError {
            message: "Provider down".to_string(),
            code: "down".to_string(),
            provider: "xai".to_string(),
            fallback_used: true,
            retry_after: Some(30),
        };
        resp.handle_provider_error(err);
        assert!(resp.error.is_some());
        assert_eq!(resp.error.as_ref().unwrap().fallback_used, true);
    }
}