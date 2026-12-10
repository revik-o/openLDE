approve

follow-up:
1. crates/compositor/tests/cursor_support/mod.rs:110 and crates/end_to_end_testing/tests/runtime_directory.rs:27 both run the current test binary again and read a `<announcement><path>` line from its stdout; DRY says one helper in `end_to_end_testing` (for example `announced_path_of_another_process(test name, announcement, environment)`) should serve both. jscpd does not flag it because the two copies differ in their arguments.
2. crates/compositor/tests/cursor_support/mod.rs:86: the cursor child process runs without `--nocapture`, so its announcement only arrives because `writeln!(stdout(), ...)` bypasses libtest's output capture; `runtime_directory.rs:33` passes `--nocapture`. Changing the announcement to `println!` would hide it and fail acceptance test 1 with "got None". The shared helper of follow-up 1 would settle this in one place.
