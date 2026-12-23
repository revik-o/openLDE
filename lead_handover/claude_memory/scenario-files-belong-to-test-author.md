---
name: scenario-files-belong-to-test-author
description: "Never brief the implementer to write files under tests/ (scenario TOML, README) or new scripts' adapter entries; the guard rejects the whole run"
metadata:
  node_type: memory
  type: feedback
  originSessionId: bcd182c1-0fdb-49b8-b0ff-bf0eaa5f57df
  modified: 2026-12-23T04:41:55.834Z
---

On 2026-12-23 (T-1068) the lead's brief told the implementer to write `tests/scenarios/m1_demo.toml` and run `scripts/sync_agent_adapters`; the guard rejected the run as an integrity failure (implementer changed a test, protected `.claude/settings.json` changed) and moved the work to a `rescue/` branch. The lead had to adopt it by hand.

**Why:** `scripts/guard_role_result` treats `tests/**`, `**/tests/**`, `**/tests.rs` as test files for every implementer, whatever the brief says, and `.claude/settings.json` is protected.
**How to apply:** put scenario files and test READMEs in the test author's stage (`author implement review`, or `author review` when only test files change); when a new script needs an allow entry, the lead runs `scripts/sync_agent_adapters` and commits it on the branch before review. Related: [[run-pipelines-as-background-tasks]].
