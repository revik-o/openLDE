# ADR-0001: The project is called openLDE

Date: 2026-12-04 · Status: accepted; amended by ADR-0034 (the portal backend runs inside openlde)

## Context
The plan uses `linux-de` as a working name and lets the agent rename it in milestone 0. The repository is `openLDE` ("Open Linux DE"). Two workspace crates would clash with crates.io names (`input` is the libinput binding).

## Decision
The project is openLDE. Workspace packages are named `openlde_<directory>`, the directories keep the plan's names (`crates/session`, `crates/compositor`, ...). The session binary is `openlde`; the portal backend binary is `xdg-desktop-portal-openlde`, the name `xdg-desktop-portal` expects for a backend.

## Consequences
Imports read `use openlde_theme::...`; no clash with `input`, `theme` or `session` on crates.io. Documents written before this record still say linux-de.

## Alternatives
Keep `linux-de`: does not match the repository. Unprefixed package names: clash with `input`.
