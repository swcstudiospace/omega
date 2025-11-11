// SPDX-License-Identifier: AGPL-3.0-or-later
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;

use bytes::Bytes;
use omega_domain::{CommandOutput, Environment, McpServerConfig};
use omega_fs::FileInfo as FileInfoData;
use omega_services::{
    CommandInfra, DirectoryReaderInfra, EnvironmentInfra, FileDirectoryInfra, FileInfoInfra,
    FileReaderInfra, FileRemoverInfra, FileWriterInfra, HttpInfra, McpServerInfra, SnapshotInfra,
    UserInfra, WalkerInfra,
};
use reqwest::header::HeaderMap;
use reqwest::{Response, Url};
use reqwest_eventsource::EventSource;

use crate::env::OmegaEnvironmentInfra;
use crate::executor::OmegaCommandExecutorService;
use crate::fs_create_dirs::OmegaCreateDirsService;
use crate::fs_meta::OmegaFileMetaService;
use crate::fs_read::OmegaFileReadService;
use crate::fs_read_dir::OmegaDirectoryReaderService;
use crate::fs_remove::OmegaFileRemoveService;
use crate::fs_snap::OmegaFileSnapshotService;
use crate::fs_write::OmegaFileWriteService;
use crate::http::OmegaHttpInfra;
use crate::inquire::OmegaInquire;
use crate::mcp_client::OmegaMcpClient;
use crate::mcp_server::OmegaMcpServer;
use crate::walker::OmegaWalkerService;

#[derive(Clone)]
pub struct OmegaInfra {
    // TODO: Drop the "Service" suffix. Use names like OmegaFileReader, OmegaFileWriter,
    // OmegaHttpClient etc.
    file_read_service: Arc<OmegaFileReadService>,
    file_write_service: Arc<OmegaFileWriteService<OmegaFileSnapshotService>>,
    environment_service: Arc<OmegaEnvironmentInfra>,
    file_snapshot_service: Arc<OmegaFileSnapshotService>,
    file_meta_service: Arc<OmegaFileMetaService>,
    file_remove_service: Arc<OmegaFileRemoveService<OmegaFileSnapshotService>>,
    create_dirs_service: Arc<OmegaCreateDirsService>,
    directory_reader_service: Arc<OmegaDirectoryReaderService>,
    command_executor_service: Arc<OmegaCommandExecutorService>,
    inquire_service: Arc<OmegaInquire>,
    mcp_server: OmegaMcpServer,
    walker_service: Arc<OmegaWalkerService>,
    http_service: Arc<OmegaHttpInfra>,
}

impl OmegaInfra {
    pub fn new(restricted: bool, cwd: PathBuf) -> Self {
        let environment_service = Arc::new(OmegaEnvironmentInfra::new(restricted, cwd));
        let env = environment_service.get_environment();
        let file_snapshot_service = Arc::new(OmegaFileSnapshotService::new(env.clone()));
        let http_service = Arc::new(OmegaHttpInfra::new(env.http.clone()));
        Self {
            file_read_service: Arc::new(OmegaFileReadService::new()),
            file_write_service: Arc::new(OmegaFileWriteService::new(file_snapshot_service.clone())),
            file_meta_service: Arc::new(OmegaFileMetaService),
            file_remove_service: Arc::new(OmegaFileRemoveService::new(
                file_snapshot_service.clone(),
            )),
            environment_service,
            file_snapshot_service,
            create_dirs_service: Arc::new(OmegaCreateDirsService),
            directory_reader_service: Arc::new(OmegaDirectoryReaderService),
            command_executor_service: Arc::new(OmegaCommandExecutorService::new(
                restricted,
                env.clone(),
            )),
            inquire_service: Arc::new(OmegaInquire::new()),
            mcp_server: OmegaMcpServer,
            walker_service: Arc::new(OmegaWalkerService::new()),
            http_service,
        }
    }
}

impl EnvironmentInfra for OmegaInfra {
    fn get_environment(&self) -> Environment {
        self.environment_service.get_environment()
    }

    fn get_env_var(&self, key: &str) -> Option<String> {
        self.environment_service.get_env_var(key)
    }
}

#[async_trait::async_trait]
impl FileReaderInfra for OmegaInfra {
    async fn read_utf8(&self, path: &Path) -> anyhow::Result<String> {
        self.file_read_service.read_utf8(path).await
    }

    async fn read(&self, path: &Path) -> anyhow::Result<Vec<u8>> {
        self.file_read_service.read(path).await
    }

    async fn range_read_utf8(
        &self,
        path: &Path,
        start_line: u64,
        end_line: u64,
    ) -> anyhow::Result<(String, FileInfoData)> {
        self.file_read_service
            .range_read_utf8(path, start_line, end_line)
            .await
    }
}

#[async_trait::async_trait]
impl FileWriterInfra for OmegaInfra {
    async fn write(
        &self,
        path: &Path,
        contents: Bytes,
        capture_snapshot: bool,
    ) -> anyhow::Result<()> {
        self.file_write_service
            .write(path, contents, capture_snapshot)
            .await
    }

    async fn write_temp(&self, prefix: &str, ext: &str, content: &str) -> anyhow::Result<PathBuf> {
        self.file_write_service
            .write_temp(prefix, ext, content)
            .await
    }
}

#[async_trait::async_trait]
impl FileInfoInfra for OmegaInfra {
    async fn is_binary(&self, path: &Path) -> anyhow::Result<bool> {
        self.file_meta_service.is_binary(path).await
    }

    async fn is_file(&self, path: &Path) -> anyhow::Result<bool> {
        self.file_meta_service.is_file(path).await
    }

    async fn exists(&self, path: &Path) -> anyhow::Result<bool> {
        self.file_meta_service.exists(path).await
    }

    async fn file_size(&self, path: &Path) -> anyhow::Result<u64> {
        self.file_meta_service.file_size(path).await
    }
}

#[async_trait::async_trait]
impl SnapshotInfra for OmegaInfra {
    async fn create_snapshot(&self, file_path: &Path) -> anyhow::Result<omega_snaps::Snapshot> {
        self.file_snapshot_service.create_snapshot(file_path).await
    }

    async fn undo_snapshot(&self, file_path: &Path) -> anyhow::Result<()> {
        self.file_snapshot_service.undo_snapshot(file_path).await
    }
}

#[async_trait::async_trait]
impl FileRemoverInfra for OmegaInfra {
    async fn remove(&self, path: &Path) -> anyhow::Result<()> {
        self.file_remove_service.remove(path).await
    }
}

#[async_trait::async_trait]
impl FileDirectoryInfra for OmegaInfra {
    async fn create_dirs(&self, path: &Path) -> anyhow::Result<()> {
        self.create_dirs_service.create_dirs(path).await
    }
}

#[async_trait::async_trait]
impl CommandInfra for OmegaInfra {
    async fn execute_command(
        &self,
        command: String,
        working_dir: PathBuf,
    ) -> anyhow::Result<CommandOutput> {
        self.command_executor_service
            .execute_command(command, working_dir)
            .await
    }

    async fn execute_command_raw(
        &self,
        command: &str,
        working_dir: PathBuf,
    ) -> anyhow::Result<ExitStatus> {
        self.command_executor_service
            .execute_command_raw(command, working_dir)
            .await
    }
}

#[async_trait::async_trait]
impl UserInfra for OmegaInfra {
    async fn prompt_question(&self, question: &str) -> anyhow::Result<Option<String>> {
        self.inquire_service.prompt_question(question).await
    }

    async fn select_one<T: std::fmt::Display + Send + 'static>(
        &self,
        message: &str,
        options: Vec<T>,
    ) -> anyhow::Result<Option<T>> {
        self.inquire_service.select_one(message, options).await
    }

    async fn select_many<T: std::fmt::Display + Clone + Send + 'static>(
        &self,
        message: &str,
        options: Vec<T>,
    ) -> anyhow::Result<Option<Vec<T>>> {
        self.inquire_service.select_many(message, options).await
    }
}

#[async_trait::async_trait]
impl McpServerInfra for OmegaInfra {
    type Client = OmegaMcpClient;

    async fn connect(&self, config: McpServerConfig) -> anyhow::Result<Self::Client> {
        self.mcp_server.connect(config).await
    }
}

#[async_trait::async_trait]
impl WalkerInfra for OmegaInfra {
    async fn walk(&self, config: omega_app::Walker) -> anyhow::Result<Vec<omega_app::WalkedFile>> {
        self.walker_service.walk(config).await
    }
}

#[async_trait::async_trait]
impl HttpInfra for OmegaInfra {
    async fn get(&self, url: &Url, headers: Option<HeaderMap>) -> anyhow::Result<Response> {
        self.http_service.get(url, headers).await
    }

    async fn post(&self, url: &Url, body: Bytes) -> anyhow::Result<Response> {
        self.http_service.post(url, body).await
    }

    async fn delete(&self, url: &Url) -> anyhow::Result<Response> {
        self.http_service.delete(url).await
    }
    async fn eventsource(
        &self,
        url: &Url,
        headers: Option<HeaderMap>,
        body: Bytes,
    ) -> anyhow::Result<EventSource> {
        self.http_service.eventsource(url, headers, body).await
    }
}
#[async_trait::async_trait]
impl DirectoryReaderInfra for OmegaInfra {
    async fn read_directory_files(
        &self,
        directory: &Path,
        pattern: Option<&str>,
    ) -> anyhow::Result<Vec<(PathBuf, String)>> {
        self.directory_reader_service
            .read_directory_files(directory, pattern)
            .await
    }
}
