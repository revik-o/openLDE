# Smithay version and coverage

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Should openLDE depend on the latest Smithay release from crates.io or on a git revision, and
does Smithay cover the protocols the plan needs?

## Answer
Pin Smithay to a git revision of its `master` branch, as niri does. The latest release, 0.7.0,
dates from 2025-06-24 and lacks `ext-image-copy-capture`, which the plan uses for screenshots,
screen sharing and test frame capture. `master` at 57e6972 (2026-12-01) has it.

## Evidence
- crates.io lists smithay 0.7.0 published 2025-06-24 and 0.6.0 on 2025-04-25
  ([crates.io API](https://crates.io/api/v1/crates/smithay), accessed 2026-12-04). Licence MIT,
  rust-version 1.80.1 (`cargo info smithay`).
- `src/wayland/` of smithay 0.7.0 (fetched with cargo) has no `image_copy_capture` or
  `image_capture_source` module.
- A shallow clone of https://github.com/Smithay/smithay at
  `57e69728632a5bff49a1f278d5fc1559e847e57e` (2026-12-01, "renderer/gles: check
  Capability::Fencing in finish_internal") adds `image_capture_source`, `image_copy_capture`,
  `pointer_warp`, `virtual_pointer`, `background_effect` and `fixes`.
- niri 26.4.0 (main at 531038d, 2026-12-04) takes Smithay and smithay-drm-extras from
  `git = "https://github.com/Smithay/smithay.git"` in its workspace `Cargo.toml`.
- Features in 0.7.0: `backend_drm`, `backend_gbm`, `backend_libinput`, `backend_session_libseat`,
  `backend_udev`, `backend_winit`, `backend_egl`, `backend_vulkan`, `renderer_gl`,
  `renderer_glow`, `renderer_multi`, `renderer_pixman`, `renderer_test`, `desktop`,
  `wayland_frontend`, `xwayland`.
- Protocol modules on master: alpha_modifier, commit_timing, compositor, content_type,
  cursor_shape, dmabuf, drm_lease, drm_syncobj, fifo, foreign_toplevel_list, fractional_scale,
  idle_inhibit, idle_notify, image_capture_source, image_copy_capture, input_method,
  keyboard_shortcuts_inhibit, output, pointer_constraints, pointer_gestures, presentation,
  relative_pointer, security_context, selection (data device, primary, ext and wlr data
  control), session_lock, shell (xdg, wlr_layer, kde decoration), shm, single_pixel_buffer,
  tablet_manager, text_input, viewporter, virtual_keyboard, xdg_activation, xdg_foreign,
  xdg_system_bell, xdg_toplevel_icon, xdg_toplevel_tag, xwayland_keyboard_grab, xwayland_shell.

## Risks and unknowns
- A git dependency moves: pin the full revision and upgrade once per milestone in its own task
  with a full test run, as the plan's risk table says.
- `cargo-deny` must allow the Smithay git source when M1 adds it (`[sources] allow-git`).
- The DRM, GBM and libinput backends need `libinput-dev`, `libgbm-dev` and `libdrm-dev`, which
  this machine lacks (machine-setup.md).

## Recommendation
Accepted as [ADR-0004](../decisions/ADR-0004-smithay-git-pin.md): pin
`57e69728632a5bff49a1f278d5fc1559e847e57e` in M1 and upgrade per milestone.
