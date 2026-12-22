approve

Merge condition: the reviewer could not rerun `open_terminal` (the host has had no DRM render node since about 13:05 UTC, see below). Rerun `scripts/run_vm_scenario open_terminal` and `type_in_terminal` once QEMU's egl-headless starts again; merge when both exit 0. My failed run emptied `tests/scenarios/output/open_terminal/`, so the rerun is also needed for the human's `terminal.png`.

follow-up:
1. crates/end_to_end_testing/src/guest_observation.rs:69: `file_or_unsupported` now also answers `process_running:<name>`; the name no longer says what the function does (Names). Rename it, for example `prefixed_property`, or match both prefixes in `observe`.
2. crates/end_to_end_testing/src/guest_processes.rs:21: the entry path becomes a `String` and `is_process_directory` splits it on `/` to get the last part; `entry.file_name()` gives the pid directly and drops the string round trip (KISS).
3. docs/architecture/crates/end_to_end_testing.md:459: `/proc/<pid>/comm` holds at most 15 bytes, so `process_running:<name>` with a longer name is always `false`. Say so on the crate page, or refuse names longer than 15 bytes with a clear message.
4. scripts/run_vm_scenario / scenario_runner: a run that fails before the guest starts (QEMU exit 1) still empties `tests/scenarios/output/<name>/`, so a working capture the human was meant to look at is lost. Clear the directory only once the guest has written results, or write them to a fresh directory.

Review notes:
- Brief: only listed files changed (open_terminal.toml by the test author; guest_observation.rs, the new helper guest_processes.rs, lib.rs `mod` line, crate page by the implementer; plus state files). No `pub` item changed, so the `public-interface` block stays as it is.
- Behaviour: `process_running:foot` really reads `/proc/*/comm` inside the guest (`observe` runs in `scenario_guest`); nothing is stubbed. The scenario does not `launch foot`: foot can only come from the Super+Return shortcut, and `frame_uniform_colour = "mixed"` after `background` shows the window drew. The test author's run before the implementation failed only at `process_running:foot` ("unsupported property"), every other step ok (journal, 12:20 UTC).
- type_in_terminal: the only shared code path that changed is a `process_running:` prefix check placed before the `output_file:` check; `type_in_terminal.toml` uses no `process_running:` property, so its steps go through unchanged code. It passed at the test author's commit (journal, 12:20 UTC).
- Safety: no `unsafe`, `unwrap`, `expect` or indexing; no compositor-thread code touched.

Checks run by the reviewer:
- scripts/check: green (tests 373 s, duplicates 30 s, licences, smoke ok).

scripts/run_vm_scenario open_terminal (QEMU -smp 1, image not rebuilt), 2026-12-22 13:38 UTC:
```
[2026-12-22T13:38:12Z WARN  virtiofsd::limits] Failure when trying to set the limit to 1000000, the hard limit (524288) of open file descriptors is used instead.
[2026-12-22T13:38:12Z INFO  virtiofsd] Waiting for vhost-user socket connection...
[2026-12-22T13:38:12Z WARN  virtiofsd::limits] Failure when trying to set the limit to 1000000, the hard limit (524288) of open file descriptors is used instead.
[2026-12-22T13:38:12Z INFO  virtiofsd] Waiting for vhost-user socket connection...
qemu-system-x86_64: egl: no drm render node available
qemu-system-x86_64: egl: render node init failed
scenario_runner: the virtual machine ended with exit status: 1 before the guest wrote results

exit status: 2
```
This is the host failure the implementer reported (journal, 13:20 UTC), not a scenario result. I did not run `boot_to_background`, `boot_only` or `type_in_terminal`, because they stop at the same QEMU step. The evidence for the acceptance test is the implementer's run at 572a2e54: open_terminal exit 0 with all 13 steps ok, boot_to_background and boot_only exit 0 (journal, 13:20 UTC).
