# ADR-0008: jscpd and cargo-dupes detect duplicates

Date: 2026-12-04 · Status: accepted

## Context
The plan names jscpd plus an AST detector, cargo-dupes or similarity-rs.

## Decision
`scripts/check_duplicates` runs jscpd 4.3.0 (Rust, 50 tokens, any clone fails) over `crates` and `tools`, and cargo-dupes 0.2.1 `check` with no exact or near groups allowed, units of 4+ lines, tests excluded. similarity-rs is not used.

## Consequences
Tiny accessors and visitor methods are below the threshold; real copies fail. The cargo-dupes ignore file, if ever created, must be protected.

## Alternatives
similarity-rs: no failing exit mode.
