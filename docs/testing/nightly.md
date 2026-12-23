# Nightly run

`scripts/nightly` runs every scenario in `tests/scenarios/` in the QEMU virtual machine, reads the
performance probe's numbers from each run's session log and writes one report. It boots the
virtual machine, so it is not part of `scripts/check`; the agent machine runs it overnight.

## Running it

```text
scripts/nightly [--date YYYY-MM-DD] [--scenarios DIRECTORY] [--only NAME ...]
```

The date defaults to today in UTC, the directory to `tests/scenarios`, and the scenarios to every
`*.toml` file there in name order. `--only` limits the run to the named scenarios.

The script builds once with `scripts/run_vm_scenario --build-only`, then runs each scenario one
after another through `scripts/run_vm_scenario <name> --scenarios <directory>`. QEMU keeps
`-smp 1`; the script adds no `taskset` or `nice`. The virtual machine needs the active seat
session of the calling user: with another user's session active, QEMU reports that no render node
is available and every scenario ends with exit status 2.

The `m1_demo` scenario is the story of the demo video in `docs/testing/demos/M1.md`; the nightly run keeps it honest, and `scripts/make_demo_video` remakes the video from it.

| Exit status | Meaning |
| --- | --- |
| 0 | Every scenario exited 0 |
| 1 | At least one scenario failed (a step or expectation did not hold) |
| 2 | At least one scenario hit an infrastructure failure and none failed |

## What it writes

Everything lives in `target/nightly/<date>/`, which git ignores. A run with another
`--scenarios` directory writes to `target/nightly/custom/<date>-<time>/` (UTC) instead, so it never
replaces the day's report and never becomes the baseline of a later default run. Each run starts
every scenario folder empty, and copies the scenario's output directory only when the run reached
a verdict (exit status 0 or 1). A run that ended before the guest reported (exit status 2) never
gets the output directory, which still holds the last good run's frames; it gets `runner.log` and
`partial/`, a copy of `<output>.partial/` where the guest wrote this run's logs. The script
removes `<output>.partial/` before each scenario, so a folder left by an earlier hung run never
reaches the report, and it copies the folder only when it holds at least one file: `partial/` is
absent when the guest wrote nothing, for example when QEMU failed before the guest started, and
then `runner.log` is the only evidence.

| Path | Holds |
| --- | --- |
| `report.md` | The report, described below; the script prints it too |
| `metrics.json` | One entry per scenario: name, exit status, duration in seconds, probe numbers |
| `<scenario>/runner.log` | The runner's output: one `ok`, `FAILED` or `not run` line per step |
| `<scenario>/` | A copy of the scenario's output directory: frames, `openlde.log`, `results.toml` (exit status 0 or 1 only) |
| `<scenario>/partial/` | The guest's files of a run that ended with exit status 2, such as `openlde.log` (exit status 2 only) |

## The report

It starts with the date, the commit (`-dirty` appended when the tree is not clean), the QEMU
version and the host kernel. When every scenario ended without a verdict, one line says so at the
top. Then:

- a table of scenarios with result (`passed`, `failed` or `infrastructure failure`), exit status
  and duration;
- for every scenario that did not pass, the `FAILED` and `not run` step lines from `runner.log`,
  and, when the scenario has a `partial/` folder, a line pointing at it;
- the probe numbers of every run that started `openlde`: time to first frame, frame-time median,
  95th, 99th percentile and longest, resident and peak memory. They come from the three info
  lines `PerformanceProbe::report` writes to `openlde.log`. Scenarios that did not start
  `openlde` are listed as having none.

Each probe number carries its change against the most recent earlier date under `target/nightly/`
that has a `metrics.json`. A number more than 10 % worse is marked `WORSE`. A regression is only
marked, never failed, in M1: one run per scenario is too noisy to gate on. T-1067 decides the
budgets.
