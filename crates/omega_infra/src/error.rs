// SPDX-License-Identifier: AGPL-3.0-or-later
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Unsupported MCP response: {0}")]
    UnsupportedMcpResponse(&'static str),
}
