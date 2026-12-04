# ADR-0007: The code rules are enforced by clippy and tools/code_style_check

Date: 2026-12-04 · Status: accepted

## Context
The plan turns each code rule into a check that fails the build. Some rules need semantics no linter has. See research/code-rule-tooling.md.

## Decision
Clippy runs the workspace lint table with pedantic as errors and the limits in `clippy.toml` (names longer than 2 characters, 40 lines, complexity 10, nesting 4, 3 parameters). `tools/code_style_check` adds: no comments (lexer), abbreviation denylist (`naming.toml`, names dictated by implemented traits are exempt), no module paths (primitive types are not modules), 300-line files, one public type per file, `bon::Builder` for structs with 3+ fields, the crate dependency graph, `public-interface` blocks in crate pages, `#` comments in scripts, and a lock that keeps `[workspace.lints]` equal to `required_lints.toml`. Rule files are protected.

## Consequences
Changing a rule means editing protected files, which needs the human's approval. The `public-interface` block replaces a git-diff based check: a changed `pub` signature fails until the page changes in the same commit.

## Alternatives
A git-diff check for pub signatures: needs a base revision and breaks on rebases.
