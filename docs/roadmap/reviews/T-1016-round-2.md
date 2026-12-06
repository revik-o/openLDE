approve

follow-up:

1. `crates/compositor/src/window_registry.rs:82` duplicates the existing `WindowList::topmost` lookup. Mapping or unmapping a window scans the stack to find its last entry. Use the existing accessor to satisfy the DRY rule and avoid the scan.
