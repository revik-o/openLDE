---
name: close-session
description: End of every openLDE session. Leaves green checks, updated state files and one commit so the next session can resume.
---

# Close a session

1. Run `scripts/check`.
   - Green: continue.
   - Red and you cannot fix it now: `git stash push --include-untracked -m "<id> red: <why>"`
     so the tree returns to HEAD, the last green commit, while the attempt stays recoverable.
     Note the stash and the failure in the journal. Never commit red code.
2. Update the task's `status` in `docs/roadmap/tasks.json`: `in_progress`, `review`, `done` or
   `blocked`. The lead also fills `routing`.
3. Rewrite `docs/state/CURRENT.md` in this exact shape:

   ```markdown
   Task: T-0123 <title>
   Branch: task/T-0123-<short-name>
   Step: <n> of <m>, <what the step does>
   Last green commit: <short hash>
   Next action: <one concrete action the next session can start with>
   Blockers: <none or the question in QUESTIONS.md>
   Updated: <YYYY-MM-DD HH:MM> UTC by <role>
   ```

4. Append to `docs/state/journal/<today>.md`: what you tried, what failed and why, what is
   next. Append only; never edit earlier entries.
5. Commit everything: `<id>: <step summary>` (or `state: <summary>` when no task is open).
6. Exit. Do not start another task in the same session unless you are the lead.
