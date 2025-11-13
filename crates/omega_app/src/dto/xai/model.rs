// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::{Deserialize, Serialize};

use super::XaiModelId;
use crate::domain::Model as DomainModel;
use crate::dto::openai::model::Pricing;



// Capabilities as bitflags or vec for XAI features
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
#[serde(untagged)]
pub enum Capabilities {
    #[default]
    None,
    List(Vec<String>), // e.g., ["reasoning", "code_gen", "vision", "search", "citations"]
}

#[derive(Debug, Default, Deserialize, Serialize, Clone, PartialEq)]
pub enum XaiProvider {
    #[default]
    Pure,
    ViaOpenRouter,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct XaiModel {
    pub id: XaiModelId,
    pub name: Option<String>,
    pub context_length: Option<u64>, // e.g., 131072 for grok-beta, est. 1048576 for grok-4
    pub capabilities: Capabilities,
    pub pricing: Option<Pricing>, // Reuse openai pricing
    pub max_completion_tokens: Option<u64>,
    pub is_moderated: bool,
    pub supported_tools: Option<Vec<String>>, // e.g., ["x_search", "web_search"]
    #[serde(default)]
    pub provider: XaiProvider,
}

impl XaiModel {
    pub fn new(id: XaiModelId, provider: XaiProvider) -> Self {
        let mut base = match id.as_str() {
            crate::dto::xai::request::GROK4_FAST_REASONING => Self {
                id: id.clone(),
                name: Some("Grok-4 Fast Reasoning".to_string()),
                context_length: Some(1048576), // Est. large context for reasoning
                capabilities: Capabilities::List(vec![
                    "reasoning".to_string(),
                    "search".to_string(),
                    "citations".to_string(),
                ]),
                pricing: Some(Pricing {
                    prompt: Some(0.015),     // Est. $15/1M input
                    completion: Some(0.075), // Est. $75/1M output
                    ..Default::default()
                }),
                max_completion_tokens: Some(4096),
                is_moderated: true,
                supported_tools: Some(vec!["x_search".to_string(), "web_search".to_string()]),
                provider: provider.clone(),
            },
            crate::dto::xai::request::GROK_CODE_FAST_1 => Self {
                id: id.clone(),
                name: Some("Grok Code Fast 1".to_string()),
                context_length: Some(131072),
                capabilities: Capabilities::List(vec![
                    "code_gen".to_string(),
                    "reasoning".to_string(),
                    "tools".to_string(),
                ]),
                pricing: Some(Pricing {
                    prompt: Some(0.01),
                    completion: Some(0.03),
                    ..Default::default()
                }),
                max_completion_tokens: Some(8192),
                is_moderated: true,
                supported_tools: Some(vec![
                    "code_interpreter".to_string(),
                    "web_search".to_string(),
                ]),
                provider: provider.clone(),
            },
            _ => Self {
                id: id.clone(),
                name: Some(id.clone()),
                context_length: None,
                capabilities: Capabilities::None,
                pricing: None,
                max_completion_tokens: None,
                is_moderated: false,
                supported_tools: None,
                provider: provider.clone(),
            },
        };

        // Dynamic pricing adjustment based on provider
        if let Some(mut pricing) = base.pricing {
            match provider {
                XaiProvider::Pure => {}, // Base
                XaiProvider::ViaOpenRouter => {
                    // Est. 10% markup for routing
                    if let Some(p) = pricing.prompt.as_mut() {
                        *p *= 1.1;
                    }
                    if let Some(c) = pricing.completion.as_mut() {
                        *c *= 1.1;
                    }
                },
            }
            base.pricing = Some(pricing);
        }

        base
    }

    pub async fn fetch_pricing(&self, client: &reqwest::Client, api_key: &str) -> Result<Option<Pricing>, reqwest::Error> {
        // Mock fetch from /models or pricing endpoint (expand with real API call)
        let url = "https://api.x.ai/v1/models".to_string(); // Or dedicated pricing API
        let resp = client.get(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .send().await?;
        if resp.status().is_success() {
            let _data: serde_json::Value = resp.json().await?;
            // Parse pricing from data (placeholder)
            Ok(Some(Pricing {
                prompt: Some(0.015),
                completion: Some(0.075),
                ..Default::default()
            }))
        } else {
            Ok(None)
        }
    }
}

impl From<XaiModel> for DomainModel {
    fn from(xmodel: XaiModel) -> Self {
        let tools_supported = if let Capabilities::List(ref caps) = xmodel.capabilities {
            caps.iter().any(|c| c == "tools" || c == "search")
        } else {
            false
        };
        let supports_reasoning = if let Capabilities::List(ref caps) = xmodel.capabilities {
            caps.iter().any(|c| c == "reasoning")
        } else {
            false
        };
        let supports_vision = if let Capabilities::List(ref caps) = xmodel.capabilities {
            caps.iter().any(|c| c == "vision")
        } else {
            false
        };

        DomainModel {
            id: xmodel.id.into(),
            name: xmodel.name,
            description: None, // Add if needed
            context_length: xmodel.context_length,
            tools_supported: Some(tools_supported),
            supports_parallel_tool_calls: Some(true), // Assume for xAI
            supports_reasoning: Some(supports_reasoning),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_json_snapshot;

    #[test]
    fn test_xai_model_creation() {
        let model = XaiModel::new("grok-4-fast-reasoning".to_string(), XaiProvider::Pure);
        let json = serde_json::to_value(&model).unwrap();
        assert_json_snapshot!(json);

        let domain: DomainModel = model.into();
        assert_eq!(domain.id.as_str(), "grok-4-fast-reasoning");
        assert!(domain.supports_reasoning.unwrap());
    }

    #[test]
    fn test_provider_pricing_adjustment() {
        let model_pure = XaiModel::new("grok-4-fast-reasoning".to_string(), XaiProvider::Pure);
        let model_router = XaiModel::new("grok-4-fast-reasoning".to_string(), XaiProvider::ViaOpenRouter);

        assert_eq!(model_pure.pricing.as_ref().unwrap().prompt, Some(0.015));
        assert!((model_router.pricing.as_ref().unwrap().prompt.unwrap() - 0.0165).abs() < 0.001); // 1.1 * 0.015 ≈ 0.0165
    }

    #[test]
    fn test_capabilities_list() {
        if let Capabilities::List(caps) =
            Capabilities::List(vec!["search".to_string(), "citations".to_string()])
        {
            assert!(caps.contains(&"search".to_string()));
        }
    }

    #[test]
    fn test_custom_model() {
        let model = XaiModel::new("custom-grok".to_string(), XaiProvider::Pure);
        assert_eq!(model.id, "custom-grok".to_string());
        assert!(model.capabilities == Capabilities::None);
    }
}
