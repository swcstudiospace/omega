// SPDX-License-Identifier: AGPL-3.0-or-later
use derive_setters::Setters;
use serde::{Deserialize, Serialize};

use super::XaiEffort as Effort;
use super::XaiModelId;
use crate::domain::{Context, ContextMessage, ModelId, ToolDefinition};
use crate::dto::openai::request::{Message as OpenaiMessage, Request as OpenaiRequest, Tool as OpenaiTool};
use crate::dto::openai::tool_choice::ToolChoice;
use crate::dto::openai::tool_choice::FunctionType;

// XAI-specific message extension for search queries
#[derive(Debug, Deserialize, Serialize, Clone, Setters, Default)]
#[serde(rename_all = "camelCase")]
pub struct XaiMessage {
    pub role: Role,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_query: Option<String>, // For pre-tool X/Twitter or web search intents
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<super::response::XaiToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_details: Option<Vec<super::response::ReasoningDetail>>,
}

impl From<OpenaiMessage> for XaiMessage {
    fn from(msg: OpenaiMessage) -> Self {
        Self {
            role: msg.role.into(),
            content: msg.content.and_then(|c| c.as_text().map(|t| t.to_string())),
            search_query: None, // Derive from content if needed in future
            name: msg.name.map(|n| n.to_string()),
            tool_calls: msg
                .tool_calls
                .map(|tcs| tcs.into_iter().map(Into::into).collect()),
            reasoning_details: None,
        }
    }
}

impl From<XaiMessage> for OpenaiMessage {
    fn from(xai_msg: XaiMessage) -> Self {
        let mut content = xai_msg
            .content
            .map(|c| super::super::openai::request::MessageContent::Text(c));
        if let Some(query) = xai_msg.search_query {
            // Append search query to content for compat
            if let Some(ref mut c) = content {
                *c = super::super::openai::request::MessageContent::Text(format!(
                    "{} [Search: {}]",
                    c.as_text().unwrap_or(""),
                    query
                ));
            }
        }
        Self {
            role: xai_msg.role.into(),
            content,
            name: xai_msg.name.map(crate::domain::ToolName::new),
            tool_calls: xai_msg
                .tool_calls
                .map(|tcs| tcs.into_iter().map(Into::into).collect()),
            // Map reasoning if present
            ..Default::default()
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, Setters, Default)]
#[serde(rename_all = "camelCase")]
pub struct XaiStreamOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_usage: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_citations: Option<bool>, // XAI-specific for streaming sources
}

impl From<XaiStreamOptions> for super::super::openai::request::StreamOptions {
    fn from(so: XaiStreamOptions) -> Self {
        Self { include_usage: so.include_usage }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone, Setters, Default)]
#[setters(strip_option)]
#[serde(rename_all = "camelCase")]
pub struct XaiRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<XaiMessage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<XaiModelId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<XaiEffort>, // XAI-specific reasoning depth
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<OpenaiTool>>, // Can include x_search/web_search
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_choice: Option<ToolChoice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_options: Option<XaiStreamOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f32>,
    // Add more OpenAI-compatible fields as needed
    // XAI extensions: e.g., search_mode: Option<String> for global search prefs
}

impl From<Context> for XaiRequest {
    fn from(context: Context) -> Self {
        let messages = context
            .messages
            .into_iter()
            .map(|m| match m {
                ContextMessage::Text(t) => XaiMessage {
                    role: t.role.into(),
                    content: Some(t.content),
                    ..Default::default()
                },
                // Handle tool/image similarly
                _ => todo!(),
            })
            .collect::<Vec<_>>();

        Self {
            messages: Some(messages),
            model: Some(GROK4_FAST_REASONING.to_string()), // Default to user's preferred
            effort: context.reasoning.and_then(|r| r.effort.map(|l| match l {
                    omega_domain::Effort::Low => XaiEffort::Low,
                    omega_domain::Effort::Medium => XaiEffort::Medium,
                    omega_domain::Effort::High => XaiEffort::High
                })),
            tools: context
                .tools
                .into_iter()
                .map(OpenaiTool::from)
                .collect::<Vec<_>>()
                .into(),
            ..Default::default()
        }
    }
}

// Role enum extension if needed, but reuse openai's
use super::super::openai::request::Role;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum XaiEffort {
    Low,
    Medium,
    High,
}



pub const GROK4_FAST_REASONING: &str = "grok-4-fast-reasoning";
pub const GROK_CODE_FAST_1: &str = "grok-code-fast-1";

// Helper function to convert XaiModelId to ModelId
pub fn xai_model_id_to_model_id(model: XaiModelId) -> ModelId {
    if model == GROK4_FAST_REASONING {
        "grok-4-fast-reasoning".into()
    } else if model == GROK_CODE_FAST_1 {
        "grok-code-fast-1".into()
    } else {
        model.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_json_snapshot;

    #[test]
    fn test_xai_request_serialization() {
        let req = XaiRequest::default()
            .messages(vec![XaiMessage {
                role: Role::User,
                content: Some("Query with search".to_string()),
                search_query: Some("xAI updates".to_string()),
                ..Default::default()
            }])
            .model(GROK4_FAST_REASONING.to_string())
            .effort(XaiEffort::High)
            .tools(vec![]); // Will inject search tools via mod

        let json = serde_json::to_value(&req).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_effort_enum() {
        let effort = XaiEffort::Medium;
        let json = serde_json::to_string(&effort).unwrap();
        assert_eq!(json, r#""medium""#);
    }

    #[test]
    fn test_model_id_conversion() {
        let model = GROK_CODE_FAST_1.to_string();
        let id = xai_model_id_to_model_id(model);
        assert_eq!(id.as_str(), "grok-code-fast-1");
    }
}
