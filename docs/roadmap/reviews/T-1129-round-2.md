changes required:
1. `crates/compositor/src/surface_outputs.rs:53` breaks the reviewer's untrusted-client rule. When a Wayland client commits an extreme popup geometry origin on a two-output desktop, the output-relative subtraction can overflow and panic the compositor in a debug build.

follow-up:
1. `crates/compositor/src/surface_outputs.rs:16` uses the pointer position as the cursor surface origin. When a client cursor with a nonzero hotspot straddles two outputs, the reported output membership can differ from where the cursor is drawn. The brief's surface-event acceptance test covers mapped windows.
