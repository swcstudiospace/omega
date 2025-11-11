// SPDX-License-Identifier: AGPL-3.0-or-later
use std::sync::Arc;

use omega_app::Services;

use crate::agent_loader::AgentLoaderService as OmegaAgentLoaderService;
use crate::app_config::OmegaConfigService;
use crate::attachment::OmegaChatRequest;
use crate::auth::OmegaAuthService;
use crate::conversation::OmegaConversationService;
use crate::discovery::OmegaDiscoveryService;
use crate::env::OmegaEnvironmentService;
use crate::infra::HttpInfra;
use crate::mcp::{OmegaMcpManager, OmegaMcpService};
use crate::policy::OmegaPolicyService;
use crate::provider::{OmegaProviderRegistry, OmegaProviderService};
use crate::template::OmegaTemplateService;
use crate::tool_services::{
    OmegaFetch, OmegaFollowup, OmegaFsCreate, OmegaFsPatch, OmegaFsRead, OmegaFsRemove,
    OmegaFsSearch, OmegaFsUndo, OmegaPlanCreate, OmegaShell,
};
use crate::workflow::OmegaWorkflowService;
use crate::{
    CommandInfra, DirectoryReaderInfra, EnvironmentInfra, FileDirectoryInfra, FileInfoInfra,
    FileReaderInfra, FileRemoverInfra, FileWriterInfra, McpServerInfra, SnapshotInfra, UserInfra,
    WalkerInfra,
};

type McpService<F> = OmegaMcpService<OmegaMcpManager<F>, F, <F as McpServerInfra>::Client>;
type AuthService<F> = OmegaAuthService<F>;

/// OmegaApp is the main application container that implements the App trait.
/// It provides access to all core services required by the application.
///
/// Type Parameters:
/// - F: The infrastructure implementation that provides core services like
///   environment, file reading, vector indexing, and embedding.
#[derive(Clone)]
pub struct OmegaServices<F: HttpInfra + EnvironmentInfra + McpServerInfra + WalkerInfra> {
    chat_service: Arc<OmegaProviderService<F>>,
    conversation_service: Arc<OmegaConversationService<McpService<F>>>,
    template_service: Arc<OmegaTemplateService<F>>,
    attachment_service: Arc<OmegaChatRequest<F>>,
    workflow_service: Arc<OmegaWorkflowService<F>>,
    discovery_service: Arc<OmegaDiscoveryService<F>>,
    mcp_manager: Arc<OmegaMcpManager<F>>,
    file_create_service: Arc<OmegaFsCreate<F>>,
    plan_create_service: Arc<OmegaPlanCreate<F>>,
    file_read_service: Arc<OmegaFsRead<F>>,
    file_search_service: Arc<OmegaFsSearch<F>>,
    file_remove_service: Arc<OmegaFsRemove<F>>,
    file_patch_service: Arc<OmegaFsPatch<F>>,
    file_undo_service: Arc<OmegaFsUndo<F>>,
    shell_service: Arc<OmegaShell<F>>,
    fetch_service: Arc<OmegaFetch>,
    followup_service: Arc<OmegaFollowup<F>>,
    mcp_service: Arc<McpService<F>>,
    env_service: Arc<OmegaEnvironmentService<F>>,
    config_service: Arc<OmegaConfigService<F>>,
    auth_service: Arc<AuthService<F>>,
    provider_service: Arc<OmegaProviderRegistry<F>>,
    agent_loader_service: Arc<OmegaAgentLoaderService<F>>,
    policy_service: OmegaPolicyService<F>,
}

impl<
    F: McpServerInfra
        + EnvironmentInfra
        + FileWriterInfra
        + FileInfoInfra
        + FileReaderInfra
        + HttpInfra
        + WalkerInfra
        + DirectoryReaderInfra
        + UserInfra,
> OmegaServices<F>
{
    pub fn new(infra: Arc<F>) -> Self {
        let mcp_manager = Arc::new(OmegaMcpManager::new(infra.clone()));
        let mcp_service = Arc::new(OmegaMcpService::new(mcp_manager.clone(), infra.clone()));
        let template_service = Arc::new(OmegaTemplateService::new(infra.clone()));
        let attachment_service = Arc::new(OmegaChatRequest::new(infra.clone()));

        let workflow_service = Arc::new(OmegaWorkflowService::new(infra.clone()));
        let suggestion_service = Arc::new(OmegaDiscoveryService::new(infra.clone()));
        let conversation_service = Arc::new(OmegaConversationService::new(mcp_service.clone()));
        let config_service = Arc::new(OmegaConfigService::new(infra.clone()));
        let auth_service = Arc::new(OmegaAuthService::new(infra.clone()));
        let chat_service = Arc::new(OmegaProviderService::<F>::new(infra.clone()));
        let file_create_service = Arc::new(OmegaFsCreate::new(infra.clone()));
        let plan_create_service = Arc::new(OmegaPlanCreate::new(infra.clone()));
        let file_read_service = Arc::new(OmegaFsRead::new(infra.clone()));
        let file_search_service = Arc::new(OmegaFsSearch::new(infra.clone()));
        let file_remove_service = Arc::new(OmegaFsRemove::new(infra.clone()));
        let file_patch_service = Arc::new(OmegaFsPatch::new(infra.clone()));
        let file_undo_service = Arc::new(OmegaFsUndo::new(infra.clone()));
        let shell_service = Arc::new(OmegaShell::new(infra.clone()));
        let fetch_service = Arc::new(OmegaFetch::new());
        let followup_service = Arc::new(OmegaFollowup::new(infra.clone()));
        let provider_service = Arc::new(OmegaProviderRegistry::new(infra.clone()));
        let env_service = Arc::new(OmegaEnvironmentService::new(infra.clone()));
        let agent_loader_service = Arc::new(OmegaAgentLoaderService::new(infra.clone()));
        let policy_service = OmegaPolicyService::new(infra.clone());

        Self {
            conversation_service,
            attachment_service,
            template_service,
            workflow_service,
            discovery_service: suggestion_service,
            mcp_manager,
            file_create_service,
            plan_create_service,
            file_read_service,
            file_search_service,
            file_remove_service,
            file_patch_service,
            file_undo_service,
            shell_service,
            fetch_service,
            followup_service,
            mcp_service,
            env_service,
            config_service,
            auth_service,
            chat_service,
            provider_service,
            agent_loader_service,
            policy_service,
        }
    }
}

impl<
    F: FileReaderInfra
        + FileWriterInfra
        + CommandInfra
        + UserInfra
        + SnapshotInfra
        + McpServerInfra
        + FileRemoverInfra
        + FileInfoInfra
        + FileDirectoryInfra
        + EnvironmentInfra
        + DirectoryReaderInfra
        + HttpInfra
        + WalkerInfra
        + Clone,
> Services for OmegaServices<F>
{
    type ProviderService = OmegaProviderService<F>;
    type ConversationService = OmegaConversationService<McpService<F>>;
    type TemplateService = OmegaTemplateService<F>;
    type AttachmentService = OmegaChatRequest<F>;
    type EnvironmentService = OmegaEnvironmentService<F>;
    type WorkflowService = OmegaWorkflowService<F>;
    type FileDiscoveryService = OmegaDiscoveryService<F>;
    type McpConfigManager = OmegaMcpManager<F>;
    type FsCreateService = OmegaFsCreate<F>;
    type PlanCreateService = OmegaPlanCreate<F>;
    type FsPatchService = OmegaFsPatch<F>;
    type FsReadService = OmegaFsRead<F>;
    type FsRemoveService = OmegaFsRemove<F>;
    type FsSearchService = OmegaFsSearch<F>;
    type FollowUpService = OmegaFollowup<F>;
    type FsUndoService = OmegaFsUndo<F>;
    type NetFetchService = OmegaFetch;
    type ShellService = OmegaShell<F>;
    type McpService = McpService<F>;
    type AppConfigService = OmegaConfigService<F>;
    type AuthService = AuthService<F>;
    type ProviderRegistry = OmegaProviderRegistry<F>;
    type AgentLoaderService = OmegaAgentLoaderService<F>;
    type PolicyService = OmegaPolicyService<F>;

    fn provider_service(&self) -> &Self::ProviderService {
        &self.chat_service
    }

    fn conversation_service(&self) -> &Self::ConversationService {
        &self.conversation_service
    }

    fn template_service(&self) -> &Self::TemplateService {
        &self.template_service
    }

    fn attachment_service(&self) -> &Self::AttachmentService {
        &self.attachment_service
    }

    fn environment_service(&self) -> &Self::EnvironmentService {
        &self.env_service
    }

    fn workflow_service(&self) -> &Self::WorkflowService {
        self.workflow_service.as_ref()
    }

    fn file_discovery_service(&self) -> &Self::FileDiscoveryService {
        self.discovery_service.as_ref()
    }

    fn mcp_config_manager(&self) -> &Self::McpConfigManager {
        self.mcp_manager.as_ref()
    }

    fn fs_create_service(&self) -> &Self::FsCreateService {
        &self.file_create_service
    }

    fn plan_create_service(&self) -> &Self::PlanCreateService {
        &self.plan_create_service
    }

    fn fs_patch_service(&self) -> &Self::FsPatchService {
        &self.file_patch_service
    }

    fn fs_read_service(&self) -> &Self::FsReadService {
        &self.file_read_service
    }

    fn fs_remove_service(&self) -> &Self::FsRemoveService {
        &self.file_remove_service
    }

    fn fs_search_service(&self) -> &Self::FsSearchService {
        &self.file_search_service
    }

    fn follow_up_service(&self) -> &Self::FollowUpService {
        &self.followup_service
    }

    fn fs_undo_service(&self) -> &Self::FsUndoService {
        &self.file_undo_service
    }

    fn net_fetch_service(&self) -> &Self::NetFetchService {
        &self.fetch_service
    }

    fn shell_service(&self) -> &Self::ShellService {
        &self.shell_service
    }

    fn mcp_service(&self) -> &Self::McpService {
        &self.mcp_service
    }

    fn auth_service(&self) -> &Self::AuthService {
        self.auth_service.as_ref()
    }

    fn app_config_service(&self) -> &Self::AppConfigService {
        self.config_service.as_ref()
    }

    fn provider_registry(&self) -> &Self::ProviderRegistry {
        &self.provider_service
    }
    fn agent_loader_service(&self) -> &Self::AgentLoaderService {
        &self.agent_loader_service
    }

    fn policy_service(&self) -> &Self::PolicyService {
        &self.policy_service
    }
}
