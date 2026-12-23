Task: T-1066 M1 dependency upgrade: Smithay revision and crates (toolchain stays at 1.98.0, Q-0091)
Branch: main
Step: 4 of 4, merged
Last green commit: 65ae717f
Next action: pick the next task
Blockers: T-1030 blocked (Q-0082 B). CPU: the human allowed the full laptop (2026-12-23 ~00:30 UTC): all cores, nice 19, but ONE test-running job at a time (nested-session tests collide in the host session); back to ONE core (taskset -c 10) when they ask for CPU for their work account. Disk: check df before pipelines (target/ reached 172 GB). Claude agents only (ADR-0055), no Codex, no agy
Updated: 2026-12-23 02:01 UTC by lead (claude-opus-5-5)
