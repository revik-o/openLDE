# Milestone performance runs

Each milestone ends with one performance run, written to `docs/testing/performance/<milestone>.md`
(for example [M1.md](M1.md)), so that later milestones can be compared with earlier ones. This
page is how the run is made; repeat it the same way.

## What is measured

The budgets come from `docs/plan.md`: the "Performance budgets" row (startup to first frame,
frame time per scenario, memory after startup, time from input event to presented frame; a
regression above 10 % fails) and "first frame under 300 ms after login".

Every number comes from the three info lines the performance probe writes to `openlde.log` when
`openlde` ends on SIGTERM (`PerformanceProbe::report`, crate `session`):

| Line | Fields |
| --- | --- |
| `time to first frame` | `first_frame_milliseconds` |
| `frame times` | `median_milliseconds`, `ninety_fifth_milliseconds`, `ninety_ninth_milliseconds`, `longest_milliseconds` |
| `memory use` | `resident_kibibytes`, `peak_kibibytes` |

`open_terminal` also logs `window shown … open_milliseconds`, the time from a window's first
commit to the frame that presents it. Input-to-frame latency has no probe line until T-2054 and
T-3026 add one.

## Before the run

1. Ask the human for the full laptop; nothing else may build or test during the run.
2. `df -h /`: the run needs a few hundred megabytes under `target/performance/<milestone>/`
   plus a debug build.
3. The virtual machine needs the human's seat session to be active. If QEMU reports that no DRM
   render node is available, another user holds the seat: stop and say so.
4. Build once: `scripts/run_vm_scenario --build-only`.

## Virtual machine runs

Run `scripts/run_vm_scenario boot_to_background` and `scripts/run_vm_scenario open_terminal`
in batches of ten. After each run copy `tests/scenarios/output/<scenario>/` (and
`<scenario>.partial/` if a run ended without a verdict) to
`target/performance/<milestone>/vm/<scenario>/run-NN/`, together with the runner's output as
`runner.log`. Clear both output folders before each run so a run never reads an earlier one's
log. QEMU keeps `-smp 1`; add no `taskset` or `nice`.

Until `scripts/nightly` can repeat a scenario (proposed in M1.md), M1 used a small driver in
`target/performance/M1/run_vm_batch.py` that does exactly this loop; a driver under `target/` is
scratch and not committed.

## Nested runs

Start `scripts/run_nested` from the human's session, once per run, with
`XDG_STATE_HOME=target/performance/<milestone>/nested/run-NN/state` so each run's log lands in
its own folder (`state/openlde/logs/session-*.log`). Wait for the `WAYLAND_DISPLAY=` line on
standard output, let it run three seconds, then send SIGTERM; the probe lines are written on the
way out. Check that every run exits 0 and that its log holds a `time to first frame` line.

## Convergence

Compute the median of each number per batch of ten. Keep adding batches until three batches in
a row have medians within 10 % of each other; if they never do, say so in the report. Report the
median, best and worst over all runs, the batch medians and worst values, and which batches
converged.

## The report

The milestone page records:

- the commit, the date, the build profile, the host CPU, kernel and GPU driver (`glxinfo -B` or
  `/sys/class/drm/card*/device`), the QEMU version, and that the human allowed the full laptop;
- that virtual machine numbers describe virtio-gpu through `egl-headless`, not the laptop's DRM
  path, whose numbers come from the milestone's manual checklist;
- per budget: met, missed, or not measurable yet, with the task that will measure it;
- for each number, its source file under `target/`;
- for each miss, a proposed task (title, crate, what to measure first); the run itself tunes
  nothing.

Raw logs stay under `target/performance/<milestone>/`, which git ignores.
