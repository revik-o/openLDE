# ADR-0009: The Google vendor runs through the Antigravity CLI

Date: 2026-12-04 · Status: accepted

## Context
The plan names Gemini CLI. This machine has the Antigravity CLI (`agy`), which serves Gemini 4 models, reads `AGENTS.md`, `.agents/skills/` and `.agents/hooks.json` natively; Gemini CLI is not installed. See research/agent-tools.md.

## Decision
`roles.toml` candidates use `agy:<model>`. `scripts/sync_agent_adapters` writes `.agents/hooks.json` for agy and keeps `.gemini/settings.json` with the AGENTS.md context file in case Gemini CLI is installed later. One hook script, `.agents/hooks/run_hook <vendor> <event>`, serves all tools.

## Consequences
The Google vendor needs no adapter folder of its own. agy has no pre-compaction hook.

## Alternatives
Install Gemini CLI: possible later; the adapter is ready.
