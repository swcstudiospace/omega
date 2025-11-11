// SPDX-License-Identifier: AGPL-3.0-or-later
// Export the modules
mod service;
mod snapshot;

// Re-export the SnapshotInfo struct and SnapshotId
pub use service::*;
pub use snapshot::{Snapshot, SnapshotId};
