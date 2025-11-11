// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::Deserialize;

#[derive(Debug, Deserialize, Clone, PartialEq, thiserror::Error)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum Error {
    #[error("Overload error: {message}")]
    OverloadedError { message: String },
}
