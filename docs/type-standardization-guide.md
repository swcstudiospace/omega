# Omega Type Standardization Guide

## Overview
This document establishes consistent type definitions across all DTO modules in the Omega project to resolve compilation errors and ensure type safety across AI provider integrations.

## Core Type Standards

### ModelId Standard
**Standard Type:** `omega_domain::ModelId`
**Usage:** All internal DTOs should use `ModelId` for model identifiers
**Conversion:** Use `.to_string()` when provider APIs require strings

```rust
// Standard internal representation
pub struct ModelId(String);

// Conversion to provider strings
let model_string = model_id.to_string();
```

### ToolCallId Standard
**Standard Type:** `omega_domain::ToolCallId`
**Usage:** All internal tool call identifiers
**Provider Mapping:** Convert to `String` for provider APIs

```rust
// Internal representation
pub struct ToolCallId(String);

// Provider conversion
impl Display for ToolCallId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
```

### ToolName Standard
**Standard Type:** `omega_domain::ToolName`
**Usage:** All internal tool names
**Provider Mapping:** Convert from/to `String` as needed

```rust
// Internal representation
pub struct ToolName(String);

impl From<String> for ToolName {
    fn from(s: String) -> Self {
        ToolName(s)
    }
}
```

## Provider DTO Standards

### OpenAI DTOs
- **ToolCall:** `id: Option<ToolCallId>`, `r#type: FunctionType`, `function: FunctionCall`
- **Message:** `role: Role`, `content: Option<MessageContent>`, `name: Option<ToolName>`
- **Request:** `model: Option<ModelId>`, `tools: Option<Vec<Tool>>`

### XAI DTOs
- **ToolCall:** `id: String`, `r#type: String`, `function: XaiFunctionCall`
- **Message:** `role: Role`, `content: Option<String>`, `name: Option<String>`
- **Request:** `model: Option<XaiModelId>` (alias for `String`)

### OpenRouter DTOs
- **ToolCall:** Mirrors OpenAI structure
- **Message:** Mirrors OpenAI structure
- **Request:** `model: Option<String>` (provider requirement)

## Conversion Patterns

### ModelId Conversions
```rust
// String to ModelId
impl From<String> for ModelId {
    fn from(s: String) -> Self {
        ModelId(s)
    }
}

// ModelId to String
impl Display for ModelId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
```

### ToolCall Conversions
```rust
// XAI ToolCall to OpenAI ToolCall
impl From<XaiToolCall> for openai::response::ToolCall {
    fn from(xai: XaiToolCall) -> Self {
        ToolCall {
            id: Some(ToolCallId::from(xai.id)),
            r#type: FunctionType::Function,
            function: FunctionCall {
                name: xai.function.name.map(ToolName::from),
                arguments: xai.function.arguments,
            },
        }
    }
}
```

### Message Conversions
```rust
// XAI Message to OpenAI Message
impl From<XaiMessage> for openai::request::Message {
    fn from(xai: XaiMessage) -> Self {
        Message {
            role: xai.role,
            content: xai.content.map(MessageContent::Text),
            name: xai.name.map(ToolName::from),
            tool_calls: xai.tool_calls.map(|tcs| tcs.into_iter().map(Into::into).collect()),
            reasoning_details: xai.reasoning_details,
        }
    }
}
```

## Serialization Standards

### Field Naming
- **Internal DTOs:** Use `snake_case` for all field names
- **Provider APIs:** Apply `#[serde(rename_all = "camelCase")]` only where required by provider
- **Enum Variants:** Use `PascalCase` with explicit serde renaming when needed

### Serde Attributes
```rust
// Standard internal struct
#[derive(Serialize, Deserialize)]
pub struct StandardMessage {
    pub role: Role,
    pub content: Option<String>,
    pub name: Option<ToolName>,
}

// Provider-specific with camelCase
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XaiMessage {
    pub role: Role,
    pub content: Option<String>,
    pub search_query: Option<String>,
}
```

## Error Handling Standards

### Conversion Errors
```rust
pub enum ConversionError {
    InvalidModelId(String),
    InvalidToolCallId(String),
    InvalidToolName(String),
}

impl std::fmt::Display for ConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConversionError::InvalidModelId(s) => write!(f, "Invalid model ID: {}", s),
            ConversionError::InvalidToolCallId(s) => write!(f, "Invalid tool call ID: {}", s),
            ConversionError::InvalidToolName(s) => write!(f, "Invalid tool name: {}", s),
        }
    }
}
```

## Implementation Checklist

### Phase 1: Core Type Definitions
- [ ] Implement `Display` for `ToolCallId`
- [ ] Implement `From<String>` for `ModelId`, `ToolCallId`, `ToolName`
- [ ] Add `Default` trait for required types

### Phase 2: Provider Conversions
- [ ] Fix XAI ToolCall to OpenAI ToolCall conversion
- [ ] Fix OpenRouter Request model field conversion
- [ ] Implement missing `From` traits for all provider types

### Phase 3: Field Standardization
- [ ] Standardize field naming across all DTOs
- [ ] Apply consistent serde attributes
- [ ] Update all dependent code

### Phase 4: Validation
- [ ] Run `cargo check` with no errors
- [ ] Run `cargo clippy` with no warnings
- [ ] Pass all integration tests
- [ ] Update documentation

## Migration Strategy

1. **Start with core types** in `omega_domain`
2. **Update provider DTOs** one at a time
3. **Implement conversions** with comprehensive tests
4. **Validate with compilation** at each step
5. **Document breaking changes** for team awareness

## Testing Requirements

### Unit Tests
- Test all `From` trait implementations
- Test edge cases (None values, empty strings)
- Test round-trip conversions

### Integration Tests
- Test end-to-end provider conversions
- Test serialization/deserialization
- Test error handling paths

## Code Quality Standards

- All conversions must be **lossless** where possible
- Use **explicit conversions** over implicit ones
- Maintain **type safety** at domain boundaries
- Document **conversion semantics** in code comments
- Handle **error cases** gracefully with proper error types