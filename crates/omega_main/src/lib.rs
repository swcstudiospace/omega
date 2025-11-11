// SPDX-License-Identifier: AGPL-3.0-or-later
mod banner;
mod cli;
mod completer;
mod editor;
mod info;
mod input;
mod model;
mod prompt;
mod sandbox;
mod select;
mod state;
mod tools_display;
pub mod tracker;
mod ui;
mod update;

pub use cli::Cli;
use lazy_static::lazy_static;
pub use sandbox::Sandbox;
pub use ui::UI;

lazy_static! {
    pub static ref TRACKER: omega_tracker::Tracker = omega_tracker::Tracker::default();
}
