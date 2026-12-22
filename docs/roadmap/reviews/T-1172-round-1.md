approve

follow-up:
1. scripts/nightly:74: on exit status 2 the scenario folder keeps only `runner.log`; the
   runner's `<output>.partial/` (guest logs written before the failure) is not copied, so the
   nightly report loses the diagnosis the brief's Notes keep for it. Copying it as
   `<scenario>/partial/` would keep the evidence without mixing it with a verdict.

## Evidence (reviewer, claude-opus-5-5, 2026-12-22)

`scripts/check`: format, style, clippy, tests (102 s), guards, roadmap, adapters, duplicates,
licences, dependencies, smoke all ok; `scripts/check: green`.

Acceptance 1, `scripts/nightly` (exit 0):

```text
| boot_only | passed | 0 | 86.7 |
| boot_to_background | passed | 0 | 202.6 |
| open_terminal | passed | 0 | 245.0 |
| type_in_terminal | passed | 0 | 19.3 |
```

`grep -rl UTF-8 target/nightly/2026-12-22/ tests/scenarios/output/` found nothing (exit 1).
`open_terminal` launches no foot; `type_in_terminal/foot.log` (903 bytes, foot ran, typed
`uinput`) holds only protocol warnings, no "not a UTF-8 locale".

Acceptance 3: `scripts/nightly --scenarios target/review_T-1172_scenarios` (a copy of
`boot_only.toml`) exit 0, wrote `target/nightly/custom/2026-12-22-183331/` and left
`target/nightly/2026-12-22/boot_only/` untouched. A `stale_marker` file was then planted in
`target/nightly/2026-12-22/boot_only/`; `scripts/nightly --only boot_only` exit 0 and the folder
afterwards held only `results.toml runner.log scenario_guest.log`. Both default runs reported
"no earlier nightly run to compare" although two custom runs existed; `previous_metrics` globs
`*/metrics.json`, which cannot reach `custom/<date>-<time>/metrics.json`.

Acceptance 2 (not rerun, the brief asks the reviewer for 1 and 3; the sandbox refused an
`OPENLDE_VM_IMAGE=` prefix): by reading, `ScenarioRunner::run` calls `publish_output` only after
`boot` returned a report, so an exit-2 path returns through `?` before `<output>/` is removed;
the implementer's journal entry shows `background.png` unchanged after a broken-image run.

Acceptance 4 by reading: `guest_processes.rs` returns
`Error::other("name longer than 15 bytes cannot match /proc/<pid>/comm")` for a name over 15
bytes, and `prefixed_property` turns the error into `ExpectedValue::Text`, so the step reports
that text instead of `false`.

Notes: `file_or_unsupported` is renamed `prefixed_property`; the pid now comes from
`entry.file_name()`; the image sets `LANG=C.UTF-8` in `/etc/default/locale` and the tester's
`.bash_profile`; the crate page and `docs/testing/nightly.md` describe the new behaviour; no
public item changed. Only files the brief lists changed, besides the state files.
