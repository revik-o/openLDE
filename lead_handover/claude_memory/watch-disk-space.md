---
name: watch-disk-space
description: Linker "Bus error" (signal 7) in merges meant the disk was full; target/ grew to 172 GB from per-worktree targets
metadata:
  type: project
---

On 2026-12-23 the T-1066 merge check failed with `ld terminated with signal 7 [Bus error]`; the root filesystem had 1 GB free of 467 GB. `target/` held 172 GB: 100 GB in main's `target/debug` (84 GB `deps`, 16 GB `incremental`) and 71 GB in one task worktree's own target. The T-1059 merge had the same bus error earlier, probably the same cause.

**Why:** each warmed worktree gets its own target (see [[never-share-target-dir-across-worktrees]]); a dependency upgrade rebuilds everything there, and old artifacts pile up in `deps`.
**How to apply:** check `df -h /` before starting a pipeline or merge; after a merge, `rm -rf target/worktrees/<T>/target` if the worktree is not removed; delete `target/debug/incremental` when space runs low. A bus error from the linker means "check the disk" first, not "retry".
