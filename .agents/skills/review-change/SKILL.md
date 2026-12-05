---
name: review-change
description: Reviewer skill. Checklist per rule, examples of rejected diffs and the exact answer format.
---

# Review a change

Run `scripts/check` first. A red check is an automatic `changes required`.

## Checklist

| Area | Approve only if |
| --- | --- |
| Brief | Every acceptance test exists, runs and passes; only listed files changed |
| Behaviour | Tests exercise real behaviour; no stubbed feature, no hard-coded test answer |
| Names | Each name says what the thing is, in full words; no vague `data`, `handle`, `do_it` |
| DRY | No helper reimplemented; nothing copied from another crate |
| KISS | Simplest design that passes; no code for later, no unused generality |
| Responsibility | Each module has one reason to change; crate boundaries respected |
| Builder | Structs with 3+ fields built with `Type::builder()...build()` |
| Chain | Iterator and stream chains instead of index loops and manual state |
| Safety | No `#[expect]` without a convincing reason; no work on the compositor thread that waits |
| Docs | Crate page updated, `public-interface` block current |

## Rejected diff examples

- A test changed so that it passes: reject, tests only grow.
- `fn calc_pos(w: f64)`: reject, abbreviated names.
- `if self.volume_slider.value != 0 { self.icon = muted }` with no call into the audio
  service: reject, the control only changes its own look.
- A new `thread::sleep` or blocking D-Bus call reachable from the compositor thread: reject.
- `#[expect(clippy::too_many_lines, reason = "long")]`: reject, split the function.

## Answer format

Write exactly one of these to `docs/roadmap/reviews/<id>-round-<n>.md`:

```text
approve
```

```text
changes required:
1. crates/input/src/gesture_tracker.rs:48 breaks KISS: the second state enum duplicates GesturePhase.
2. Brief acceptance test 2 is missing: tests/scenarios/workspace_swipe.toml.
```

Findings that only contrived input reaches go under `follow-up:` and do not block (see the bar
in `.agents/roles/reviewer.md`):

```text
approve

follow-up:
1. crates/shell_interface/src/title_text.rs:43: a title of 80 zero-width spaces and a short word is elided although it fits.
```
