---
name: vm-scenario
description: QA tester skill. Writing and running end-to-end scenarios in the QEMU virtual machine and comparing screenshots with app-refs.
---

# Virtual machine scenarios

## Running

```bash
scripts/run_vm_scenario <name>
```

The script boots the QEMU image with the virtual GPU, starts openLDE, creates a virtual
touchpad and keyboard through uinput and plays the steps of `tests/scenarios/<name>.toml`.
Frames are captured through the DE's own `ext-image-copy-capture` protocol into
`tests/scenarios/output/<name>/`.

## Writing

The format is in the `write-failing-test` skill. One behaviour per scenario. Every scenario
runs in light and dark unless it says otherwise.

## Comparing with app-refs

1. Open the captured frame and the matching canvas in `app-refs/`.
2. Compare layout and alignment, spacing and sizes, colours in both themes, text content and
   weight, icons, and hover, pressed and selected states.
3. Check that the action did something real: the volume changed, the app launched, the window
   moved. Read the system state the scenario reports, not just the picture.
4. Report each difference with both image paths and a one-line description.
