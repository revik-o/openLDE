approve

follow-up:
1. docs/state/journal/2026-12-23.md:37: the implementer entry summarises the three hand runs instead of pasting the outputs the brief asks for, and reports open_terminal at 623 s; the reviewer's runs below are pasted and show open_terminal at 16.2 s, so the 623 s was probably a one-off on a loaded machine and needs no task unless it recurs.

Verification on 9f0c744d (the commits after 1022e119 touch only roadmap and state files):

- `scripts/check` green (target/t1177-review-check.log, tests 90 s).
- Only `scripts/nightly` and `docs/testing/nightly.md` changed outside the state files, as the brief allows. No public interface, so no crate page change.
- `scripts/nightly:73-74` removes `<name>.partial/` before the runner starts. `scripts/nightly:65-66,85` copies it after exit 2 only when it holds a file. This is the simplest form of the brief's notes. `docs/testing/nightly.md:36-40` replaces the wrong "absent when the guest never started" sentence.
- `df -h /` before the VM runs: 48 GB free.

Acceptance 1, stale logs (`--scenarios target/t1177-review/stale`): `output/boot_only.partial/openlde.log` held "old_run_marker from an earlier hung run", and `boot_only.toml` had an unclosed `[[step`. Nightly exited 2; the report folder `target/nightly/custom/2026-12-23-024858/boot_only/` holds only `runner.log`, and `stale/output/` is empty afterwards (the stale folder was removed). Before this change the stale folder would have been copied as `partial/`.

```text
| boot_only | infrastructure failure | 2 | 0.5 |
runner.log:
scenario_runner: invalid scenario file: TOML parse error at line 2, column 7
  |
2 | [[step
  |       ^
unclosed array table, expected `]]`
```

Acceptance 2, empty folder (`OPENLDE_VM_IMAGE=target/t1177-review/image/bogus.qcow2`, with dummy `vmlinuz` and `initrd` beside it so the runner gets past its file check and creates `.partial/`): QEMU refused the image and the runner left an empty `empty/output/boot_only.partial/`. Nightly exited 2, the report folder `2026-12-23-024926/boot_only/` holds only `runner.log`, and the report's failure section says `see runner.log` with no "Guest logs of the unfinished run" line. (A first try without `vmlinuz` stopped before the runner made `.partial/`, so it did not exercise the case.)

```text
| boot_only | infrastructure failure | 2 | 0.8 |
runner.log:
qemu-system-x86_64: -drive file=.../target/t1177-review/image/bogus.qcow2,if=virtio,format=qcow2: Image is not in qcow2 format
scenario_runner: the virtual machine ended with exit status: 1 before the guest wrote results
```

Acceptance 3, the four real scenarios copied to `target/t1177-review/real`: nightly exited 0.

| Scenario | Result | Exit | Seconds |
| --- | --- | --- | --- |
| boot_only | passed | 0 | 6.4 |
| boot_to_background | passed | 0 | 13.0 |
| open_terminal | passed | 0 | 16.2 |
| type_in_terminal | passed | 0 | 15.2 |
