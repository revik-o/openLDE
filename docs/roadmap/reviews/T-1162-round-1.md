approve

follow-up:
1. crates/compositor/src/syncobj_sources.rs:18: `record` takes `(ClientId, u64)` as one tuple parameter only to stay under the three-parameter limit (KISS); a small key type such as `SyncobjSourceKey { client, key }`, returned by `reserve_key` and passed to `forget` and `record`, would read better.
2. crates/compositor/src/syncobj_sources.rs:6: `SyncobjSources` and `HeadlessState::release_syncobj_sources` (drm_syncobj.rs:61) have no unit test. Record, forget and take_client, and draining the `DisconnectedClients` reports, need no DRM device and can be tested headless.
3. docs/state/journal/2026-12-21.md:104: the entry says "no channel is needed", but `DisconnectedClients` (disconnected_clients.rs:1) is a std mpsc channel. The crate page has it right.
