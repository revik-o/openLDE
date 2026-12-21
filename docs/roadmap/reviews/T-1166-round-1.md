approve

follow-up:
1. crates/compositor/src/syncobj_sources/tests.rs:12 and crates/compositor/src/disconnected_clients/tests.rs:9 break DRY in test code: both define `NoData` and connect a client over `UnixStream::pair()` the same way; a shared `#[cfg(test)]` helper (for example a `test_clients` module) would hold it once. jscpd does not flag it yet because the copies are short.
