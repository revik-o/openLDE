# ADR-0034: Every openLDE component runs inside the openlde process; only Settings is a separate program

Date: 2026-12-09 · Status: accepted · Supersedes the plan's separate portal backend binary

## Context
The plan already puts the compositor and the shell UI in one process. It still planned the
xdg-desktop-portal backend as a second binary (`xdg-desktop-portal-openlde`, crate
`portal_backend`). On 2026-12-09 the human ruled: the dock, Spotlight and every other part of
the desktop are built into the DE for performance; only the settings app may be a separate
program.

## Decision
- Inside the openlde process: compositor, window management, input and gestures, dock, start
  menu, Spotlight, overview, window switcher, splash screens, notifications server and bubbles,
  on-screen display, system popups (sound, Wi-Fi, Bluetooth, battery, calendar, media), tray,
  desktop context menu, lock screen, Wi-Fi secret agent, polkit authentication agent,
  screenshot UI, AT-SPI bridge, and the portal backend.
- The portal backend becomes a library crate served on the services runtime: the session owns
  `org.freedesktop.impl.portal.desktop.openlde` on the session bus, so a screenshot or a screen
  cast reads the compositor's frames directly instead of crossing a process boundary. The
  `[[bin]]` in `crates/portal_backend/Cargo.toml` goes (T-2038), packaging installs only
  `openlde.portal` and `openlde-portals.conf` (T-2039), and `openlde_session` needs to depend on
  `openlde_portal_backend`. That line in the protected
  `tools/code_style_check/allowed_dependencies.toml` waits for the human's approval (Q-0038)
  and is needed only when T-2038 starts.
- The only separate openLDE program is the settings app (M7, repository `openLDE-settings`).
- Not part of openLDE and therefore separate by nature: applications, Xwayland through
  xwayland-satellite for X11 applications, the xdg-desktop-portal service itself and the
  toolkit portal that draws file dialogs (xdg-desktop-portal-gtk), PipeWire, NetworkManager,
  BlueZ, UPower, systemd and D-Bus.

## Consequences
No IPC between DE parts and one font, icon and texture cache for all of them. A crash in any
part is caught by the firewalls of the plan (supervised service tasks, panic boundaries around
shell UI), which now also cover the portal interfaces. Portal requests never run on the
compositor thread.

## Alternatives
A separate portal backend process (the old plan, GNOME's and KDE's model): an extra process
and a private channel to the compositor for every screenshot and screen-cast frame.
