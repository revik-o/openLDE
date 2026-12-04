# ADR-0017: Design exports are CC-BY-SA-4.0

Date: 2026-12-04 · Status: accepted · Supersedes the app-refs part of ADR-0002

## Context
ADR-0002 left the licence of `app-refs/` open behind a placeholder licence reference. The human
chose CC-BY-SA-4.0 in Q-0004.

## Decision
`REUSE.toml` declares `app-refs/**` as `CC-BY-SA-4.0` with precedence `override`; the licence
text is `LICENSES/CC-BY-SA-4.0.txt`. Third-party logos and application icons that appear in the
canvases (Telegram, browsers and others) stay their owners' trademarks and are not covered.
Code generated from the design tokens is part of the program and stays GPL-3.0-only.

## Consequences
Others may reuse the openLDE look with credit and under the same licence. Snapshot tests may
compare against the exports; packaged builds never ship third-party logos from `app-refs/`.

## Alternatives
GPL-3.0-only for the designs: a poor fit for images. All rights reserved: blocks reuse.
