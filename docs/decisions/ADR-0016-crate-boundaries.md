# ADR-0016: Crate dependency graph

Date: 2026-12-04 · Status: accepted; amended by ADR-0034 (session → portal_backend) and Q-0090 A (end_to_end_testing → theme, 2026-12-22)

## Context
The plan enforces crate boundaries, for example `shell_interface` may use `theme` but never `system_services`.

## Decision
Allowed edges, in `tools/code_style_check/allowed_dependencies.toml`: `window_management`, `input`, `application_launch`, `system_services` and `end_to_end_testing` use `configuration`; `shell_interface` uses `theme`, `configuration`, `window_management`, `application_launch`; `compositor` uses those plus `input` and `shell_interface`; `session` uses everything except `portal_backend` and `end_to_end_testing`; `portal_backend` uses `theme` and `configuration`. `session` translates `system_services` events into `shell_interface` view models.

## Consequences
Service and UI code never depend on each other; the session crate grows the translation layer.

## Alternatives
A shared models crate: one more crate the plan does not have; reconsider if the translation layer grows large.
