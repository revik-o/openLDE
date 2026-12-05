changes required:
1. crates/session/src/crash_report.rs:50 breaks the brief's public-interface requirement to chain to the previous hook after writing the report. When a panic fires with a previous hook installed, openLDE queues the report and calls that hook immediately. A probe found no report during the previous hook and found the report after the writer drained.

follow-up:
1. crates/session/src/crash_report.rs:115 can break the compositor no-wait rule if a compositor panic overlaps symbol resolution for an earlier panic. Backtrace capture waits for the same standard-library lock that the writer holds during symbol resolution.
