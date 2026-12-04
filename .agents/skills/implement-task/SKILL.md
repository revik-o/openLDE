---
name: implement-task
description: Implementer skill. The change-and-check loop, builder and chain style examples, and how to report a blocked task.
---

# Implement a task

## Loop

1. Run the failing tests named in the brief. They start ignored with the task id, so run
   them with `scripts/test <test_name> -- --include-ignored`.
2. Make the smallest change that moves one test to green.
3. Run `scripts/check`. Fix whatever it reports; never weaken a rule to pass it.
4. Commit the green step: `<id>: <what changed>`. Rewrite the baton.
5. Repeat until every acceptance test passes with `-- --include-ignored`. Leave the
   `ignore` attributes alone: tests are not yours to edit, the lead removes them. At most
   three failed attempts at one step, then
   report `blocked: <failing output> <what you tried>` and stop.

## Builder style

```rust
use bon::Builder;

#[derive(Builder)]
pub struct DockLayout {
    icon_size: u32,
    spacing: u32,
    edge_margin: u32,
}

let layout = DockLayout::builder().icon_size(32).spacing(8).edge_margin(12).build();
```

## Chain style

```rust
let running: Vec<DockItem> = windows
    .iter()
    .filter(|window| window.is_mapped())
    .map(DockItem::from_window)
    .collect();
```

Events are a subscription followed by operators:

```rust
let volume_changes = audio_service
    .subscribe()
    .filter_map(AudioEvent::volume)
    .map(VolumePopup::show);
```

## Imports instead of paths

```rust
use std::collections::HashMap;
use std::fmt::Result as FormatResult;
use std::mem::take;
```

## Errors without panics

Return `Result` with a crate error enum; convert with `?`. Replace `values[index]` with
`values.get(index)` and handle `None`. Code that changes Smithay state never runs inside a
`catch_unwind` boundary; shell UI layout code always does.
