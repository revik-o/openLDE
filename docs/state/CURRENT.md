Task: T-2004 Configuration file: TOML in the XDG config directory with defaults and validation
Branch: task/T-2004-configuration-file-toml-in
Step: 3 of 4, implemented; reviewer next
Last green commit: ddd40b0 "T-2004: read the TOML configuration file with line-numbered problems"
Next action: the lead removes the `#[ignore = "T-2004..."]` attributes from crates/configuration/tests/configuration_file.rs (implementers may not edit tests), then queues the reviewer. `scripts/test configuration_file` filters the tests out while they are ignored; `cargo test -p openlde_configuration --test configuration_file -- --include-ignored` shows 3 passed.
Blockers: none
Updated: 2026-12-06 UTC by implementer (claude-sonnet-5-5)
