// SPDX-License-Identifier: AGPL-3.0-or-later
use serde_json::json;

use crate::domain::ToolDefinition;
use crate::dto::openai::request::{FunctionDescription, Tool};
use crate::dto::openai::tool_choice::FunctionType;

// Pre-defined XAI search tools
pub fn x_search_tool() -> Tool {
    Tool {
        r#type: FunctionType::default(),
        function: FunctionDescription {
            description: Some(
                "Search X (Twitter) for real-time posts, threads, and trends".to_string(),
            ),
            name: "x_search".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query for X posts"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Number of results (default 10, max 30)",
                        "default": 10
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["top", "latest"],
                        "description": "Search mode (default 'top')",
                        "default": "top"
                    }
                },
                "required": ["query"]
            }),
        },
    }
}

pub fn web_search_tool() -> Tool {
    Tool {
        r#type: FunctionType::default(),
        function: FunctionDescription {
            description: Some("Search the web for up-to-date information and sources".to_string()),
            name: "web_search".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Web search query"
                    },
                    "num_results": {
                        "type": "integer",
                        "description": "Number of results (default 5, max 20)",
                        "default": 5
                    },
                    "safe": {
                        "type": "boolean",
                        "description": "Enable safe search (default true)",
                        "default": true
                    }
                },
                "required": ["query"]
            }),
        },
    }
}

pub fn x_keyword_search_tool() -> Tool {
    Tool {
        r#type: FunctionType::default(),
        function: FunctionDescription {
            description: Some("Keyword search on X for precise posts using operators".to_string()),
            name: "x_keyword_search".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Search query with operators (e.g., from:user since:2025-01-01)"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Number of results (default 10, max 30)",
                        "default": 10
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["top", "latest"],
                        "description": "Search mode (default 'top')",
                        "default": "top"
                    }
                },
                "required": ["query"]
            }),
        },
    }
}

pub fn x_semantic_search_tool() -> Tool {
    Tool {
        r#type: FunctionType::default(),
        function: FunctionDescription {
            description: Some("Semantic search on X for conceptually similar posts".to_string()),
            name: "x_semantic_search".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Semantic query for conceptual matching"
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Number of results (default 10, max 30)",
                        "default": 10
                    },
                    "threshold": {
                        "type": "number",
                        "description": "Similarity threshold (0.0-1.0, default 0.8)",
                        "default": 0.8
                    }
                },
                "required": ["query"]
            }),
        },
    }
}

pub fn default_xai_tools() -> Vec<Tool> {
    vec![x_search_tool(), x_keyword_search_tool(), x_semantic_search_tool(), web_search_tool()]
}

// Note: From<ToolDefinition> for Tool is implemented in the openai module to avoid conflicts

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_json_snapshot;

    #[test]
    fn test_x_search_tool_json() {
        let tool = x_search_tool();
        let json = serde_json::to_value(&tool).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_x_keyword_search_tool_json() {
        let tool = x_keyword_search_tool();
        let json = serde_json::to_value(&tool).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_x_semantic_search_tool_json() {
        let tool = x_semantic_search_tool();
        let json = serde_json::to_value(&tool).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_web_search_tool_json() {
        let tool = web_search_tool();
        let json = serde_json::to_value(&tool).unwrap();
        assert_json_snapshot!(json);
    }

    #[test]
    fn test_default_tools() {
        let tools = default_xai_tools();
        assert_eq!(tools.len(), 4);
        assert_eq!(tools[0].function.name, "x_search");
        assert_eq!(tools[1].function.name, "x_keyword_search");
        assert_eq!(tools[2].function.name, "x_semantic_search");
        assert_eq!(tools[3].function.name, "web_search");
    }
}
