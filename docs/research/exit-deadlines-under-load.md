# Exit and window-map deadlines under load

Date: 2026-12-10 · Author: implementer (claude-sonnet-5-5) · Task: T-1111

## Question
How long do `openlde --headless` and the nested session take to exit after SIGTERM, and how long
does a test client wait for a window to map, when the machine is idle and when it is loaded?

## Answer
Idle, everything is under 100 ms. Two concurrent `scripts/test` runs do not change that: once
built, a suite mostly sleeps and takes about 32 s. The load that reproduces the slow runs is two
loops that each rebuild from clean and then test. Under it the nested session took up to 1.62 s
to exit and a window up to 1.79 s to map, close to the old 2 s bounds. Twice those maxima,
rounded up to whole seconds, is 4 s: the value of `EXIT_DEADLINE` and `OPEN_WINDOW_DEADLINE`.

## Evidence
Times in milliseconds, as median / 99th percentile / maximum. Machine: 14 cores, 15 GiB RAM.

| Wait (test) | Idle | Two suites | Clean builds, batch 1 | Clean builds, batch 2 |
| --- | --- | --- | --- | --- |
| Headless exit (`headless_when_requested`), 50 runs | 10 / 20 / 20 | 10 / 20 / 20 | 10 / 24 / 24 | 10 / 78 / 78 |
| Nested exit (`nested_session_quits_cleanly_with_a_window_open`), 50 runs | 20 / 41 / 41 | 30 / 50 / 50 | 30 / 1616 / 1616 | 40 / 1432 / 1432 |
| Window map, nested session test, 50 runs | 40 / 96 / 96 | 40 / 78 / 78 | 44 / 1785 / 1785 | 50 / 592 / 592 |
| Window map, three `clipboard.rs` tests, 300 windows | 4 / 5 / 5 | 3 / 5 / 5 | 4 / 45 / 156 | 4 / 78 / 79 |

Load average during the measured runs: idle 4 to 16 (still falling after a build), two suites 7
to 30, clean builds 35 to 80. The failed merges of 2026-12-09 and 2026-12-10 saw 35 to 74.

Method:
- Each time was logged from inside `wait_for_exit` (SIGTERM to exit, polled every 10 ms) and
  `TestClient::open_window` (call to confirmed buffer commit) by temporary code that is not
  committed. The deadlines were raised to 60 s meanwhile, so no sample is cut off.
- A script ran the test binaries of `target/debug` one after another, 50 times, while the load
  came from other processes: none; `scripts/test` looping in `target` and in `target/b`; or
  `cargo clean` and `scripts/test` looping in `target/b` and in `target/c`.

### Runs in a row with the 4 s deadlines

| Test | Two suites | Clean builds, load 49 to 103 |
| --- | --- | --- |
| `headless_when_requested` | 50 of 50 | 50 of 50 |
| `nested_session_quits_cleanly_with_a_window_open` | 50 of 50 | 50 of 50 |
| `clipboard.rs`, three tests | 50 of 50 | 50 of 50 |
| `hung_publisher_still_leaves_the_withdrawal_time_to_finish` | 50 of 50 | 49 of 50 |

The last test also failed once in 50 runs of clean-build batch 2 (not in batch 1). The drop took
1.00 to 1.03 s, inside its 1150 ms bound, but the 100 ms withdrawal had not written its file in
the 200 ms the guard leaves it. No test deadline controls this: see Q-0049. These runs had the
publisher wait at 800 ms.

### Runs in a row with the publisher wait at 600 ms
Q-0049 A lowered `PUBLISHER_WAIT_LIMIT` to 600 ms, so the withdrawal has about 400 ms. Three
batches of 50 runs under two clean build-and-test loops, done twice. The machine was far more
loaded than above: load average up to 334, and in the second run 10 to 15 GiB of swap in use.

| Test, passed of 50 per batch | First run | Second run |
| --- | --- | --- |
| `headless_when_requested` | 50, 50, 50 | 50, 50, 50 |
| `nested_session_quits_cleanly_with_a_window_open` | 49, 49, 49 | 49, 49, 50 |
| `clipboard.rs`, three tests | 50, 50, 50 | 50, 50, 50 |
| `hung_publisher_still_leaves_the_withdrawal_time_to_finish` | 49, 49, 50 | 49, 50, 50 |

`scripts/check` also ran during part of batch 1 of the first run. The second run had no third
build.

- Each withdrawal failure was a drop of 1.00 to 1.01 s: the 100 ms withdrawal did not finish in
  its 400 ms. The 600 ms wait is therefore not enough under this load. No run with 800 ms was
  made under the same load, so what the change gained is not measured.
- Each nested session failure was `NoAnnouncement`: the session did not print its socket name
  within `ANNOUNCEMENT_TIMEOUT` (20 s, `nested_session.rs`). That wait is not one of the
  deadlines T-1111 names, and its time was not measured. See Q-0050.

### "map two windows" is not always a timeout
At the time of T-1111, `Applications::open` reported every error as "map two windows"; since
T-1115 it returns the error that stopped it, and each test process has its own runtime
directory. Two copies of the `clipboard.rs`
binary run at once from one target directory share their runtime directories under
`target/tmp`: 35 of 60 such runs failed with that message, one after 0.33 s. This happened once
during the measurements, when the measuring script and a suite used `target` together. Separate
worktrees have separate target directories, so this does not explain failures between them.

## Repeating the measurement (T-1115)
`tools/measure_test_deadlines` (in `tools/` by Q-0052 B) runs the four
tests of the table above, three batches of 50 runs (`--batches`, `--runs`), while two loops clean, build and run the whole suite with 7 jobs each. The
loops use `target/b` and `target/c` and the measured tests `target/m`, so nothing shares
`target/tmp` with `scripts/check`. The names are one letter long because a longer path pushes the
test sockets in a worktree past the 107-byte limit of a Unix socket address. It prints the load
average, the swap growth and the passes of each batch, keeps the output of failed runs and of the
loops in `target/measure/`, and cleans the loop directories when it ends. It reports passes, not
the time of each wait. A smoke run on 2026-12-10 (one batch of one run) passed 4 of 4; no full
run has been made with this script.

## Risks and unknowns
- The slow runs are rare (the tail of 100 runs), so the true maximum under load is likely higher
  than 1.8 s. The failed merges show that it has been above 2 s.
- `COMMIT_DEADLINE`, `OPEN_POPUP_DEADLINE` and `RELEASE_DEADLINE` were not measured. They bound
  the same kind of wait for the compositor and take the open-window value.
- The compositor tests kept their own 2 s waits, outside the scope of T-1111. T-1115 moved them to
  the shared deadlines.
- The cursor tests still write their fixture theme under `target/tmp/cursor-themes`, one path for
  all processes, so two copies of `cursor.rs` run at once rewrite each other's files (T-1115,
  from reading the code; no failure was observed).

- A machine that swaps is slower than the load the 4 s were taken from. Neither 4 s deadline ran
  out in the 600 ms runs, but other waits did.

## Recommendation
Keep 4 s for both deadlines.

## Lead's repeat without swap (2026-12-10, Q-0050 A)
The round 2 batches ran at load averages up to 334 with 10 to 15 GiB of swap in use: two clean
builds at 14 jobs each overflow this machine's 15 GiB. The lead repeated the three batches with
the same script and each build loop limited to 7 jobs (`CARGO_BUILD_JOBS=7`), nothing else
running, after the 600 ms publisher wait was in (f33b958):

| Batch | Load average during the batch | Swap growth | Runs | Failed test binaries |
| --- | --- | --- | --- | --- |
| 1 | 12 to 42 | +0.5 GiB | 50 | 0 |
| 2 | 42 to 63 | +0.3 GiB | 50 | 0 |
| 3 | 34 to 70 | -0.2 GiB | 50 | 0 |

Each run executed `headless_when_requested`, `nested_session_quits_cleanly_with_a_window_open`,
the three `clipboard.rs` tests and `hung_publisher_still_leaves_the_withdrawal_time_to_finish`:
150 of 150 under the load of the failed merges (35 to 74). The build loops compiled during the first batches and had moved on to
their test suites by the end of batch 3 (their logs, last written 07:04); both are loads of the
failed merges. The reviewer repeated the method in round 3: 50 of 50 at load 9 to 66 and 50 of
50 at load 31 to 77.
Per-wait times were not logged this time (the round 1 instrumentation is gone), so the deadline
values stay those of round 1. The swapping load of round 2 is outside what openLDE's tests are
meant to survive; `nested_session`'s 20 s announcement wait is not changed.

