Task: T-2004 Configuration file: TOML in the XDG config directory with defaults and validation
Branch: task/T-2004-configuration-file-toml-in
Step: review round 2, changes required (docs/roadmap/reviews/T-2004-round-2.md)
Last green commit: 6e71323
Next action: test author adds a regression test for a duplicated section header whose keys must still load; then the implementer fixes item 1 of round 2: crates/configuration/src/configuration_parser.rs:60 drops a whole section when its header line has a syntax error ("duplicate key"); only settings on a line with a syntax error keep their default. Merge still waits for the M1 gate (Q-0030) and a Codex audit (Q-0028).
Blockers: none
Updated: 2026-12-06 21:43 UTC by reviewer (claude-opus-5-5)
