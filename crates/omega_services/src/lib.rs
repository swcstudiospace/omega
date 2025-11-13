// SPDX-License-Identifier: AGPL-3.0-or-later
mod agent_loader;
mod app_config;
mod attachment;
mod auth;
mod clipper;

mod conversation;
mod discovery;
mod env;
mod omega_services;
mod http;
mod infra;
mod mcp;
mod policy;
mod provider;
mod range;
mod template;
mod tool_services;
mod utils;
mod workflow;

pub use agent_loader::*;

// Load knowledge in agent loader
pub async fn load_agent_knowledge(client: &reqwest::Client, cid: &str) -> anyhow::Result<()> {
    let content = omega_knowledge::ipfs_fetch(client, cid).await?;
    // Inject knowledge into agent context
    tracing::info!("Loaded knowledge from IPFS: {}", content.len());
    Ok(())
}
pub use clipper::*;
pub use discovery::*;
pub use omega_services::*;
pub use infra::*;
pub use policy::*;
