# Architecture overview

openLDE is one process. The compositor, the dock, the start menu, popups, splash screens and the
overview share memory and are drawn in the same frame as the windows. The rule that keeps this
safe: **the compositor thread never waits for anything.** Decisions:
[ADR-0003](../decisions/ADR-0003-monolith-with-firewalls.md),
[ADR-0005](../decisions/ADR-0005-shell-ui-as-textures.md),
[ADR-0016](../decisions/ADR-0016-crate-boundaries.md).

## Process and threads

```mermaid
flowchart LR
  subgraph openlde["openlde process"]
    direction LR
    subgraph compositor_thread["Compositor thread: calloop"]
      wayland["Wayland protocols<br/>(Smithay)"]
      windows["Window list, workspaces,<br/>overview layout"]
      input["libinput, gestures,<br/>shortcuts"]
      shell["Shell UI: dock, menus, popups,<br/>splash, painted into textures"]
      render["Renderer: windows and shell layers,<br/>damage tracking, scanout"]
    end
    subgraph services["Services runtime: tokio, one supervised task per service"]
      dbus["D-Bus: logind, NetworkManager, BlueZ,<br/>UPower, MPRIS, notifications, tray"]
      disk["Disk: configuration, desktop entries,<br/>icon cache"]
      audio["PipeWire"]
    end
    compositor_thread <-- "calloop channels" --> services
  end
  apps["Applications"] <-- "Wayland socket" --> wayland
  satellite["xwayland-satellite"] <-- "Wayland socket" --> wayland
  portal["xdg-desktop-portal-openlde<br/>(second binary)"] <-- "D-Bus API" --> dbus
  settings["Settings app<br/>(own repository)"] <-- "versioned D-Bus API" --> dbus
```

- **Firewall 1, threads.** Every D-Bus, disk and network call runs on the services runtime.
  A panicking service task restarts; the compositor keeps rendering.
- **Firewall 2, panic boundaries.** Shell UI layout and painting run inside `catch_unwind`; a
  panic resets that widget. Code that changes Smithay state never runs inside a boundary. The
  release profile keeps `panic = "unwind"`, enforced by `code_style_check`.
- **Firewall 3, no unsafe code.** `unsafe_code = "forbid"` for the whole workspace.
- After two crashes within a minute the session restarts in safe mode without the shell UI (M8).

## Crates

```mermaid
flowchart TD
  session --> compositor
  session --> system_services
  compositor --> shell_interface
  compositor --> window_management
  compositor --> input
  compositor --> application_launch
  shell_interface --> window_management
  shell_interface --> application_launch
  shell_interface --> theme
  portal_backend --> theme
  window_management --> configuration
  input --> configuration
  application_launch --> configuration
  system_services --> configuration
  end_to_end_testing --> configuration
```

Arrows show the main edges; `tools/code_style_check/allowed_dependencies.toml` holds the full
graph, including the indirect edges each crate may also use directly. `shell_interface` never
depends on `system_services`: the `session` crate translates service events into view models.
`end_to_end_testing` is a test driver that other crates use only as a dev-dependency.

| Crate | Binary | Holds |
| --- | --- | --- |
| [session](crates/session.md) | `openlde` | Startup, backends, the two thread groups, supervision, translation between services and shell |
| [compositor](crates/compositor.md) | | Smithay state, protocols, outputs, rendering |
| [window_management](crates/window_management.md) | | Window list, placement, focus, workspaces, overview layout |
| [input](crates/input.md) | | Keyboard, pointer, touchpad gestures, shortcuts |
| [shell_interface](crates/shell_interface.md) | | Dock, start menu, popups, splash, notifications, lock screen |
| [application_launch](crates/application_launch.md) | | Desktop entries, icons, launching, splash matching |
| [system_services](crates/system_services.md) | | D-Bus integrations and the openLDE D-Bus API |
| [theme](crates/theme.md) | | Design tokens from `app-refs/`, light and dark |
| [configuration](crates/configuration.md) | | Command line, configuration file, defaults, live reload |
| [portal_backend](crates/portal_backend.md) | `xdg-desktop-portal-openlde` | Settings, Screenshot and ScreenCast portals |
| [end_to_end_testing](crates/end_to_end_testing.md) | `scenario_runner` (M1) | Test clients, image comparison, virtual machine scenarios |

## Frames

Each output has its own damage tracker. Windows, then shell layers (dock, popups, splash,
overview), are render elements in one list. A shell surface repaints its texture only when its
view model changes, and uploads only the damaged region. Fullscreen windows go straight to the
primary plane when the buffer allows it (direct scanout, M1).

## Startup

1. Parse the command line, read the configuration, start logging.
2. Open the backend (DRM/KMS from a virtual terminal, nested inside another session, or headless
   for tests) and the Wayland socket.
3. Draw the wallpaper and the dock with the pinned apps from the configuration: the first frame,
   target under 300 ms after login, measured from M1 on.
4. On the services runtime: the application index, the icon cache, then each service.

## Testing layers

Unit and property tests, snapshot tests of shell surfaces against approved images, headless
protocol tests with real Wayland test clients, a nested smoke test, virtual machine scenarios
with uinput devices and frames captured through `ext-image-copy-capture`, performance budgets
and fuzzing. See `docs/plan.md` and the `write-failing-test` and `vm-scenario` skills.
