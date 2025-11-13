// SPDX-License-Identifier: AGPL-3.0-or-later
use regex::Regex;
use serde::{Deserialize, Serialize};

use super::citations::Citation; // Forward ref; assume defined later
use super::citations::match_citation;
use crate::domain::{ToolCallId, ToolName};
use super::request::XaiMessage;
use crate::domain::{ToolCallFull, ToolResult};
use crate::domain::FinishReason;
use crate::dto::openai::tool_choice::FunctionType;
use crate::dto::openai::response::ToolCall as OpenaiToolCall;

// Basic reasoning detail for <thinking> extraction
#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct ReasoningDetail {
    pub r#type: String,
    pub text: Option<String>,
    pub signature: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CitationMatch {
    pub position: usize,
    pub citation_id: u32,
    pub citation: Citation,
    pub verified: bool, // For ARL compliance
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ErrorResponse {
    pub error: ErrorDetail,
    pub quota_remaining: Option<u32>,
    pub retry_after: Option<u32>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ErrorDetail {
    pub message: String,
    pub code: String,
    pub param: Option<String>,
    pub r#type: String,
}

// XAI-specific tool call extension for search results
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct XaiToolCall {
    pub id: String,
    pub r#type: String,
    pub function: XaiFunctionCall,
    pub search_results: Option<Vec<SearchResult>>, // For x_search/web_search outputs
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct XaiFunctionCall {
    pub name: Option<String>,
    pub arguments: String, // JSON string
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct SearchResult {
    pub id: Option<String>,
    pub title: Option<String>,
    pub url: String,
    pub snippet: Option<String>,
    pub timestamp: Option<String>, // For X posts
}

impl From<OpenaiToolCall> for XaiToolCall {
    fn from(otc: OpenaiToolCall) -> Self {
        Self {
            id: otc.id.map(|id| id.to_string()).unwrap_or_default(),
            r#type: "function".to_string(),
            function: XaiFunctionCall {
                name: otc.function.name.map(|name| name.to_string()),
                arguments: otc.function.arguments,
            },
            search_results: None, // Populate post-call
        }
    }
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct XaiChoice {
    pub index: u32,
    pub message: XaiMessage,
    pub finish_reason: Option<FinishReason>,
    pub logprobs: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Default)]
pub struct XaiResponse {
    pub id: String,
    pub object: String,
    pub created: u64,
    pub model: String,
    pub choices: Vec<XaiChoice>,
    pub usage: Option<crate::domain::Usage>,
    pub sources: Option<Vec<Citation>>, // XAI citations array
    pub system_fingerprint: Option<String>,
    pub error: Option<ErrorResponse>, // For API errors
    pub citation_matches: Option<Vec<CitationMatch>>, // Fused search/citation results
}

impl XaiMessage {
    // Method to parse <thinking> and citations from raw content
    pub fn parse_content(&mut self, raw_content: String, sources: &[Citation]) -> &mut Self {
        let thinking_re = Regex::new(r"<thinking>(.*?)</thinking>").unwrap();
        let citation_re = Regex::new(r"\[(\d+)\]").unwrap();

        let mut content = raw_content;

        if let Some(caps) = thinking_re.captures(&content) {
            if let Some(thinking_text) = caps.get(1) {
                self.reasoning_details = Some(vec![ReasoningDetail {
                    r#type: "thinking".to_string(),
                    text: Some(thinking_text.as_str().to_string()),
                    signature: None,
                }]);
                // Set content to remaining text after thinking
                content = thinking_re.replace_all(&content, "").to_string();
            }
        }

        // Parse and enrich citations with matches
        let matches = match_citation(&content, sources);
        let mut enriched_content = content.clone();
        for citation_match in matches.iter().rev() { // Rev to preserve positions
            let replacement = format!("[{}] ({})", citation_match.citation_id, citation_match.citation.title);
            enriched_content = enriched_content.replacen(&format!("[{}]", citation_match.citation_id), &replacement, 1);
        }
        self.content = Some(enriched_content.trim().to_string());

        self
    }
}

impl From<ToolCallFull> for XaiToolCall {
    fn from(tcf: ToolCallFull) -> Self {
        Self {
            id: tcf.call_id.unwrap_or_default().to_string(),
            r#type: "function".to_string(),
            function: XaiFunctionCall {
                name: Some(tcf.name.to_string()),
                arguments: serde_json::to_string(&tcf.arguments).unwrap_or_default(),
            },
            search_results: None, // Set if search tool
        }
    }
}

impl From<XaiToolCall> for OpenaiToolCall {
    fn from(xtc: XaiToolCall) -> Self {
        Self {
            id: Some(ToolCallId::new(xtc.id)),
            r#type: FunctionType,
            function: super::super::openai::response::FunctionCall {
                name: xtc.function.name.map(|n| ToolName::new(n)),
                arguments: xtc.function.arguments,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_json_snapshot;
    use crate::dto::xai::citations::Citation;

    #[test]
    fn test_xai_message_parsing_thinking() {
        let mut msg = XaiMessage::default();
        let raw = r#"<thinking>Analyzing query for search relevance.</thinking> The answer is 42 with citations [1][2]."#.to_string();
        let sources = vec![
            Citation {
                id: 1,
                title: "Source 1".to_string(),
                url: "https://example.com/1".to_string(),
                snippet: Some("Snippet 1".to_string()),
                source_type: SourceType::Web,
                score: Some(0.8),
            },
            Citation {
                id: 2,
                title: "Source 2".to_string(),
                url: "https://example.com/2".to_string(),
                snippet: Some("Snippet 2".to_string()),
                source_type: SourceType::X,
                score: Some(0.6),
            },
        ];
        msg.parse_content(raw, &sources);

        assert_eq!(
            msg.content,
            Some("The answer is 42 with citations [1] (Source 1)[2] (Source 2).".to_string())
        );
        assert_eq!(
            msg.reasoning_details.as_ref().unwrap()[0].text,
            Some("Analyzing query for search relevance.".to_string())
        );
        assert!(msg.citation_matches.as_ref().unwrap()[0].verified); // Score > 0.7
        assert!(!msg.citation_matches.as_ref().unwrap()[1].verified); // Score < 0.7
    }

    #[test]
    fn test_xai_response_serialization() {
        let resp = XaiResponse {
            id: "chatcmpl-123".to_string(),
            object: "chat.completion".to_string(),
            created: 1234567890,
            model: "grok-4-fast-reasoning".to_string(),
            choices: vec![XaiChoice {
                index: 0,
                message: XaiMessage {
                    role: Role::Assistant,
                    content: Some("Response".to_string()),
                    ..Default::default()
                },
                finish_reason: Some(FinishReason::Stop),
                logprobs: None,
            }],
            usage: None,
            sources: Some(vec![]), // Placeholder
            system_fingerprint: None,
            error: None,
            citation_matches: None,
        };

        let json = serde_json::to_value(&resp).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_error_response() {
        let err = ErrorResponse {
            error: ErrorDetail {
                message: "Quota exceeded".to_string(),
                code: "quota_exceeded".to_string(),
                param: None,
                r#type: "requests".to_string(),
            },
            quota_remaining: Some(0),
            retry_after: Some(60),
        };
        let json = serde_json::to_value(&err).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_tool_call_conversion() {
        let xai_tc = XaiToolCall {
            id: "call_123".to_string(),
            r#type: "function".to_string(),
            function: XaiFunctionCall {
                name: Some("x_search".to_string()),
                arguments: r#"{"query": "xAI"}"#.to_string(),
            },
            search_results: Some(vec![SearchResult {
                id: None,
                title: None,
                url: "https://x.com/xai".to_string(),
                snippet: Some("xAI tweet".to_string()),
                timestamp: Some("2025-11-11".to_string()),
            }]),
        };

        let openai_tc: OpenaiToolCall = xai_tc.into();
        assert_eq!(openai_tc.id, "call_123");
        assert_eq!(openai_tc.function.arguments, r#"{"query": "xAI"}"#);
    }
}
