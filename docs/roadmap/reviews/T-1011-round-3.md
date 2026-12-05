approve

Round 2 item 1 is fixed. `WindowList::place_waiting` (crates/window_management/src/window_list.rs:119)
builds the set of occupied origins once and adds each new origin to it, and it walks the records
with `iter_mut` instead of looking up each identifier in the list. `Placement::place_with_occupied_origins`
also stops the cascade once a position repeats or the area origin comes round a second time. That
gives the same result as before: those later candidates were already checked, and with k distinct
occupied origins, k + 1 distinct candidates always include a free one. Hotplug placement now costs
O(n · cascade length · log n) instead of cubic time.

Round 2 item 2 is fixed, and the change to acceptance test 3 is justified. ADR-0024 records it,
and the brief's file list and test text were updated. The new test keeps every assertion the old
one had: the destroyed record is removed, its geometry is `None` and the other window is
unchanged. It now sends only `xdg_toplevel.destroy` and keeps the `wl_surface` alive. I checked
this with a mutation: when `toplevel_destroyed` no longer removes the record, the test fails at
window_list_integration.rs:170. Before the change, the surface-destruction path made it pass
anyway. The test is stricter now, so "tests only grow" holds.

scripts/check is green, and all six acceptance tests exist and pass.

follow-up:
1. crates/window_management/src/window_list.rs:119: no test places two or more waiting windows
   in one batch. If `occupied.insert` were removed, every window waiting for the first output
   would be stacked on the centred position and all tests would still pass. A test author should
   add a `WindowList::place_waiting` test in crates/window_management/tests/window_list.rs, and a
   two-window variant of acceptance test 6.
2. docs/roadmap/briefs/T-1011.md:35: acceptance test 3 still has the old sentence "destroying a
   mapped toplevel removes its record." under the corrected one. The lead should delete it.
3. crates/compositor/src/window_registry.rs:25: `identifier_of` scans every toplevel on every
   commit, through `follow_mapping`. That is linear per commit, which is fine for M1. An index
   from surface to identifier would make it constant time once T-1013 adds more work per commit.
