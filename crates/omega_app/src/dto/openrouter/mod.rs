// SPDX-License-Identifier: AGPL-3.0-or-later

pub mod model;
pub mod request;
pub mod response;
pub mod config;

pub use model::*;
pub use request::*;
pub use response::*;

// Unified compatibility: OpenRouter is OpenAI-compatible, so direct mapping with extras
use crate::dto::openai::request::Request as OpenaiRequest;
use crate::dto::openai::response::Response as OpenaiResponse;

// For now, OpenRouterRequest can derive from OpenAI with routing extensions
// Impl will be in submods; here provide router entry

/// Routes to OpenRouter by prefixing models and adding headers in API calls (future integration).
pub fn route_to_openrouter(mut req: OpenaiRequest, fallback_models: Option<Vec<String>>) -> OpenaiRequest {
    // Prefix models with provider if not already (e.g., xai/grok-beta)
    if let Some(model) = req.model.as_mut() {
        let model_str = model.to_string();
        if !model_str.contains('/') {
            req.model = Some(format!("openrouter/{}", model_str).into()); // Or specific provider prefix
        }
    }
    
    // Add fallback in future stream or params
    // req.extra_headers = some OpenRouter headers like HTTP-Referer
    
    if let Some(_fallbacks) = fallback_models {
        // Could add to a custom field, but for compat, log or ignore for now
    }
    
    req
}

// Note: From implementation moved to request.rs to avoid conflicts

// Similar for response, but reverse for unified handling
// Note: Implementation moved to response.rs to avoid conflicts