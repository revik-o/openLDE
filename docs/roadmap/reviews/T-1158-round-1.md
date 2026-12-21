approve

follow-up:
1. crates/end_to_end_testing/src/output_events.rs:66 breaks DRY: `bind` takes a second `registry_watch.globals()` snapshot and repeats the `wl_output` filter to build the descriptions, relying on both snapshots having the same order. It holds today because nothing reads this connection between the two calls, but building each description in the same `map` that binds the output (one snapshot, one filter) would make the pairing structural.
