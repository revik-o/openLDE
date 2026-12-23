Task: T-1066 (M1 dependency upgrade)
Branch: task/T-1066-* (worktree target/worktrees/T-1066); lead on main
Step: 39 tasks merged this session (last T-1178); T-1066 running
Last green commit: a2647af2
Next action: merge T-1066 after its review; then T-1177 (small), T-1067 (M1 performance run), T-1068 (demo video), T-1069 (checklist), T-1070 (gate). Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief; report-only tasks use the pipeline stage audit (Opus)
Blockers: T-1030 blocked (Q-0082 B). CPU: the human allowed the full laptop (2026-12-23 ~00:30 UTC): all cores, nice 19, but ONE test-running job at a time (nested-session tests collide in the host session); back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-23 00:48 UTC by lead (claude-opus-5-5)
