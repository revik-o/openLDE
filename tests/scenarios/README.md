# End-to-end scenarios

One TOML file per scenario, run inside the QEMU virtual machine with
`scripts/run_vm_scenario <name>`. The file format and the step vocabulary are defined in the
`write-failing-test` skill (`.agents/skills/write-failing-test/SKILL.md`); the QA workflow is in
the `vm-scenario` skill. Frames and logs go to `tests/scenarios/output/`, which git ignores.

The first scenarios arrive with the milestone 1 virtual machine tasks: `boot_only`,
`boot_to_background`, `type_in_terminal` and `open_terminal` (see `docs/roadmap/tasks.json`).
