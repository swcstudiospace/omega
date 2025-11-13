// SPDX-License-Identifier: AGPL-3.0-or-later

pub mod citations;
pub mod model;
pub mod request;
pub mod response;
pub mod search_tools;

pub use citations::*;
pub use model::*;
pub use request::*;
pub use response::*;
pub use search_tools::*;

pub type XaiModelId = String;

// Basic compatibility impl (to be expanded with full field mapping)
impl From<request::XaiRequest> for crate::dto::openai::request::Request {
    fn from(xai_req: request::XaiRequest) -> Self {
        // Map common fields: messages, model (convert XaiModelId to ModelId), tools (include search_tools if empty), etc.
        // Effort maps to reasoning config; stream_options include citations.
        // Placeholder: use default and override known fields.
        let mut req = Self::default();
        if let Some(messages) = xai_req.messages {
            req.messages = Some(messages.into_iter().map(|m| m.into()).collect());
        }
        if let Some(model) = xai_req.model {
            req.model = Some(crate::domain::ModelId::new(model));
        }
        req.tools = xai_req
            .tools
            .or_else(|| Some(search_tools::default_xai_tools()));
        req.stream_options = xai_req.stream_options.map(|so| so.into());
        // Add more mappings as submodules are implemented
        req
    }
}

impl From<crate::dto::openai::request::Request> for request::XaiRequest {
    fn from(openai_req: crate::dto::openai::request::Request) -> Self {
        // Reverse mapping for bidirectional compat
        todo!("Implement reverse From for OpenAI to XAI Request")
    }
}

use crate::dto::xai::model::XaiProvider;

/// Routes an XaiRequest to an OpenAI-compatible request, adjusting for provider.
/// For ViaOpenRouter, prefixes model with 'xai/' and may adjust other fields in future.
pub fn route_request(mut req: request::XaiRequest, provider: XaiProvider) -> crate::dto::openai::request::Request {
    let mut mapped: crate::dto::openai::request::Request = req.clone().into();

    if let Some(model_id) = mapped.model.as_mut() {
        let model_str = model_id.to_string();
        match provider {
            XaiProvider::ViaOpenRouter => {
                if let Some(xai_model) = model_str.strip_prefix("xai/") {
                    *model_id = crate::domain::ModelId::new(xai_model);
                } else {
                    *model_id = crate::domain::ModelId::new(format!("xai/{}", model_str));
                }
            }
            XaiProvider::Pure => {
                // No change, assume direct xAI model id
            }
        }
    }

    // Future: Adjust tools or stream options based on provider
    // e.g., if ViaOpenRouter, add routing headers in actual API call

    mapped
}

/// Convenience function to get default model for provider.
pub fn default_model_for_provider(provider: XaiProvider) -> Option<XaiModelId> {
    match provider {
        XaiProvider::Pure => Some(request::GROK4_FAST_REASONING.to_string()),
        XaiProvider::ViaOpenRouter => Some(format!("xai/{}", request::GROK4_FAST_REASONING)),
    }
}
