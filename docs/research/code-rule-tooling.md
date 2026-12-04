# Tools that enforce the code rules

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Do the clippy lints and tools the plan names exist and behave as the rules need?

## Answer
Yes, with three adjustments: `min_ident_chars` flags names up to and including the threshold,
so the threshold is 2, not 3; similarity-rs has no failing exit mode, so cargo-dupes is the AST
detector; and REUSE is now at specification 3.3.

## Evidence (verified on this workspace)
- Clippy 1.98.0 accepts every key in `clippy.toml`; unknown keys would fail the run.
- A probe file triggered `absolute_paths`, `wildcard_imports`, `too_many_arguments` (4/3),
  `min_ident_chars`, `unwrap_used`, `indexing_slicing` and `needless_range_loop` as errors.
- `min-ident-chars-threshold = 3` flagged `run`, `key` and `row` as "(3 <= 3)"; 2 flags only
  one and two letter names outside the allowed list.
- ra-ap-rustc_lexer 0.186.0: `tokenize(input, FrontmatterAllowed::No)` yields `LineComment` and
  `BlockComment` tokens; `strip_shebang` handles `#!` lines.
- jscpd 4.3.0 through `npx` scanned 32 files and found 0 clones; `--exitCode 1` fails on any.
- cargo-dupes 0.2.1 `check --max-exact 0 --max-near 0 --min-lines 4 --exclude-tests` caught 18
  near-identical visitor methods and one duplicated helper in our own code; both were fixed.
- similarity-rs 0.5.0 reports pairs, but no option makes the run fail.
- reuse 6.3.0 in `.tools/venv`: "compliant with version 3.3 of the REUSE Specification".
- cargo-deny 0.20.2: licences, bans and sources pass.

## Rules no linter covers, implemented in tools/code_style_check
No comments, abbreviation denylist, module paths, 300-line files, one public type per file,
builders for structs with 3+ fields, the crate dependency graph, crate pages with
`public-interface` blocks, the lint-table lock and `#` comments in scripts. 18 integration
tests cover them.

## Risks and unknowns
- Paths inside macro bodies are checked only when the body parses as expressions.
- `public-interface` lists every `pub` item, including items in private modules.

## Recommendation
Keep the set; tune limits only through a decision record the human approves.
