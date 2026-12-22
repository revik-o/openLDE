Task: T-1175 (theme tokens) and T-1178 (expect waits for the state), two pipelines
Branch: task/T-1175-* (cores 8-13) and task/T-1178-* (cores 2-7); lead on main
Step: 37 tasks merged this session (last T-1173)
Last green commit: 3aaa31de
Next action: when T-1178 ends: rerun T-1175 enable review (its enable failed twice only on nested-session timing while T-1178 tested), merge both; T-1177; then T-1066 (dependency upgrade), T-1067 to T-1070. Start tasks with .tools/lead/start_warm.sh <T-ID> after committing the brief; report-only tasks use the pipeline stage audit (Opus)
Blockers: T-1030 blocked (Q-0082 B). CPU: the human is away since 2026-12-22 ~14:30 UTC: cores 2-13 (nice 19), but ONE test-running job at a time (two suites of nested-session tests collide in the host session); back to ONE core (taskset -c 10) when they ask for CPU for their work account. Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-23 22:24 UTC by lead (claude-opus-5-5)
