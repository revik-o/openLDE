approve

follow-up:
1. tools/install_developer_session:119 and :125 break DRY: the same four-step string-value escape chain (`\\`, `\n`, `\t`, `\r`) appears twice in `render_desktop_entry`; an `escape_string_value(text)` helper and an `quote_exec_argument(path)` helper would make the function readable. Lines 119, 125, 187 and 188 are also far longer than the rest of the script.
2. tools/install_developer_session:126: `template.replace("Exec=/usr/local/bin/openlde", ..., 1)` also matches inside `TryExec=/usr/local/bin/openlde`; it is correct only because `data/openlde.desktop` lists `Exec` before `TryExec`. Matching whole lines (`line.startswith("Exec=")`) removes the dependence on key order.
3. tools/install_developer_session:50: the `--binary` help text still says "instead of building target/release/openlde", and `install_with_sudo` (:179) still creates its scratch directory in `<repository>/target` rather than the directory cargo reports.
4. tools/install_developer_session:191: the `finally` runs `sudo rm` even when `sudo install` failed because the password was refused, so the user is asked for the password a second time before the script exits.
5. README.md:65: the reworded line runs past the paragraph's wrap width and uses a typographic apostrophe (`Cargo’s`) where the rest of the README uses `'`.
6. Brief acceptance test 2 and `docs/roadmap/tasks.json:10646` still name `exec_path_with_a_space_is_quoted`; the test is `execute_path_with_a_space_is_quoted` because of the full-names rule (Q-0063 item 1). The lead should rename it in both files.

Checked: `scripts/check` green (run by the reviewer on 2026-12-13 at b2165ba, smoke included);
`cargo test -p openlde_end_to_end_testing --test developer_install` runs all five tests, none
ignored, all pass. The three T-1064 tests were moved unchanged; only their helpers moved to
`tests/developer_install_support/mod.rs` (test author, kept under the 300-line limit). Both new
tests failed against the T-1064 script: its dry run printed no build path and its entry was
unquoted. Brief items:
- Target directory: `release_binary_path` reads `target_directory` from
  `cargo metadata --format-version 1 --no-deps`, both after the build and in `--dry-run`; the
  test sets `build.target-dir` in a temporary `CARGO_HOME`, removes `CARGO_TARGET_DIR`, and
  asserts that nothing is built.
- Quoting: `render_desktop_entry` was run by hand for `/opt/a b`, `/opt/100%`, a backslash, a
  double quote with `$`, and a single quote. Every `Exec` follows the Desktop Entry
  specification: `%` doubled; the argument quoted when it holds a reserved character; `"`, `` ` ``,
  `$` and `\` escaped inside quotes; then the string-level backslash escape. The default prefix
  leaves the template byte for byte. `TryExec` holds the plain path, string-escaped. That matches
  "as the specification says", since `TryExec` is a `string`, and Q-0063 item 2.
- Install order: on the `sudo` path both files go to `.<name>.new` before any rename. The entry
  is renamed first, then the binary, so a failure never leaves a new binary with an old entry.
  The staged files are removed on every exit.
Only files the brief lists changed, apart from the test author's support module and the state
files. The script's options are unchanged.
