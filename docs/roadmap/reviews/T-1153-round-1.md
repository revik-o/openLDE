approve

follow-up:
1. crates/compositor/tests/fullscreen_support/hotplug.rs:140: the window starts at the default centred place on the first output (540, 326), so a regression that re-centres a returning floating window instead of carrying its offset would still pass; moving the window to a non-centred offset before it goes fullscreen would tell the two apart.
