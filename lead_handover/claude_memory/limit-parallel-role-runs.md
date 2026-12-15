---
name: limit-parallel-role-runs
description: Run at most two role runs (agents building Rust) at once on this workstation; more makes timing tests fail
metadata:
  node_type: memory
  type: project
  originSessionId: 61657d6b-b6d8-4774-b765-2a9254418f3d
  modified: 2026-12-06T17:18:05.437Z
---

On 2026-12-06, four role runs in parallel (T-1041, T-2015, T-2004, T-1021) pushed the load average to about 30. Timing-sensitive tests then failed in `scripts/check`: the clipboard tests and the `nested_startup` tests (window setup took 16 s against a 20 s limit). They passed when rerun alone.

**Why:** each role run compiles the workspace and runs the full check; the machine cannot keep test timeouts honest with more than two at once.

**How to apply:** keep at most two role runs going at once; when a check fails only in a timing test while others run, rerun it once the load drops before treating it as a regression.

On 2026-12-13 the laptop (15 GB RAM, 47 GB swap) reached load 59 with 13 GB swapped while two task builds ran beside the other account's Chrome, Slack and Podman; a timing test failed at merge and passed on a retry once load fell. With the other account logged in, check `free -h` before starting a second run, and retry a merge whose only failure is a timing test once `uptime` is below about 15.
