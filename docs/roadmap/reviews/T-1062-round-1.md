approve

Reviewer: claude-opus-5-5, 2026-12-22, diff `main...3e3660b3`.

`scripts/check` green at 3e3660b3 (tests 495 s, adapters ok).

Acceptance test 1, second case, rerun by the reviewer: a copy of `boot_to_background.toml`
with `frame_size` equal to `"1x1"` in `target/review/scenarios/`, run as
`scripts/nightly --date 2026-12-23 --scenarios target/review/scenarios` (a later date so the
implementer's 2026-12-22 report stays and the change column is exercised; the output was moved
to `target/review/nightly-1x1/` afterwards). QEMU found the render node. Exit status 1. Report:

```text
# Nightly run 2026-12-23

- Date: 2026-12-23
- Commit: 3e3660b3
- QEMU: QEMU emulator version 10.0.13 (Debian 1:10.0.13+ds-0+deb13u1)
- Kernel: 6.12.122+deb13-amd64

## Scenarios

| Scenario | Result | Exit | Seconds |
| --- | --- | --- | --- |
| boot_to_background | failed | 1 | 22.8 |

## Failures

### boot_to_background (failed)

FAILED   expect frame_size: expected "1x1", actual "2560x1080"

## Probe numbers

Milliseconds and kibibytes; change against 2026-12-22; WORSE means more than 10 % worse.

| Scenario | Number | Value | Change |
| --- | --- | --- | --- |
| boot_to_background | first_frame_milliseconds | 1599.80 | -9.4 % |
| boot_to_background | median_milliseconds | 148.46 | +0.6 % |
| boot_to_background | ninety_fifth_milliseconds | 3075.76 | +5.6 % |
| boot_to_background | ninety_ninth_milliseconds | 3075.76 | +5.6 % |
| boot_to_background | longest_milliseconds | 3075.76 | +5.6 % |
| boot_to_background | resident_kibibytes | 122204.00 | -0.9 % |
| boot_to_background | peak_kibibytes | 154960.00 | -0.5 % |
```

The first case was not rerun. The implementer's `target/nightly/2026-12-22/report.md` lists all
four scenarios as passed, with durations, probe numbers for the three that start `openlde`,
and `boot_only` listed as having none. Its commit reads `369e65fd-dirty`, so it came from the
tree before the lead's adapter and README commits. Those commits do not touch `scripts/nightly`.

Checked against the brief: the field names parsed match the three `info!` lines in
`crates/session/src/performance_probe.rs` and `frame_percentiles.rs`; every probe number is
lower-is-better, so `> 10 %` means worse; exit statuses 0, 1 and 2 follow the public interface;
there is one build before the first scenario, then `run_vm_scenario` per scenario (its own
`cargo build` is then a no-op); `--scenarios` and `--build-only` on `run_vm_scenario` are the
small option the brief allows; there is no `taskset` or `nice`, and the script has no comments.

follow-up:
1. scripts/nightly:62: `run_one` never empties `target/nightly/<date>/<name>/`. On a second run
   on the same date where the runner leaves an empty output directory (exit 2, no render node),
   the report shows the earlier run's `openlde.log` probe numbers next to an infrastructure
   failure, and `metrics.json` stores them as the next baseline.
2. scripts/nightly:220: a run with `--scenarios <other directory>` and the default date writes
   to the same `target/nightly/<date>/` as the real nightly run. That replaces the day's report
   and becomes the baseline for the next comparison, which is what acceptance test 1's second
   case does when it is run on the same day as the first. A separate output directory, or no
   `metrics.json` for runs with a non-default `--scenarios`, would keep the baseline clean.
