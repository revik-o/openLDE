changes required:

1. `crates/compositor/src/nested_backend.rs:88` breaks the brief’s manual check at `docs/roadmap/briefs/T-1014.md:36`. Running `WAYLAND_DISPLAY=<socket> foot` after `scripts/run_nested` prints its socket makes foot 1.21.0 exit with status 230 before mapping a terminal. The shared compositor state does not advertise `wl_data_device_manager`, which this client requires at startup. Make the documented terminal launch work or have the lead specify a client supported by the current protocol scope.
