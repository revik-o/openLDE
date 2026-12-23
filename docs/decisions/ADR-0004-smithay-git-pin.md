# ADR-0004: Pin Smithay to a git revision of master

Date: 2026-12-04 · Status: accepted

## Context
Smithay 0.7.0 (2025-06-24) lacks `ext-image-copy-capture`, needed for screenshots, screen sharing and test frames. niri pins Smithay by git. See research/smithay.md.

## Decision
M1 adds `smithay = { git = "https://github.com/Smithay/smithay.git", rev = "57e69728632a5bff49a1f278d5fc1559e847e57e" }` and allows that source in `deny.toml`. Each milestone has one upgrade task that moves the revision with a full test run.

## Consequences
Newer protocols are available; upgrades need care because master has no semver promise.

## Alternatives
crates.io 0.7.0: missing capture protocol. Unpinned git branch: unreproducible builds.

## Pin moved
2026-12-23 (T-1066, M1): `57e69728632a5bff49a1f278d5fc1559e847e57e` → `907cdaa774f9d7d62a2767a4de98bd4c6780df12`.
