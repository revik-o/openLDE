# ADR-0006: Rust 1.98.0 and edition 2024, pinned

Date: 2026-12-04 · Status: accepted

## Context
Agents on several machines must build identically; clippy lint behaviour changes between releases.

## Decision
`rust-toolchain.toml` pins 1.98.0 with rustfmt and clippy; the workspace uses edition 2024 and `rust-version = 1.98`. The per-milestone upgrade task may move it.

## Consequences
Reproducible lint results. Updates are deliberate.

## Alternatives
Track stable: lint changes would break the build at random.
