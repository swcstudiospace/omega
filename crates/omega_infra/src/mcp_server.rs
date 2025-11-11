// SPDX-License-Identifier: AGPL-3.0-or-later
use omega_domain::McpServerConfig;
use omega_services::McpServerInfra;

use crate::mcp_client::OmegaMcpClient;

#[derive(Clone)]
pub struct OmegaMcpServer;

#[async_trait::async_trait]
impl McpServerInfra for OmegaMcpServer {
    type Client = OmegaMcpClient;

    async fn connect(&self, config: McpServerConfig) -> anyhow::Result<Self::Client> {
        Ok(OmegaMcpClient::new(config))
    }
}
