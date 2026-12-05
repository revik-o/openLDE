changes required:

1. crates/session/src/crash_report.rs:55 breaks the brief's no-wait goal when a compositor panic reaches the default hook during an earlier report's symbol resolution. Rust's default hook takes the same backtrace lock to print the panic message even with `RUST_BACKTRACE` unset. With the default hook restored and both backtrace environment variables unset, three runs of the acceptance case took 257–296 ms for the second panic against the 50 ms limit.
2. crates/session/tests/crash_report.rs:62 breaks acceptance test 1 by replacing the hook used in a normal session with a no-op, so the test passes while the installed hook still waits in production. Exercise the default hook with `RUST_BACKTRACE` unset and verify that symbol resolution is active when the second panic starts. The empty report directory at line 112 also occurs before the writer starts resolving or after it releases the lock but before it creates the file.

follow-up:

1. docs/architecture/crates/session.md:77 breaks the review checklist's documentation requirement when a reader looks up the backtrace alternatives. The decision is recorded in Q-0024.
