# ADR-0002: GPL-3.0-only with REUSE.toml, design exports under a separate licence reference

Date: 2026-12-04 · Status: accepted; the app-refs licence is superseded by ADR-0017

## Context
The plan fixes GPL-3.0-only and forbids licence header comments. `app-refs/` holds the owner's design exports, which show third-party logos.

## Decision
All files are GPL-3.0-only through `REUSE.toml` (`reuse lint` in `scripts/check`). `app-refs/**` uses `LicenseRef-openLDE-design-references` with precedence `override` until the owner decides its licence (QUESTIONS.md). `cargo-deny` allows only GPL-3.0-compatible licences.

## Consequences
Code from niri (GPL-3.0-or-later) and cosmic-comp (GPL-3.0-only) can be reused with credit in `REUSE.toml`. Apache-2.0 dependencies are fine with GPL-3.0 but would not be with GPL-2.0.

## Alternatives
Licence the design exports as GPL: not the agent's decision, and the exports contain trademarks.
