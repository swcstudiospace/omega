// SPDX-License-Identifier: AGPL-3.0-or-later
use omega_api::ChatResponse;

/// Enum to differentiate between user and assistant messages
#[derive(Debug, Clone)]
pub enum Message {
    User(String),
    Assistant(ChatResponse),
}
