Task: T-2004 Configuration file: TOML in the XDG config directory with defaults and validation
Branch: task/T-2004-configuration-file-toml-in
Step: 2 of 4, failing tests written; implementer next
Last green commit: see git log, "T-2004: failing tests"
Next action: scripts/run_role implementer T-2004; run scripts/test configuration_file -- --include-ignored; the stubs in crates/configuration/src/configuration.rs return defaults, and DockSettings derives Default (auto_hide false) but ADR-0022 needs true
Blockers: none
Updated: 2026-12-06 UTC by test_author (claude-sonnet-5-5)
