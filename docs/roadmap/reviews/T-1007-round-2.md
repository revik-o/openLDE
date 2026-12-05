changes required:
1. crates/end_to_end_testing/src/test_window.rs:43 breaks rule 9. An embedded NUL in either the title or application identifier reaches a Wayland setter that panics with `NulError`. I reproduced both cases. Validate both strings before creating the Wayland surface and return a `TestClientError` from `open_window` for invalid input.
