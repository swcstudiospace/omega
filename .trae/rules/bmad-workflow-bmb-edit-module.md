# edit-module Workflow Rule

This rule defines the edit-module workflow.

## Workflow Description

Edit existing BMAD modules (structure, agents, workflows, documentation) while following all best practices

## Workflow Definition

# Edit Module - Module Editor Configuration
name: "edit-module"
description: "Edit existing BMAD modules (structure, agents, workflows, documentation) while following all best practices"
author: "BMad"

# Critical variables load from config_source
config_source: "{project-root}/.pap/bmb/config.yaml"
communication_language: "{config_source}:communication_language"
user_name: "{config_source}:user_name"

# Required Data Files - Critical for understanding module conventions
module_structure_guide: "{project-root}/.pap/bmb/workflows/create-module/module-structure.md"

# Related workflow editors
agent_editor: "{project-root}/.pap/bmb/workflows/edit-agent/workflow.yaml"
workflow_editor: "{project-root}/.pap/bmb/workflows/edit-workflow/workflow.yaml"

# Optional docs that can be used to understand the target module
recommended_inputs:
  - target_module: "Path to the module directory to edit"
  - bmm_module: "{project-root}/.pap/bmm/"
  - bmb_module: "{project-root}/.pap/bmb/"
  - cis_module: "{project-root}/.pap/cis/"
  - existing_agents: "{project-root}/.pap/*/agents/"
  - existing_workflows: "{project-root}/.pap/*/workflows/"

# Module path and component files
installed_path: "{project-root}/.pap/bmb/workflows/edit-module"
template: false # This is an action workflow - no template needed
instructions: "{installed_path}/instructions.md"
validation: "{installed_path}/checklist.md"

standalone: true

# Web bundle configuration

## Usage

Reference this workflow with `@workflow-edit-module` to execute the guided workflow.

## Module

Part of the BMAD BMB module.
