approve

follow-up:
1. crates/session/src/crash_report.rs:53: a second thread that panics while an earlier panic's hook still holds the read side loses its backtrace and the default hook's output, even though no symbols are being resolved yet. This happens because `std`'s `RwLock::try_read` fails as soon as the writer thread is waiting for the write side, and the writer starts waiting when the first hook queues its panic. The report then says an earlier backtrace "was being resolved", which is not what happened. Two panics have to overlap for this; nothing hangs or crashes.
