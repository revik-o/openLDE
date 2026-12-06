approve

Reviewed by Claude Opus 5.5 under Q-0028 B; the Codex audit after 2026-12-11 still applies.
`scripts/check` green at bd1510a. Round 1 follow-ups 3, 4, 5 and 8 are fixed as asked
(`desktop_entry.rs:59`, `desktop_entry.rs:88`, `file_uri.rs:4`, the rename to `field_codes.rs`),
and the crate page describes the new behaviour. Follow-up 7 is covered by
`country_beats_modifier_in_localized_name`. All seven tests in `desktop_entries.rs` pass with
`-- --include-ignored`. Before the fix, `icon()` returned `Some("")` and `command_line` returned
`Ok([])`, so the two new tests check the change itself. The `public-interface` block matches
`--print-interface application_launch`.

follow-up:
1. crates/application_launch/tests/desktop_entries.rs:108 and :124: `empty_icon_is_no_icon` and `execute_without_words_is_missing_execute` still carry `#[ignore = "T-2015: failing until implemented"]`, so `scripts/check` does not run them. They pass now. The lead or test author removes both attributes before the squash merge; until then, nothing guards follow-ups 3 and 4 against a regression.
2. crates/application_launch/src/field_codes.rs:52: round 1 follow-up 6 is still open (the `after_percent` scanner here and the two in `value_text.rs`). The implementer skipped it on purpose; the lead files it as a task.
3. crates/application_launch/src/file_uri.rs:6: `to_string_lossy()` turns the bytes of a non-UTF-8 file name into U+FFFD before percent-encoding, so `%u`/`%U` produce a URI for a file that does not exist. This happens when a user opens a file with a Latin-1 name, say from an old archive, through an entry that uses `%u`. Encode the raw `OsStr` bytes (`OsStrExt::as_bytes`) instead. `%f` has the same loss through `Vec<String>`, which the brief's interface fixes; T-4002 can decide whether the launcher needs `OsString` words.
4. crates/application_launch/src/desktop_entry.rs:88: an `Exec=""` (only a quoted empty word) passes the new check as `Ok([""])`, which gives a launcher an empty program name. No real desktop file writes this, so it does not block. Returning `MissingExecute` when the first word is empty would cover it together with follow-up 4 of round 1.
