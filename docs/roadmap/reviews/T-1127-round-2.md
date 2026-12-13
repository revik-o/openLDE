approve

follow-up:
1. tools/install_developer_session:212: when the first `sudo install` fails because the password
   was refused, the `sudo -n rm` in `finally` prints `sudo: a password is required` before the
   script's own error; with `timestamp_timeout=0` it also cannot remove a staged `.openlde.new`
   left by a failure between the two `install` calls. Sending its stderr to `DEVNULL` removes the
   noise; the leftover needs no fix unless it is seen.
2. tools/install_developer_session:195: `install_with_sudo` now runs `cargo metadata` for its
   scratch directory, so `--binary <file>` into a root-owned prefix needs a working `cargo` even
   though nothing is built. Falling back to `REPOSITORY_ROOT / "target"` when `--binary` is given,
   or `tempfile.TemporaryDirectory()` without `dir=`, avoids it.
3. README.md:66: `(**openLDE (development)**). It refuses` ends the line early; the paragraph
   should be rewrapped to the width of the lines around it.

Checked: `scripts/check` green (run by the reviewer on 2026-12-13 at cae1a65, smoke included).
The implementer's work since round 1 is in cae1a65; the tests are unchanged since round 1 and all
five in `developer_install.rs` run and pass. Round 1 items:
1. `escape_string_value` and `quote_exec_argument` replace the two copied escape chains; the long
   lines are wrapped.
2. `render_desktop_entry` matches whole `Exec=` and `TryExec=` lines, so key order no longer
   matters. Run by hand: the default prefix reproduces `data/openlde.desktop` byte for byte;
   `/opt/a b`, `/opt/100%`, a backslash, `"` with `$`, a single quote and a prefix that itself
   contains `/usr/local/bin/openlde` all give a specification-conformant `Exec` and a plain,
   string-escaped `TryExec`.
3. The `--binary` help text no longer names `target/release`; the `sudo` scratch directory is
   under the directory `cargo metadata` reports (see follow-up 2).
4. `finally` uses `sudo -n`, so a refused password no longer prompts a second time (see
   follow-up 1).
5. README wording is rewrapped and uses `'`.
6. The brief and `docs/roadmap/tasks.json:10646` name `execute_path_with_a_space_is_quoted`, which
   matches the test.
Only files the brief lists, the state files and the round-1 review changed; the script's options
are unchanged.
