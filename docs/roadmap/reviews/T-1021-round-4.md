approve

follow-up:
1. crates/compositor/src/compositor.rs:227: `let _ = serve_pending_clients(&display, state)` drops a poisoned display lock or a failed flush silently, where the display descriptor callback at line 157 returns the same error and stops the loop. A later descriptor wake still surfaces it, so nothing a client does is lost; logging it or handling both errors the same way would make the two paths agree.
2. The two follow-ups from docs/roadmap/reviews/T-1021-round-3.md still apply.
