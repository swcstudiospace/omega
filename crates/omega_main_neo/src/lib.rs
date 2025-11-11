// SPDX-License-Identifier: AGPL-3.0-or-later
mod domain;
mod entrypoint;
mod event_reader;
mod executor;
mod run;
mod widgets;

use lazy_static::lazy_static;

lazy_static! {
    pub static ref TRACKER: omega_tracker::Tracker = omega_tracker::Tracker::default();
}

pub use entrypoint::main_neo;
pub use run::run;
