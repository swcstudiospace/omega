// SPDX-License-Identifier: AGPL-3.0-or-later
mod error;
mod parser;

pub use error::{JsonRepairError, Result};
pub use parser::json_repair;
