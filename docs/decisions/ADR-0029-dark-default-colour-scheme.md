# ADR-0029: Dark is the default colour scheme

Date: 2026-12-09 · Status: accepted

## Context
Every surface has light and dark tokens, but the compositor draws title bars with the light
scheme (`crates/compositor/src/window_registry.rs`, `TITLE_BAR_SCHEME`). On 2026-12-09 the human
asked for dark as the default theme.

## Decision
Without a user setting, openLDE uses `ColourScheme::Dark`: title bars now, and the shell
surfaces, the settings portal's `color-scheme` answer and the configuration file's default as
they arrive. One constant, `ColourScheme::DEFAULT` in the theme crate, names it; nothing else
hard-codes a scheme. Tests that compare pixels keep naming the scheme they render.

## Consequences
The light tokens stay complete and tested; switching the scheme from the configuration file
(T-2004) or the settings app later needs no other change. M2 branches waiting for the M1 gate
(T-2001, T-2004) take the default from `ColourScheme::DEFAULT` when they merge.

## Alternatives
Follow a light default and let users switch: not what was asked.
