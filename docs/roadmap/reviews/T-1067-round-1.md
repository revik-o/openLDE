approve

follow-up:
1. docs/testing/performance/M1.md:184: proposed task 4 (absolute budgets for frame time and memory) is a decision for the human, not a task; AGENTS.md "Asking the human" puts it in docs/state/QUESTIONS.md with options and a recommendation before the M1 gate (T-1070).
2. docs/testing/performance/README.md:42: the repeat loop lives only in a scratch driver under target/, so M2 cannot repeat the run from the repository alone; proposed task 3 (`scripts/nightly --repeat N` and a repeated nested start) closes this and should be filed before M2's run.
