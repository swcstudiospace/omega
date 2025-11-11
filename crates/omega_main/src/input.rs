// SPDX-License-Identifier: AGPL-3.0-or-later
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use omega_api::Environment;
use omega_display::TitleFormat;
use tokio::fs;

use crate::editor::{OmegaEditor, ReadResult};
use crate::model::{Command, OmegaCommandManager};
use crate::prompt::OmegaPrompt;
use crate::tracker;

/// Console implementation for handling user input via command line.
#[derive(Debug)]
pub struct Console {
    env: Environment,
    command: Arc<OmegaCommandManager>,
}

impl Console {
    /// Creates a new instance of `Console`.
    pub fn new(env: Environment, command: Arc<OmegaCommandManager>) -> Self {
        Self { env, command }
    }
}

impl Console {
    pub async fn upload<P: Into<PathBuf> + Send>(&self, path: P) -> anyhow::Result<Command> {
        let path = path.into();
        let content = fs::read_to_string(&path).await?.trim().to_string();

        println!("{}", content.clone());
        Ok(Command::Message(content))
    }

    pub async fn prompt(&self, prompt: OmegaPrompt) -> anyhow::Result<Command> {
        let engine = Mutex::new(OmegaEditor::new(self.env.clone(), self.command.clone()));

        loop {
            let mut omega_editor = engine.lock().unwrap();
            let user_input = omega_editor.prompt(&prompt)?;
            drop(omega_editor);
            match user_input {
                ReadResult::Continue => continue,
                ReadResult::Exit => return Ok(Command::Exit),
                ReadResult::Empty => continue,
                ReadResult::Success(text) => {
                    tracker::prompt(text.clone());
                    match self.command.parse(&text) {
                        Ok(command) => return Ok(command),
                        Err(error) => {
                            tracing::error!(error = ?error);
                            eprintln!("{}", TitleFormat::error(error.to_string()));
                        }
                    }
                }
            }
        }
    }
}
