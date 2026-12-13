approve

follow-up:

1. crates/compositor/Cargo.toml:21 — When the compositor's own Wayland server emits a diagnostic through `wayland-backend`, the session drops it in every backend. Q-0072 allows this side effect and records rate-limited forwarding to `tracing` as a separate task.
