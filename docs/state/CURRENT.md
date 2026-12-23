Task: T-1177 (nightly partial logs, small)
Branch: task/T-1177-* (worktree target/worktrees/T-1177); lead on main
Step: 40 tasks merged this session (last T-1066)
Last green commit: 8e3117ac
Next action: merge T-1177; then T-1067 (M1 performance run), T-1068 (demo video), T-1069 (checklist), T-1070 (gate). Q-0091 (toolchain in M2) waits on the human. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief; report-only tasks use the pipeline stage audit (Opus)
Blockers: T-1030 blocked (Q-0082 B). CPU: the human allowed the full laptop (2026-12-23 ~00:30 UTC): all cores, nice 19, but ONE test-running job at a time (nested-session tests collide in the host session); back to ONE core (taskset -c 10) when they ask for CPU for their work account. Disk: check df before pipelines (target/ reached 172 GB). Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-23 02:24 UTC by lead (claude-opus-5-5)
