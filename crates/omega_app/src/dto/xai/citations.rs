// SPDX-License-Identifier: AGPL-3.0-or-later
use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct Citation {
    pub id: u32, // Index for [1], [2] etc.
    pub title: String,
    pub url: String,
    pub snippet: Option<String>,
    #[serde(rename = "type")]
    pub source_type: SourceType,
    pub score: Option<f32>, // Relevance score from search
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SourceType {
    Web,
    X,        // Twitter post/thread
    Internal, // Generated or from knowledge
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq)]
pub struct CitationMatch {
    pub position: usize,
    pub citation_id: u32,
    pub citation: Citation,
    pub verified: bool, // score > 0.7 for ARL compliance
}

impl<'de> Deserialize<'de> for Citation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Inner {
            #[serde(rename = "citation_id")]
            id: Option<u32>,
            title: String,
            url: String,
            snippet: Option<String>,
            #[serde(rename = "source_type", default)]
            source_type: Option<SourceType>,
            score: Option<f32>,
        }

        let inner = Inner::deserialize(deserializer)?;
        Ok(Self {
            id: inner.id.unwrap_or(0),
            title: inner.title,
            url: inner.url,
            snippet: inner.snippet,
            source_type: inner.source_type.unwrap_or(SourceType::Web),
            score: inner.score,
        })
    }
}

// Helper to match inline citations [n] to CitationMatch
pub fn match_citation(content: &str, citations: &[Citation]) -> Vec<CitationMatch> {
    let re = regex::Regex::new(r"\[(\d+)\]").unwrap();
    re.captures_iter(content)
        .enumerate()
        .filter_map(|(pos, cap)| {
            if let Some(id_str) = cap.get(1) {
                let id = id_str.as_str().parse::<u32>().unwrap_or(0);
                if let Some(cit) = citations.iter().find(|c| c.id == id) {
                    Some(CitationMatch {
                        position: pos,
                        citation_id: id,
                        citation: cit.clone(),
                        verified: validate_citation(cit),
                    })
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect()
}

pub fn validate_citation(c: &Citation) -> bool {
    c.score.map_or(false, |s| s > 0.7)
}

#[cfg(test)]
mod tests {
    use super::*;
    use insta::assert_json_snapshot;

    #[test]
    fn test_citation_deserialization() {
        let json = r#"
        {
            "citation_id": 1,
            "title": "xAI Announcement",
            "url": "https://x.ai/blog",
            "snippet": "Latest on Grok models",
            "source_type": "web",
            "score": 0.95
        }
        "#;

        let cit: Citation = serde_json::from_str(json).unwrap();
        assert_eq!(cit.id, 1);
        assert_eq!(cit.source_type, SourceType::Web);
        assert_eq!(cit.score, Some(0.95));
    }

    #[test]
    fn test_citation_without_id() {
        let json = r#"
        {
            "title": "Default Title",
            "url": "https://example.com"
        }
        "#;

        let cit: Citation = serde_json::from_str(json).unwrap();
        assert_eq!(cit.id, 0);
        assert_eq!(cit.source_type, SourceType::Web);
    }

    #[test]
    fn test_match_citation() {
        let content = "See [1] and [2] for details.";
        let citations = vec![
            Citation {
                id: 1,
                title: "Source1".to_string(),
                url: "url1".to_string(),
                snippet: None,
                source_type: SourceType::Web,
                score: Some(0.8),
            },
            Citation {
                id: 2,
                title: "Source2".to_string(),
                url: "url2".to_string(),
                snippet: None,
                source_type: SourceType::X,
                score: Some(0.6),
            },
        ];

        let matches = match_citation(content, &citations);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].citation_id, 1);
        assert!(matches[0].verified); // 0.8 > 0.7
        assert_eq!(matches[1].citation_id, 2);
        assert!(!matches[1].verified); // 0.6 < 0.7
    }

    #[test]
    fn test_validate_citation() {
        let valid = Citation {
            id: 1,
            title: "Valid".to_string(),
            url: "url".to_string(),
            snippet: None,
            source_type: SourceType::Web,
            score: Some(0.8),
        };
        assert!(validate_citation(&valid));

        let invalid = Citation {
            id: 2,
            title: "Invalid".to_string(),
            url: "url".to_string(),
            snippet: None,
            source_type: SourceType::X,
            score: Some(0.6),
        };
        assert!(!validate_citation(&invalid));

        let no_score = Citation {
            id: 3,
            title: "No Score".to_string(),
            url: "url".to_string(),
            snippet: None,
            source_type: SourceType::Internal,
            score: None,
        };
        assert!(!validate_citation(&no_score));
    }

    #[test]
    fn test_citation_serialization() {
        let cit = Citation {
            id: 1,
            title: "Test Citation".to_string(),
            url: "https://test.com".to_string(),
            snippet: Some("Test snippet".to_string()),
            source_type: SourceType::X,
            score: Some(0.8),
        };

        let json = serde_json::to_value(&cit).unwrap();
        assert_json_snapshot!(json);
    }
}
