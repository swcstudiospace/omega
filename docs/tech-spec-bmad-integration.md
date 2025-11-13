# Omega - BMAD-METHOD Integration Technical Specification

**Author:** iFlow CLI
**Date:** 2025-11-11
**Project Level:** 0
**Change Type:** Framework Integration
**Development Context:** Brownfield

---

## Context

### Available Documents

- Existing .bmad/ structure with bmm, cis, core modules.
- BMAD-METHOD README: Node.js based AI agent framework, but conceptual patterns applicable to Rust.
- Project Stack: Rust workspace with async Tokio, Reqwest, Serde, Clap.

### Existing Codebase Structure

19 omega_* crates. .bmad/ already contains YAML/MD for agents/workflows.

---

## The Change

### Problem Statement

Current BMAD setup is basic; need extensive integration of BMAD-METHOD patterns for major upgrades, including advanced knowledge engineering features from WEB3.ARL Labs (e.g., semantic knowledge graphs, ontology management for AI agents, decentralized knowledge bases).

### Proposed Solution

Adopt BMAD-METHOD's modular agent/workflow structure: Enhance .bmad/ with full BMM (agile dev agents), BMB (builder), CIS (creative). Integrate WEB3.ARL features: Add crates for knowledge engineering (e.g., RDF/OWL parsing, semantic search via tree-sitter extensions, blockchain-anchored knowledge via reqwest to IPFS/Arweave).

### Scope

**In Scope:**
- Expand .bmad/ with missing workflows/agents from BMAD-METHOD.
- Add omega_knowledge crate for WEB3.ARL: Semantic parsing, graph DB (petgraph), decentralized storage hooks.
- Update Cargo.toml to include new deps (petgraph, rdf-rs if available).
- Generate stories for integration via dev-story workflow.

**Out of Scope:**
- Full Node.js BMAD-CORE port (conceptual adoption only).
- Production blockchain integration (prototype hooks).

---

## Implementation Details

### Source Tree Changes

- .bmad/bmm/: Add workflows from BMAD-METHOD (e.g., prd, architecture, dev-story).
- crates/omega_knowledge/: New crate for WEB3.ARL features.
- Cargo.toml: Add petgraph = "0.6", update workspace members.
- templates/: Update to omega- patterns.

### Technical Approach

Use existing .bmad YAML/MD/XML patterns. For knowledge eng: Extend omega_walker/tree-sitter for semantic analysis. Add async functions for IPFS queries via reqwest.

### Existing Patterns to Follow

Follow BMAD-METHOD: Agents as MD personas, workflows as YAML with steps/tags. Rust: Mod omega_knowledge; integrate with omega_services.

### Integration Points

- omega_app: Load BMAD agents via omega_template (handlebars for MD).
- omega_services: Add knowledge graph builder using petgraph::Graph.
- .bmad/core/tasks/: Add validate-workflow.xml for new features.

---

## Development Context

### Relevant Existing Code

- .bmad/bmm/config.yaml: Extend with WEB3.ARL vars.
- crates/omega_template: For rendering agent prompts.
- crates/omega_walker: Extend for semantic walking.

### Dependencies

**New:**
- petgraph = "0.6.5" for graphs.
- ipfs-api = "0.2" for decentralized storage (if avail).

**Internal:** omega_knowledge = { path = "crates/omega_knowledge" }

### Configuration Changes

- .bmad/bmm/config.yaml: Add knowledge_base_path, web3arl_enabled: true.

### Existing Conventions

- Async patterns with Tokio.
- Serde for YAML/MD parsing in workflows.
- Tests: Add unit for graph building in omega_inte.

### Test Framework & Standards

cargo test with insta snapshots. Verify semantic parse on sample code.

---

## Implementation Stack

New: petgraph for in-memory graphs, reqwest for WEB3 queries.

---

## Technical Details

BMAD integration: Copy/adapt MD/YAML from cloned repo to .bmad/. WEB3.ARL: Prototype knowledge ingestion (code to RDF), query via SPARQL-like in Rust.

---

## Development Setup

cargo new crates/omega_knowledge --lib

---

## Implementation Guide

### Setup Steps

1. cargo new crates/omega_knowledge.
2. Add to Cargo.toml workspace.

### Implementation Steps

1. Copy BMAD-METHOD workflows to .bmad/bmm/workflows/.
2. Implement omega_knowledge::SemanticGraph with petgraph.
3. Add WEB3.ARL hooks: async fetch_ipfs_knowledge().
4. Update dev-story to use new knowledge features.
5. cargo check/test.

### Testing Strategy

Unit: Graph build from code AST. Integration: Workflow execution with knowledge injection.

### Acceptance Criteria

AC #1: .bmad/ has 20+ workflows from BMM.
AC #2: omega_knowledge crate compiles, basic graph test passes.
AC #3: No Forge remnants (grep=0). All references updated to Omega.
AC #4: cargo test passes.
AC #5: Sample WEB3 query succeeds (mock IPFS).

---

## Developer Resources

### File Paths Reference

- /home/ubuntu/src/repos/omega/.bmad/bmm/workflows/
- /home/ubuntu/src/repos/omega/crates/omega_knowledge
- Cloned BMAD-METHOD as reference.

### Key Code Locations

- omega_knowledge/src/lib.rs: Graph builder.
- .bmad/core/tasks/workflow.xml: Enhanced validation.

### Testing Locations

- crates/omega_knowledge/tests/
- Run: cargo test --package omega_knowledge

### Documentation to Update

- README.md: Add BMAD/WEB3.ARL section.
- docs/tech-spec-bmad-integration.md: This doc.

---

## UX/UI Considerations

CLI: New 'omega knowledge init' command via clap.

---

## Testing Approach

cargo test --lib omega_knowledge. Manual: Run dev-story with knowledge feature.

---

## Deployment Strategy

### Deployment Steps

1. Merge integration branch.
2. cargo build --release.

### Rollback Plan

Remove omega_knowledge, revert .bmad/ adds.

### Monitoring

Add tracing for knowledge queries.