// SPDX-License-Identifier: AGPL-3.0-or-later
use std::sync::Arc;

use anyhow::Result;
use omega_app::domain::File;
use omega_app::{FileDiscoveryService, Walker};

use crate::{EnvironmentInfra, WalkerInfra};

pub struct OmegaDiscoveryService<F> {
    service: Arc<F>,
}

impl<F> OmegaDiscoveryService<F> {
    pub fn new(service: Arc<F>) -> Self {
        Self { service }
    }
}

impl<F: EnvironmentInfra + WalkerInfra> OmegaDiscoveryService<F> {
    async fn discover_with_config(&self, config: Walker) -> Result<Vec<File>> {
        let files = self.service.walk(config).await?;
        Ok(files
            .into_iter()
            .map(|file| File { path: file.path.clone(), is_dir: file.is_dir() })
            .collect())
    }
}

#[async_trait::async_trait]
impl<F: EnvironmentInfra + WalkerInfra + Send + Sync> FileDiscoveryService
    for OmegaDiscoveryService<F>
{
    async fn collect_files(&self, config: Walker) -> Result<Vec<File>> {
        self.discover_with_config(config).await
    }
}
