# Wayland protocols

Date: 2026-12-04 · Author: lead (claude-opus-5-5)

## Question
Which protocols does openLDE need, in which milestone, and does Smithay provide each?

## Answer
Smithay master provides every protocol below except wlroots screencopy and output management,
which niri implements itself in `src/protocols/` and openLDE can follow later.

| Protocol | Milestone | Smithay master | Why |
| --- | --- | --- | --- |
| wl_compositor, wl_shm, wl_seat, wl_output, xdg-shell | M1 | yes | windows |
| xdg-decoration (server side) | M1 | yes (shell/xdg) | title bars with buttons |
| linux-dmabuf, drm-syncobj | M1 | yes | GPU clients, explicit sync |
| presentation-time, viewporter, fractional-scale | M1, M6 | yes | timing, scaling |
| cursor-shape, pointer-gestures, relative-pointer, pointer-constraints | M1, M3 | yes | input |
| wlr-layer-shell | M2 | yes (shell/wlr_layer) | third-party bars |
| xdg-activation | M4 | yes | launch tokens and splash matching |
| xwayland-shell, xwayland-keyboard-grab | M4 | yes | X11 apps through xwayland-satellite |
| ext-foreign-toplevel-list | M5 | yes | window lists of other tools |
| ext-idle-notify, idle-inhibit | M6 | yes | idle and screen blanking |
| ext-session-lock | M6 | yes | lock screen |
| ext-image-capture-source, ext-image-copy-capture | M1 test layer, M6 | master only | screenshots, screen sharing, test frames |
| text-input v3, input-method v2, virtual-keyboard | M6 | yes | input methods |
| security-context | M6 | yes | sandboxed clients |
| data-device, primary-selection, ext-data-control | M1, M5 | yes | clipboard |
| xdg-foreign, xdg-toplevel-icon, xdg-system-bell | M4, M5 | yes | portals, icons |
| wlr-screencopy, wlr-output-management | later | no (niri implements) | compatibility |

## Evidence
- Module list of smithay master at 57e6972, see smithay.md.
- niri main `src/protocols/`: ext_workspace, foreign_toplevel, gamma_control,
  mutter_x11_interop, output_management, screencopy.
- niri's packaging wiki lists xwayland-satellite as required for X11 applications
  (`docs/wiki/Packaging-niri.md` in niri main, read 2026-12-04).

## Risks and unknowns
- Whether QEMU's virtual GPU (virtio-gpu with virgl) supports dmabuf and GLES as the
  compositor needs is unverified; the M1 virtual machine tasks verify it.

## Recommendation
Add each protocol in the milestone named above, each in its own task with a headless protocol
test.
