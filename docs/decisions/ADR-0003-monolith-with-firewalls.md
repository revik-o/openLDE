# ADR-0003: One process with three firewalls

Date: 2026-12-04 · Status: accepted; amended by ADR-0054 (`unsafe_code` is `deny`, one module may use it)

## Context
The plan chooses a monolith for speed and simplicity and names the risk: a crash ends every app.

## Decision
The compositor thread runs calloop and never waits. D-Bus, disk and network work runs on a tokio runtime, one supervised task per service. Shell UI layout and painting run inside `catch_unwind`; Smithay state never does. `unsafe_code = "forbid"` for the workspace. The release profile keeps `panic = "unwind"`, enforced by the lint-table rule.

## Consequences
Service panics restart one task; widget panics reset one widget; compositor panics still end the session, which the M8 crash-loop guard and safe mode handle.

## Alternatives
Separate shell process: slower and more complex, which the plan rejected.
