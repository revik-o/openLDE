# Restoring the lead's local state on a new machine

Not part of the project; kept on branch `lead/handover` only.

1. Lead helper scripts (ignored by git under `/.tools`):
   `mkdir -p .tools/lead && cp lead_handover/tools_lead/* .tools/lead/ && chmod +x .tools/lead/*.sh`
2. Claude Code memory for this project: copy `lead_handover/claude_memory/*` to
   `~/.claude/projects/<project path with / replaced by ->/memory/` (on the old machine
   `-home-oleg-Documents-git-openLDE`).
3. Recreate `.tools/venv` if a script needs it (it held Python helpers), and log in to the
   claude CLI (Claude agents only, ADR-0055).
4. Task branches with unmerged work (pushed to origin): `task/T-2001`, `T-2002`, `T-2004`,
   `T-2014`, `T-2015` (M2 work started before the M1 gate) and `task/T-1103` (blocked).
   Every other `task/` branch is squash-merged. Fetch them with `git fetch origin`, recreate
   worktrees with `git worktree add target/worktrees/<T-ID> <branch>`, and warm each
   worktree's own target/ as `claude_memory/never-share-target-dir-across-worktrees.md` says.
   Install the toolchain from rust-toolchain.toml, QEMU with virtio-gpu-gl, and the tools
   `scripts/check` needs (it names any that are missing); run it once before any task.
5. Then follow `docs/state/CURRENT.md` (the baton).
