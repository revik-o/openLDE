# ADR-0011: The agent harness is written in Python 3, the product in Rust

Date: 2026-12-04 · Status: accepted

## Context
Hooks run on every tool call and must start fast; `run_role` parses TOML and JSON and drives subprocesses.

## Decision
Hooks, `run_role`, `guard_role_result`, `sync_agent_adapters`, `check_agent_tools` and `test_guards` are Python 3 scripts using only the standard library; `scripts/check` and the small helpers are bash. Scripts have no `#` comments, which `code_style_check` enforces.

## Consequences
No compile step for the harness; Python 3.11+ is required.

## Alternatives
Rust binaries: slower to change, and a broken build would also break the guards.
