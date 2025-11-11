// SPDX-License-Identifier: AGPL-3.0-or-later
use serde::Serialize;

#[derive(Serialize)]
pub struct File {
    pub path: String,
    pub is_dir: bool,
}
