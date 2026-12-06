Task: T-2004 Configuration file: TOML in the XDG config directory with defaults and validation
Branch: task/T-2004-configuration-file-toml-in
Step: failing test written for review round 2 (duplicated_section_keeps_the_keys_of_both_copies, ignored)
Last green commit: bc8497f
Next action: implementer fixes item 1 of round 2 (docs/roadmap/reviews/T-2004-round-2.md): crates/configuration/src/configuration_parser.rs:60 drops a whole section when its header line has a syntax error ("duplicate key"); only settings on a line with a syntax error keep their default. Run scripts/test duplicated_section -- --ignored until green; the lead removes the ignore attribute. Merge still waits for the M1 gate (Q-0030) and a Codex audit (Q-0028).
Blockers: none
Updated: 2026-12-06 21:50 UTC by test_author (claude-sonnet-5-5)
