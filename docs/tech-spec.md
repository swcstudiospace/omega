# Omega - Technical Specification

**Author:** BMad
**Date:** 2025-11-11
**Project Level:** 0
**Change Type:** Rebrand and Licensing Update
**Development Context:** Brownfield

---

## Context

### Available Documents

- tool-guidelines.md: Guidelines for Claude tool descriptions in the project.
- technical/: Empty directory for technical documentation.

### Project Stack

Rust Cargo workspace using Tokio for async runtime (version 1.47.1 with full features), Reqwest for HTTP (0.12.22 with JSON, Rustls-TLS), Serde for serialization (1.0.217 with derive), Clap for CLI parsing (4.5.42 with derive), Handlebars for templating (6.2.0 with rust-embed), Tree-sitter for code parsing (0.25.1 with language grammars for Rust, Python, etc.), RMCP for AI model context protocol integration.

### Existing Codebase Structure

19 internal crates under crates/: omega_api, omega_app, omega_ci, omega_display, omega_domain, omega_fs, omega_infra, omega_inte, omega_json_repair, omega_main, omega_main_neo, omega_services, omega_snaps, omega_spinner, omega_stream, omega_template, omega_tool_macros, omega_tracker, omega_walker. Root Cargo.toml defines workspace members and shared dependencies.

---

## The Change

### Problem Statement

The project was originally branded as 'Forge' under Apache 2.0 license, which does not align with current requirements for 'Omega' branding and AGPL-3.0 copyleft licensing to ensure open-source compliance and propagation.

### Proposed Solution

Perform case-sensitive rebrand from 'Forge'/'forge_' to 'Omega'/'omega_' across files, directories, code, and documentation. Update LICENSE to full AGPL-3.0 text with 2025 copyright for Omega Labs Pty Ltd / Spectrum Web Co LLC. Integrate BMAD framework for agent-based development workflows.

### Scope

**In Scope:**

- Rename crates directories and internal references.
- String replacements in code, docs, configs.
- License file overwrite and SPDX headers in .rs files.
- Update Cargo.toml license and paths.
- BMAD config updates (project_name: omega).

**Out of Scope:**

- Functional code changes or new features.
- External dependency updates.
- Deployment or runtime modifications.

---

## Implementation Details

### Source Tree Changes

- crates/forge_* -> crates/omega_* (19 crates renamed via git mv).
- String replaces: 'Forge' -> 'Omega', 'forge_' -> 'omega_' in .rs, .md, .yaml, .toml.
- LICENSE overwritten.
- Cargo.toml: paths updated to omega_*, license = "AGPL-3.0".
- .bmad/bmm/config.yaml: project_name = omega.
- Add // SPDX-License-Identifier: AGPL-3.0-or-later to .rs files without it.

### Technical Approach

Use git mv for directory/file renames to preserve history. Bulk string replacement with sed on .rs/.md/.yaml/.toml files. Write full AGPL text to LICENSE via curl or direct content. Verify with cargo check/test.

### Existing Patterns to Follow

Follow Rust module/import conventions (mod omega_services; pub use ...). Maintain Cargo workspace structure. Use existing templating in omega_template for any MD generation. BMAD patterns: YAML configs, MD instructions, XML workflows in .bmad/.

### Integration Points

- Cargo.toml workspace dependencies updated.
- BMAD workflows reference omega project_name.
- No runtime impacts; rebrand is structural.

---

## Development Context

### Relevant Existing Code

- Root Cargo.toml: Workspace definition and deps.
- LICENSE: Previous Apache 2.0.
- crates/omega_main/src/main.rs: CLI entrypoint, update binary name if needed.
- .bmad/bmm/config.yaml: Project config.

### Dependencies

**Framework/Libraries:**

No new; existing Tokio, Reqwest, Serde, Clap, etc.

**Internal Modules:**

All omega_* crates integrated via path = "crates/omega_*".

### Configuration Changes

- Cargo.toml: license = "AGPL-3.0".
- .bmad/bmm/config.yaml: project_name: omega.
- README.md: Title and content to Omega.

### Existing Conventions (Brownfield)

- Rust idioms: async fn with Tokio, error handling with anyhow/thiserror.
- Licensing: Add SPDX headers matching AGPL.
- Docs: MD format with sections, no emojis unless existing.
- Git: Branch rebrand-omega, commit changes.

### Test Framework & Standards

Cargo test for unit/integration (omega_inte crate). Use insta for snapshots. Clippy for linting. No specific test for rebrand; verify via cargo check and grep -r 'Forge'.

---

## Implementation Stack

N/A - Configuration change, no new stack.

---

## Technical Details

Rebrand preserves all functionality; AGPL ensures license propagation. BMAD setup uses existing .bmad structure for workflows/agents.

---

## Development Setup

Standard Cargo: rustup toolchain install stable, cargo build.

---

## Implementation Guide

### Setup Steps

1. git checkout -b rebrand-omega.
2. Backup current state.

### Implementation Steps

1. Fetch AGPL-3.0 text and write to LICENSE with custom copyright.
2. git mv crates/forge_* to omega_*.
3. Update Cargo.toml paths and add license.
4. sed -i 's/Forge/Omega/g; s/forge_/omega_/g' **/*.{rs,md,yaml,toml}.
5. Add SPDX headers to .rs files.
6. Update .bmad configs to omega.
7. cargo check to verify.

### Testing Strategy

Run cargo test (units/integrations). grep -r 'Forge' to ensure no remnants. cargo clippy for style.

### Acceptance Criteria

AC #1: All crates directories named omega_* (ls crates/ | grep omega).
AC #2: LICENSE contains AGPL-3.0 full text and 2025 copyright.
AC #3: Cargo.toml has license = "AGPL-3.0" and omega_* paths.
AC #4: No 'Forge' or 'forge_' strings in codebase (grep -r Forge | wc -l == 0).
AC #5: All .rs files have SPDX header or existing license comment.
AC #6: cargo check passes without errors.
AC #7: BMAD config project_name: omega.
AC #8: README.md title reflects Omega.

---

## Developer Resources

### File Paths Reference

- /home/ubuntu/src/repos/forge/Cargo.toml
- /home/ubuntu/src/repos/forge/LICENSE
- /home/ubuntu/src/repos/forge/crates/omega_* (all)
- /home/ubuntu/src/repos/forge/.bmad/bmm/config.yaml
- /home/ubuntu/src/repos/forge/README.md

### Key Code Locations

- Cargo.toml: [workspace] members and dependencies.
- LICENSE: Full license text.
- .bmad/bmm/config.yaml: project_name.

### Testing Locations

- crates/omega_inte/src/: Integration tests.
- crates/omega_ci/src/: CI-related tests.
- Run: cargo test.

### Documentation to Update

- README.md: Rebrand mentions.
- tool-guidelines.md: Update if Forge refs.
- Add AGPL notice in docs.

---

## UX/UI Considerations

N/A - Backend CLI rebrand; no UI changes.

---

## Testing Approach

Manual verification post-changes: cargo build --release succeeds, binary runs as 'omega'.

---

## Deployment Strategy

### Deployment Steps

1. Merge rebrand-omega to main.
2. cargo publish if crates.
3. Update git remote if needed.

### Rollback Plan

git checkout main; git branch -D rebrand-omega.

### Monitoring

No changes; existing tracing-subscriber.
