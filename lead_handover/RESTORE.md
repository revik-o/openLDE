# Restoring the lead's local state on a new machine

Not part of the project; kept on branch `lead/handover` only.

1. Lead helper scripts (ignored by git under `/.tools`):
   `mkdir -p .tools/lead && cp lead_handover/tools_lead/* .tools/lead/ && chmod +x .tools/lead/*.sh`
2. Claude Code memory for this project: copy `lead_handover/claude_memory/*` to
   `~/.claude/projects/<project path with / replaced by ->/memory/` (on the old machine
   `-home-oleg-Documents-git-openLDE`).
3. Recreate `.tools/venv` if a script needs it (it held Python helpers), and log in to the
   claude and codex CLIs.
4. Task branches with unmerged work: `task/T-2001`, `T-2002`, `T-2004`, `T-2014`, `T-2015`
   (paused in review in an earlier session), `T-2051`, `T-2056`. Recreate worktrees with
   `git worktree add target/worktrees/<T-ID> <branch>`, and warm each worktree's own target/
   as `claude_memory/never-share-target-dir-across-worktrees.md` describes. The
   `experiment/batch-1` and `experiment/batch-2` branches are merged (squashed) and only kept
   for reference.
5. Then follow `docs/state/CURRENT.md` (the baton).
