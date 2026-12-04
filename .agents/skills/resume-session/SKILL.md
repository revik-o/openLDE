---
name: resume-session
description: Start of every openLDE session. Rebuilds context from the state files, checks the tree and recovers from crashes before any work begins.
---

# Resume a session

Every session starts with no memory. The files are the memory.

1. Read `AGENTS.md` if it is not already loaded.
2. Read `docs/state/CURRENT.md` (the baton). Note the task, branch, step and next action.
3. Run `git status --short`, `git branch --show-current` and `git log --oneline -20`.
4. Decide whether the tree is explained:
   - Clean tree: continue.
   - Dirty tree and the baton's step describes these files: continue that step.
   - Dirty tree the baton does not explain: run
     `git switch -c rescue/$(date -u +%Y-%m-%d-%H%M) && git add -A && git commit -m "rescue: unexplained work"`,
     switch back to the task branch, and restart the step from the baton's last green commit.
     Write one line about it in today's journal. Unexplained work is never trusted.
5. Run `scripts/check`. If anything is red, fixing it is the first task of the session.
6. Lead only: read `docs/state/STEER.md`, answered entries in `docs/state/QUESTIONS.md` and new
   reports in `docs/testing/bugs/`.
7. Append `## HH:MM UTC session start: <role>, <task>` to
   `docs/state/journal/<today>.md` (create it if missing).
8. If `docs/state/STOP` exists and you are the lead, do not start a new task: finish what the
   baton says, close the session and exit.
