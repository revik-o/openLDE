# ADR-0013: Tests live where the guards can recognise them

Date: 2026-12-04 · Status: accepted

## Context
Implementers may not edit tests, so tests must be identifiable by path.

## Decision
Tests live in `crates/<crate>/tests/`, in `src/**/tests.rs` modules declared with `#[cfg(test)] mod tests;`, and in `tests/scenarios/`. Inline test modules in production files are not used.

## Consequences
Hooks and the guard use three path patterns. Production files stay shorter.

## Alternatives
Inline `mod tests {}`: invisible to path-based guards.
