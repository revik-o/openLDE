approve

follow-up:
1. crates/compositor/tests/image_copy_capture_support/capture_client.rs:106: every test buffer uses a stride of exactly `width * 4`, so the case the brief notes keep allowed (a stride larger than the row bytes, as some clients pad rows) is never tested; a capture into a padded buffer that matches `render_frame` row for row would protect `place` and `paint` from a regression there.
