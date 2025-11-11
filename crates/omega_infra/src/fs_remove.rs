// SPDX-License-Identifier: AGPL-3.0-or-later
use std::path::Path;
use std::sync::Arc;

use omega_services::{FileRemoverInfra, SnapshotInfra};

#[derive(Default)]
pub struct OmegaFileRemoveService<S> {
    snaps: Arc<S>,
}

impl<S> OmegaFileRemoveService<S> {
    pub fn new(snaps: Arc<S>) -> Self {
        Self { snaps }
    }
}

#[async_trait::async_trait]
impl<S: SnapshotInfra> FileRemoverInfra for OmegaFileRemoveService<S> {
    async fn remove(&self, path: &Path) -> anyhow::Result<()> {
        let _ = self.snaps.create_snapshot(path).await?;
        Ok(omega_fs::OmegaFS::remove_file(path).await?)
    }
}
