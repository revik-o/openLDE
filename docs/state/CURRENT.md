Task: T-2015 Desktop entry parser: localized names, categories, Exec field codes
Branch: task/T-2015-desktop-entry-parser-localized
Step: failing tests written for review follow-ups 3, 4 and 7 (docs/roadmap/reviews/T-2015-round-1.md)
Last green commit: 2ea7188
Next action: implementer fixes follow-ups 3 and 4 (empty Icon= is no icon; Exec= with no words is ExecuteError::MissingExecute) and removes the ignore from `empty_icon_is_no_icon` and `execute_without_words_is_missing_execute`; the lead squash-merges T-2015 after the M1 gate (Q-0030) and files tasks for the other follow-ups
Blockers: merge waits for the M1 gate
Updated: 2026-12-06 by test_author (claude-sonnet-5-5)
