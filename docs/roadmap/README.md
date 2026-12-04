# Roadmap

`tasks.json` holds every task; `briefs/<id>.md` holds the contract for a task once the lead plans
it; `reviews/<id>-round-<n>.md` holds the reviewer's answers. `scripts/check_roadmap` validates
the file in every `scripts/check`.

## Numbering

`T-0001` is the milestone 0 gate. Milestone `n` uses `T-n001` to `T-n999` in planning order, so
`T-1005` is the fifth task of M1. New tasks (splits, bugs, DRY sweeps) take the next free number
of their milestone.

## Task fields

| Field | Meaning |
| --- | --- |
| `id`, `title` | Identity; the squash commit is `<id>: <title>` |
| `milestone` | `M0` to `M8` |
| `crate` | Main crate, or `workspace`, `harness`, `documentation`, `scenarios`, `packaging` |
| `type` | `feature`, `test_infrastructure`, `spike`, `research`, `refactor`, `housekeeping`, `documentation`, `packaging`, `quality`, `bug`, `gate` |
| `tier` | Implementer tier: `small` → `implementer_small`, `mid` → `implementer`, `big` → `implementer_big` |
| `dependencies` | Tasks that must be `done` first |
| `acceptance_tests` | `path::test_name`, `tests/scenarios/<name>.toml`, or a sentence for non-code tasks; the brief may refine names, the meaning stays |
| `files` | Where the change may happen; the brief lists exact files. The baton, the journal and the generated `Cargo.lock` are always allowed |
| `manual_check` | What the human verifies, or `null` |
| `status` | `todo`, `in_progress`, `review`, `done`, `blocked` |
| `routing` | Filled by the lead, see below |

## Routing

```json
"routing": {
  "test_author": {"vendor": "anthropic", "model": "claude-sonnet-5-5", "attempts": 1},
  "implementer": {"vendor": "openai", "model": "gpt-6.1-terra", "attempts": 2},
  "reviewer": {"vendor": "google", "model": "gemini-4-carbon-high", "rounds": 1}
}
```

`vendor` is `anthropic`, `openai` or `google`, as `scripts/run_role` derives it from the model
id; the reviewer is never given the implementer's vendor.

## Milestones and gates

Each milestone ends with an architecture review, a dependency upgrade, a performance run, a
demo video, the manual checklist and a `gate` task. A gate is `done` only when the human has
approved the milestone in `docs/state/QUESTIONS.md`; the lead then removes `docs/state/STOP`.
The first tasks of a milestone depend on the previous gate. M7 depends on the M5 gate and runs
beside M6; M8 depends on both.

## Size

297 tasks were planned in milestone 0. Splits, bug reports and DRY sweeps (one per 10 merged
tasks) add more as the work shows where tasks are too large.
