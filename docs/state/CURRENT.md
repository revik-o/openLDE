Task: T-1175 (theme tokens) and T-1178 (expect waits for the state), two pipelines
Branch: task/T-1175-* (cores 8-13) and task/T-1178-* (cores 2-7); lead on main
Step: 37 tasks merged this session (last T-1173)
Last green commit: 3aaa31de
Next action: merge T-1175; T-1178 (expect waits for the state; scenarios flake under load) before the M1 performance run; T-1177 small; then T-1066 (dependency upgrade), T-1067 to T-1070. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief; report-only tasks use the pipeline stage audit (Opus)
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13, split pipelines 2-7 and 8-13 (nice 19), at most two pipelines; back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-23 22:04 UTC by lead (claude-opus-5-5)
