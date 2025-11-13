// SPDX-License-Identifier: AGPL-3.0-or-later

use std::collections::HashMap;

use anyhow::{anyhow, Result};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::stable_graph::EdgeIndex;
use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Semantic Graph for knowledge engineering
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticGraph {
    graph: DiGraph<String, f32>,
    nodes: HashMap<String, NodeIndex>,
}

impl Default for SemanticGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl SemanticGraph {
    pub fn new() -> Self {
        Self { graph: DiGraph::new(), nodes: HashMap::new() }
    }

    pub fn add_node(&mut self, id: &str, label: &str) -> NodeIndex {
        let idx = self.graph.add_node(label.to_string());
        self.nodes.insert(id.to_string(), idx);
        idx
    }

    pub fn add_edge(
        &mut self,
        from: &str,
        to: &str,
        weight: f32,
    ) -> Option<(NodeIndex, EdgeIndex)> {
        let from_idx = self.nodes.get(from)?;
        let to_idx = self.nodes.get(to)?;
        let edge = self.graph.add_edge(*from_idx, *to_idx, weight);
        Some((*from_idx, edge))
    }
}

/// WEB3.ARL IPFS fetch hook
pub async fn ipfs_fetch(client: &Client, cid: &str) -> Result<String> {
    let url = format!("https://ipfs.io/ipfs/{}", cid);
    let resp = client.get(&url).send().await?;
    resp.text()
        .await
        .map_err(|e| anyhow!("IPFS fetch error: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_build() {
        let mut graph = SemanticGraph::new();
        let _n1 = graph.add_node("n1", "Node1");
        let _n2 = graph.add_node("n2", "Node2");
        graph.add_edge("n1", "n2", 1.0);
        assert_eq!(graph.graph.node_count(), 2);
    }

    #[tokio::test]
    async fn test_mock_ipfs() {
        // Mock client for test
        let client = Client::new();
        // Use mock CID or skip real fetch
        let result = ipfs_fetch(&client, "QmMock").await;
        assert!(result.is_err()); // Expect error for mock
    }
}
