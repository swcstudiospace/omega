// SPDX-License-Identifier: AGPL-3.0-or-later
use std::sync::Arc;

use omega_app::EnvironmentService;
use omega_app::domain::Environment;

use crate::EnvironmentInfra;

pub struct OmegaEnvironmentService<F>(Arc<F>);

impl<F> OmegaEnvironmentService<F> {
    pub fn new(infra: Arc<F>) -> Self {
        Self(infra)
    }
}

impl<F: EnvironmentInfra> EnvironmentService for OmegaEnvironmentService<F> {
    fn get_environment(&self) -> Environment {
        self.0.get_environment()
    }
}
