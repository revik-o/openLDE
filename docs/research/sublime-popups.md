# Sublime Text popups and "surface missing from known popups"

Date: 2026-12-09 · Author: test_author (claude-sonnet-5-5)

## Question

Which request sequence made Sublime Text 4 quit in nested mode after
`ERROR smithay::wayland::shell::xdg: surface missing from known popups`?

## Answer

Not found: Sublime did not quit in any run against a headless compositor. The logged line alone
does not disconnect a client. openLDE has a separate defect in Sublime's own menu sequence: a
grabbing popup opened right after the previous menu is destroyed loses keyboard focus to the
window. Nothing shows that this defect makes Sublime quit.

## Evidence

All of it was verified locally with temporary tests that were removed afterwards.

- Setup: `Compositor::start_headless`, one 1280x800 output, and
  `/opt/sublime_text/sublime_text --multiinstance --safe-mode` with `WAYLAND_DEBUG=1`,
  `GDK_BACKEND=wayland` and no `DISPLAY`. Input went through `RunningCompositor`.
- Scripted use of the menu bar, submenus, context menus, keyboard navigation, clicks outside the
  window and on the title bar: no `wl_display.error`, no log line, Sublime kept running.
- A random run of 3000 pointer and key steps created about 450 popups: the same result. GTK
  printed `Tried to map a popup with a non-top most parent` six times and carried on.
- Sublime's autocomplete list and Goto overlay created no `xdg_popup`.
- GTK always destroys `xdg_popup`, `xdg_surface` and `wl_surface` together and takes a new
  `wl_surface` for the next menu.
- A raw client that destroys `xdg_popup` and `xdg_surface` and then commits the `wl_surface`
  (with or without attaching no buffer) made openLDE log exactly
  `surface missing from known popups`. The client stayed connected and a later popup mapped.
- A raw client that reuses the `wl_surface` for a new popup, with or without a grab, in the same
  batch or after a round trip: configured, connected, no log line.

### Keyboard focus lost to the window

Sublime's trace when the pointer moved from one menu bar entry to the next (`wl_surface#22` is
the window, `wl_surface#33` the new menu):

```
[81705.045]  -> xdg_popup#30.destroy()
[81705.050]  -> xdg_surface#27.destroy()
[81705.052]  -> wl_surface#29.destroy()
[81709.615]  -> xdg_surface#31.get_popup(new id xdg_popup#37, xdg_surface#23, xdg_positioner#36)
[81709.619]  -> xdg_popup#37.grab(wl_seat#15, 13)
[81709.621]  -> wl_surface#33.commit()
[81711.701]  wl_keyboard#21.enter(13, wl_surface#33, array[0])
[81711.708]  wl_keyboard#21.leave(19, wl_surface#33)
[81711.710]  wl_keyboard#21.enter(19, wl_surface#22, array[0])
```

A raw client sending the same requests in one flush received `enter` for the new popup, then
`leave` and `enter` for the window. `CompositorHandler::destroyed` calls `leave_window_list`,
which calls `synchronize_keyboard_focus` for every destroyed surface, also one that was never a
window.

## Risks and unknowns

- Nested mode was not run: host pointer and focus changes, host resizes and the GL renderer are
  untested.
- Safe mode only: the user's packages and settings, which can open other popups, were not loaded.
- A second Sublime window was not opened, so grabs under two toplevels are untested.
- Smithay's source was not readable from this session. That the destroy handlers run after the
  whole batch of requests is inferred from the event order.
- The log line may be a symptom of Sublime tearing down while it quit for another reason
  (unverified).

## Recommendation

Do not hand T-1103 to an implementer until the quit is captured: see Q-0040. Fix the focus
defect in any case; its test is a client that destroys a menu and opens a grabbing one in one
flush and expects keyboard focus to stay on the new popup.

## Correction (2026-12-09, lead, after the T-1108 review)

The focus loss above was fixed by releasing the superseded popup pointer grab before the new
menu takes focus (`release_superseded_pointer_grab` in `crates/compositor/src/popup_grab.rs`).
The `leave_window_list` call in `CompositorHandler::destroyed` was not the cause: Smithay's popup
keyboard grab ignores focus changes while a grab is active.

