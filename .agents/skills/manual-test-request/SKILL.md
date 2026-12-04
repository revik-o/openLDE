---
name: manual-test-request
description: Lead skill. Checklist template asking the human to test a milestone on real hardware.
---

# Manual test request

Write `docs/testing/manual/M<n>-checklist.md` at the end of each milestone:

```markdown
# M<n> manual checklist

Build: <commit hash> · Requested: YYYY-MM-DD · Expected time: <minutes>

How to start: <exact commands, for example `scripts/install_session` then log out and pick
openLDE in the display manager>

| # | Check | Expected | Result | Note |
| --- | --- | --- | --- | --- |
| 1 | <one action on real hardware> | <what you should see or feel> | pass / fail | |

Demo video: <path>
```

Each line is one action with one observable result. Cover only what a virtual machine cannot:
gesture feel, latency, the GPU driver, several monitors, suspend and resume, battery life.
Failed lines become tasks at the next session start.
