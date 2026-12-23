# End-to-end scenarios

One TOML file per scenario, run inside the QEMU virtual machine with
`scripts/run_vm_scenario <name>`. The file format and the step vocabulary are defined in the
`write-failing-test` skill (`.agents/skills/write-failing-test/SKILL.md`); the QA workflow is in
the `vm-scenario` skill. Frames and logs go to `tests/scenarios/output/`, which git ignores.
The runner and the guest agent are described on the crate page
`docs/architecture/crates/end_to_end_testing.md`, section "Scenario files and the virtual machine
runner".

## How a run works

`scripts/run_vm_scenario <name>` builds `openlde` and `scenario_guest`, then `scenario_runner`
stages them beside a copy of the scenario, boots the test image with QEMU (`-smp 1`) and shares the
build and the output directory with the guest through two `virtiofsd` daemons. The `tester` session
on `tty1` starts `scenario_guest`, which performs the steps in order and writes `results.toml`
(through a `.partial` file and a rename) and one PNG per `capture`. The host prints one line per
step: `ok`, `FAILED` with the expected and the actual value, or `not run`. Exit status 0 means every
step passed, 1 that a step or expectation failed, 2 that the machine ended or timed out without
results.

## Step vocabulary

| Action | Keys |
| --- | --- |
| `launch` | `application` |
| `wait` | `duration_milliseconds` |
| `capture` | `name`, optional `expect_reference` (parsed, not yet compared) |
| `signal` | `application`, `signal` (`TERM`, `INT`, `HUP`, `KILL`, `USR1`, `USR2`) |
| `expect` | `property`, `equals`, optional `within_milliseconds` (the guest observes again every 100 ms until the value matches or the deadline passes; absent means one observation) |

Properties of `expect`: `guest_device_exists`, `active_session_user`, `active_session_seat`,
`frame_size` (`WIDTHxHEIGHT`), `frame_uniform_colour` (`#rrggbb`, or `background` for the desktop
background of the scenario's `theme`, `light` or `dark`), `process_exit_code` and `console_active`.

## The declared output size

`output` is the size of the frame the capture returns, not the size QEMU announces. The compositor
lights the largest mode the connector lists (ADR-0043) at an automatic scale, and the guest's
virtio-gpu always lists 5120x2160 as its largest mode, so every scenario declares
`output = { width = 2560, height = 1080, scale = 2.0 }` and `frame_size = "2560x1080"`.

## Scenarios

`boot_only` checks the booted guest. `boot_to_background` starts `openlde`, expects the output lit
with the background colour and a clean exit on SIGTERM. `type_in_terminal` types into
`foot` through the virtual keyboard (T-1060); `open_terminal` opens the terminal with Super+Return
(T-1061). `m1_demo` is the story of M1 for the demo video: the desktop, Super+Return, text typed into the terminal and a clean exit, with a `capture` after each visible change; `scripts/make_demo_video` turns those captures into a slideshow video.

`scripts/nightly` runs every scenario here one after another and writes `target/nightly/<date>/report.md`; see `docs/testing/nightly.md`.
