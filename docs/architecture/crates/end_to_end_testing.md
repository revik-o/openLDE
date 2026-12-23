# Crate `end_to_end_testing` (`openlde_end_to_end_testing`)

The test driver for headless, nested and virtual machine runs.

## Responsibilities

- Headless protocol tests: real Wayland test clients against the headless backend.
- The scenario runner: boots the QEMU image, creates virtual input devices through uinput, plays `tests/scenarios/*.toml` steps and captures frames through `ext-image-copy-capture`.
- Frame comparison helpers for snapshot and scenario tests.

`TestClient` connects to the given Wayland socket path. Its `global_interfaces` method
performs one roundtrip and returns the advertised interface names.
`open_window` first validates the request, before registry discovery or any other
contact with the compositor, so the result never depends on the peer. It rejects a
title or application identifier with an `InvalidInput` `TestClientError::InputOutput`
when the text contains a NUL character or when its `set_title` or `set_app_id`
request would exceed 4,096 bytes, the receive buffer of the wayland-server backend that
Smithay and openLDE use. Wayland's 16-bit message size field could describe 65,535
bytes, but that server resets the connection for any request larger than its buffer. The
request counts the 8-byte header, the 4-byte string length, the text, its NUL terminator
and the padding to a 4-byte boundary, which allows at most 4,083 bytes of text.
Otherwise it binds the Wayland globals, submits an empty initial commit, waits for
the first xdg configure and attaches a coloured shared-memory buffer. `OPEN_WINDOW_DEADLINE`
covers registry discovery, the first configure and the compositor's
confirmation that it processed the buffer commit. `dispatch_pending` handles later
configures, pings and close requests without waiting for socket activity.
`commit_window_size` makes a mapped window resize itself, as a client does on its own
initiative: it attaches and commits a new buffer of the given size, keeps that size for
later configures and waits, with the commit deadline, until the compositor has
processed the commit.
`TestWindow` owns the surface and destroys it when dropped. `TestWindow::surface` returns a handle
to that surface as a `TestSurface`, so that `SurfaceSession::create_subsurface` can attach a
subsurface to a mapped window and the test can commit it (T-1084).

`TestClient::request_resize` sends `xdg_toplevel.resize` for a window with a press serial and a
`ResizeEdge`, then performs one roundtrip, like `request_move`. `TestWindow::set_minimum_size` and
`set_maximum_size` send `set_min_size` or `set_max_size`, commit the surface without a new buffer and
flush, so a test synchronizes before it depends on the limit. `TestWindow::is_configured_resizing`
says whether the last acknowledged configure carried the `resizing` state (T-1031).

After `TestWindow::hold_configures` the client neither acknowledges nor draws later configures; it
queues them. `TestClient::answer_held_configure` takes the oldest one, acknowledges it, commits a
buffer smaller than the configured size by the given shortfall, as a terminal rounding to whole
cells does, and returns the configured size. It fails when nothing is
queued (T-1031).

`TestClient::request_fullscreen` sends `xdg_toplevel.set_fullscreen` without an output and waits the
same way as `request_maximize` (T-1106).

`TestClient::request_fullscreen_on` sends it with the `wl_output` whose name event matched the given
name and fails when no such output exists. `TestClient::request_unfullscreen` sends
`xdg_toplevel.unset_fullscreen`. `TestWindow::configured_fullscreen` tells whether the last configure
held the `fullscreen` state (T-1033).
A `WindowRequest` built with `fullscreen(true)` sends `set_fullscreen` without an output before the
first commit; `TestWindow::initial_fullscreen_size` is the size of the initial configure if it held
the `fullscreen` state, otherwise `None`.

`TestClient::request_maximize` sends `xdg_toplevel.set_maximized` for a mapped window and performs
two roundtrips: the first reads the configure and commits a buffer of the configured size, the second
waits until the compositor has processed that commit (T-1104).
`TestClient::request_unmaximize` sends `xdg_toplevel.unset_maximized` and waits the same way.
`TestWindow::configured_maximized` tells whether the last `xdg_toplevel.configure` the window received
carried the `maximized` state (T-1029).
`TestWindow::maximized_configures` has one entry for every such configure, oldest first, so a test can
show that a window was never configured unmaximized.
`TestClient::request_remaximize` sends `unset_maximized` and `set_maximized` back to back, so the
compositor handles both before the client can commit the restore.
`TestClient::request_decoration_mode` sends `set_mode` on the window's decoration object and does
nothing for a window that never negotiated. `TestClient::commit_window_geometry` sends
`xdg_surface.set_window_geometry` at the origin with the given size and commits the surface, as a
toolkit does after it draws a new size. All three wait like `request_maximize`.

The window queue also binds `wl_seat`, at version 5 to 7, when the compositor advertises it, and takes its
`wl_keyboard` once the seat announces the keyboard capability. `TestClient::keymap_text` returns the XKB keymap
text the keyboard last received, without the terminating NUL; it is `None` before the first `open_window` and
until a keymap arrives. `TestWindow::received_keys` lists, in order, the evdev key code and whether it was
pressed for every key event received while that window had keyboard focus. Both change only when events are
dispatched, by `open_window` or `dispatch_pending`. Dropping the client releases the keyboard and the seat
before it destroys its windows.

`TestClient::keyboard_leave_count` counts the `wl_keyboard.leave` events the client received, which `received_keys` does not show (T-1043).

`TestWindow::set_selection` and `set_primary_selection` offer one mime type with its bytes as the
clipboard or the primary selection of the window's client. `offered_mime_types` and
`offered_primary_mime_types` list the types the compositor offered to that client while it had keyboard
focus; they change only when events are dispatched. `receive_selection` and `receive_primary_selection`
ask for one type through a pipe and return the bytes, or `None` while they have not arrived. The source
client writes only when it dispatches, so a test dispatches every client between calls (T-1036).

`TestWindow::request_frame_callback` asks for `wl_surface.frame`, and
`request_presentation_feedback` asks `wp_presentation` (version 1) for feedback; each then
commits the surface without a new buffer and flushes. `frame_callback_done` and
`presentation_feedback` answer for the latest request of their kind. Each new request replaces
the earlier state. Both callback objects carry their own object data, so the answers are recorded
as soon as any roundtrip or `dispatch_pending` reads them from the socket.
`presentation_feedback` is `None` until the compositor sends `presented`, reported as
`PresentationFeedback::Presented` with the refresh in nanoseconds, or `discarded`. It stays
`None` for ever when the compositor does not advertise `wp_presentation`. The presentation
timestamp, sequence and flags are not kept.
The window queue likewise takes a `wl_pointer` once the seat announces the pointer capability. `TestWindow::pointer_events` lists, in order, the `PointerEvent` values received while that window had pointer focus: `Enter` and `Motion` with surface-local coordinates, `Leave`, `Button` with the evdev button code and whether it was pressed, and one `Axis` per pointer frame that carried a scroll value, with the horizontal and vertical values of that frame summed. Like the keys, the list changes only when events are dispatched, and the pointer is released with the keyboard. Events on a subsurface made by `SurfaceSession::create_subsurface` count for the window or popup that owns it: the subsurface's `wl_surface` keeps the object identifiers of its ancestors (`surface_ancestors.rs`), and the nearest watched one gets the events. Events on a surface with no watched ancestor are not recorded (T-1084).

`TestWindow::open_popup` takes a `PopupRequest` (anchor rectangle relative to the parent's window
geometry, size, `Anchor`, `Gravity`, `ConstraintAdjustment`, `grab` and a fill colour) and returns a
`TestPopup` (T-1034). The contract is that it blocks, like `open_window`, until the first
`xdg_popup.configure` arrived and the buffer commit was confirmed, so `TestPopup::configured_rectangle`
is `Some` as soon as it returns. It reports the rectangle relative to the parent's window geometry.
`dismissed` becomes true when `popup_done` is dispatched, and `pointer_events` lists the events the
popup's surface received. A grabbing popup uses the serial of the latest pointer or keyboard event the
client received, so a test clicks the parent first. The brief wrote `-> TestPopup`; the signature
returns a `Result` because binding and dispatching can fail like `open_window`. `Rectangle` holds
unsigned values, so a popup configured left of or above its parent's origin reports `None`.

T-1085 added three `TestPopup` methods and one `PopupRequest` field. `TestPopup::received_keys` lists the key events the popup's surface received
while it had keyboard focus, as `TestWindow::received_keys` does. `TestPopup::open_popup` opens a popup whose
parent is this popup, with the same blocking contract as `TestWindow::open_popup`. `TestPopup::reposition`
sends `xdg_popup.reposition` with a positioner built from the request (its `grab`, colour and window geometry
are ignored) and returns after the repositioned configure was acknowledged and committed, so
`configured_rectangle` is current. `PopupRequest::window_geometry` makes the popup send
`xdg_surface.set_window_geometry` before its first commit; the buffer keeps the configured size.
The window queue binds `xdg_wm_base` at version 1 to 3, because `reposition` needs version 3; against an
older compositor `reposition` is a protocol error. `reposition` performs two roundtrips, like
`request_maximize`: the first reads and acknowledges the configure, the second waits until the compositor
has processed the commit.

Each popup has its own event queue on the window's connection (`PopupSite`, built from the window
queue's globals), so `open_popup` can wait for the configure without access to the window queue; a
popup deadline covers the first configure and the confirmed commit. The popup's `xdg_popup` and
`xdg_surface` reuse `WindowConfiguration`, which also keeps the configured origin and the dismissed
flag. `configured_rectangle` and `dismissed` first dispatch the popup's queue, so they are current
even when only the client's `dispatch_pending` runs. Pointer events arrive through the window queue's
`wl_pointer`: the popup's surface is registered in the shared `SurfaceLogs` of the pointer, and the
popup log receives the events while the pointer is over it. `LatestSerial` records the serial of
every pointer enter and button and keyboard enter and key, which `xdg_popup.grab` uses. Dropping a
`TestPopup` destroys the popup, its `xdg_surface` and its surface.
`WindowRequest::decoration` takes a `DecorationPreference`: `ServerSide` and `ClientSide` bind `zxdg_decoration_manager_v1` before the first commit and send `set_mode`, `NoPreference` binds it and sends no mode, and `NotNegotiated`, the default, never creates a `zxdg_toplevel_decoration_v1`. The client binds the manager once with the other globals when the compositor advertises it, whatever the window asks for; what the compositor sees as a window that never negotiated is the missing decoration object, not the missing binding, and that is the path `NotNegotiated` exercises. `TestWindow::configured_decoration_mode` is the mode of the last `configure` the compositor sent for the window's `zxdg_toplevel_decoration_v1`, as the client saw it, and changes only when events are dispatched. It stays `None` for a window that never negotiated and for a compositor that does not advertise the manager. This crate cannot depend on `openlde_compositor`, so its `DecorationMode` mirrors the compositor's; tests compare the two with aliased imports (T-1021). `WindowRequest::window_geometry`, absent by default, makes the window send `xdg_surface.set_window_geometry` with that rectangle before its first commit, so a test can model a client-side shadow: the rectangle is in surface coordinates and the compositor must measure popup positions from its origin.

`SharedMemoryBuffer` uses a memfd created through `rustix` and fills it with ARGB8888
pixels in little-endian byte order. Accordingly, `Colour` stores each pixel's bytes in
blue, green, red, alpha order. `wl_shm` expects premultiplied alpha, so `Colour::with_alpha`
scales the three channels by the alpha, rounding to the nearest value (T-1113). A window that
should be translucent also needs `opaque_buffer(false)`.

`TestClient::surface_session` binds `wl_compositor`, `wl_subcompositor` and `wl_shm` and returns
a `SurfaceSession` with its own event queue. The session creates `TestSurface` and
`TestSubsurface` values and commits a `SharedMemoryBuffer` to a surface. A subsurface starts in
synchronised mode, so its buffer and position take effect when the parent commits. Requests
reach the compositor for certain only after `SurfaceSession::roundtrip`.
`commit_buffer` damages the whole surface, so the damage also covers a surface that a viewport
makes larger than its buffer.

`TestSurface::set_viewport_destination` and `set_viewport_source` (T-1040) set the pending
destination size and source rectangle of the surface's `wp_viewport`, which takes effect at the
next commit. The viewport is created on first use and shared by every `TestSurface` of one
`TestWindow`, because a surface may have only one. Both fail with `InputOutput` (a missing global)
when the compositor does not advertise `wp_viewporter`. `TestClient::attach_single_pixel_buffer`
makes a `wp_single_pixel_buffer_manager_v1` buffer of one `Colour`, attaches it and damages the
surface without committing, so the caller commits it together with the viewport state. It fails
with the same kind of error when the manager is missing. The buffer destroys itself when the
compositor releases it, and closing a `TestWindow` destroys its viewport before its surface. `SharedMemoryBuffer::fill` paints a
rectangle inside the buffer and rejects one that reaches outside it with `InvalidDimensions`.

A client has one `wl_registry`, because a `wl_registry` cannot be destroyed. The first call of
`global_interfaces`, `surface_session`, `outputs` or `open_window` creates it and all later calls
reuse it. The internal `RegistryWatch` implements the registry's object data itself: each
`global` and `global_remove` event updates a list of globals as soon as it is read from the
socket. The registry belongs to no event queue, so its state refers neither to a queue nor to the
connection, and it is released with the connection when the last client or session goes, also
after outputs were added or removed. A caller learns of current globals with a sync request of its
own before it reads the list: `global_interfaces` and `surface_session` wait for it on the
connection, `outputs` through its query queue and `open_window` bounded by its deadline.

The event queues of a `SurfaceSession` and of the client's window objects are held by the
internal `ObjectQueue`. A queued event keeps the data of its object alive, and that data holds the
queue's handle, so a queue dropped with queued events would keep itself and the data alive for
ever. Dropping an `ObjectQueue` therefore sends a sync request, reads and dispatches events until
the reply arrives, for at most the release deadline, and then dispatches whatever is still queued, also
when the connection has failed. Dropping a session, or a client that has opened a window, can
block that long, and an `open_window` that fails while binding its globals can take that long on
top of its deadline. Its first sync request is waited for before the window queue exists, so a
compositor that does not answer it makes `open_window` return `TimedOut` at its deadline. The sync reply sets a `SynchronizeFlag`, the callback's own object data, as
soon as it is read. Events that the compositor sends after the drop for objects that still exist,
for example a late `wl_buffer.release`, are not covered by this.

Several threads can use one connection, for example a `SurfaceSession` on one thread and its
`TestClient` on another. The crate therefore never calls the blocking roundtrip or dispatch
functions of `wayland-client`: they keep a read guard while they sleep, which blocks every other
reader, and they can sleep on an idle socket for ever after another thread has read their sync
reply. Every roundtrip, including `SurfaceSession::roundtrip` and the one in the drop of an
`ObjectQueue`, instead goes through the internal `connection_wait` functions. They take a read
guard only when the socket is readable. All queues on one connection share one reader permit,
which each tries without blocking. Holding it across the readiness check and read keeps
Wayland's read guards from waiting for one another. Polling between checks holds no reader
permit and lasts at most five milliseconds before the roundtrip rechecks its condition.
When the compositor stops answering, a waiting roundtrip on one thread leaves
`open_window` on another thread free to enforce its deadline.
`SurfaceSession::roundtrip`, `outputs`, `global_interfaces` and `surface_session` have no deadline
of their own. The client's registry lock is still held during each of the last three, so those run
one at a time.

Each caller retains its error variants when a Wayland connection fails. Refreshing the registry
for `global_interfaces` or `surface_session` returns `TestClientError::Registry`. A socket
failure in `open_window` or `dispatch_pending` returns `InputOutput`, which keeps the socket's
own error kind, such as `BrokenPipe` when the compositor is gone (T-1115). Output queries and
session roundtrips return `Dispatch` for transport failures.

An event queued for a proxy keeps its queue alive, and the queued event is kept by that queue in
turn, so an event that arrives after its queue was dropped would leak both. No late event reaches
an abandoned queue:

- A `SurfaceSession` creates its surfaces and buffers with object data that discards events
  (`ignored_events`), so `wl_surface.enter` and `wl_buffer.release` are never queued. Its other
  objects receive no events after the drop's roundtrip.
- Dropping the `TestClient` destroys the `xdg_toplevel`, `xdg_surface` and `wl_surface` of every
  window it opened and then its `xdg_wm_base`, before the window queue's last roundtrip. A
  `TestWindow` that outlives its client therefore no longer has a window on the compositor; its
  accessors keep returning the last values received.
- An output query destroys or releases every object it bound that can receive events before its
  queue is dropped.

`TestClient::outputs` binds every `wl_output` at version 4 together with its xdg-output object
(manager version 3), performs a second roundtrip, then destroys the xdg-output objects and their
manager, releases the outputs and flushes the connection.
Each `OutputDescription` holds the name, current mode, integer scale and logical position and
size. A value the compositor did not send stays empty or zero. The client bindings for
xdg-output come from `wayland-protocols`.

`TestClient::registry_states` is a test hook. It returns a weak reference to the state of the
client's registry and to the object data of these proxies, each of which an event queued for it
keeps alive: the `wl_shm` of each surface session, each `wl_buffer` a session commits, the
`wl_output` and `zxdg_output_v1` objects of each output query, and the `xdg_wm_base` and
`xdg_toplevel` of each opened window. The list is empty before the registry exists. A test can
check after dropping the sessions, windows and client that none of it is still alive.

`tests/output_queries.rs` and `tests/test_client.rs` run against their own small
`wayland-server` compositor in `tests/fake_compositor/`, because this crate may not depend on
`openlde_compositor`. It can add a second `wl_output`, announces the ARGB8888 and XRGB8888
formats when `wl_shm` is bound, configures an `xdg_toplevel` on its first commit without a
buffer and records the size, format and pixels of each committed buffer, keeping at most 16
unread. It answers `wl_surface.frame` after dispatching and accepts
`xdg_wm_base.create_positioner` and `xdg_surface.get_popup`. On request it sends late events:
a ping and a toplevel close, buffer releases or output updates. It also sends an output update
when an output is released.

## Main types and data flow

`TestClient` connects to a Wayland socket and reads advertised global names after a registry roundtrip. `SharedMemoryBuffer` validates its dimensions, allocates a memfd, fills it with the selected `Colour`, and exposes pixel reads for assertions. Connection, registry, I/O and invalid-dimension failures are returned as `TestClientError`.

`OutputCapture` takes a screenshot of an output the way a real client does, through `ext-image-copy-capture` (T-1056). `connect` opens its own connection and collects the `wl_output` descriptions through `OutputEvents`, which carries the registry global name inside each `OutputDescription` so a name always belongs to the global it was read from; `output_names` returns those names. `capture` binds the output at version 3 and the output source manager, the copy manager and `wl_shm` on a queue of its own, creates a source and a session for the named output, waits for the buffer size and shm formats, attaches a memfd `SharedMemoryBuffer` of that size in `argb8888` (or `xrgb8888` when that is all the output offers), asks for one frame with the whole buffer as damage and waits for `ready` or `failed`, then releases the `wl_output` with the other objects. The pixels are converted from little-endian BGRA to RGBA, `xrgb8888` getting alpha 255, and returned as an `ImageBuffer` the size of the output with no cursor drawn. A `failed` frame becomes an `InputOutput` error that names the reason; an unknown output name becomes a `NotFound` one. `OUTPUT_CAPTURE_DEADLINE`, 8 s, bounds the whole capture. `ImageBuffer::write_png` is public so a test can save the capture.

`ImageComparison` compares validated RGBA buffers by dimensions and per-channel
tolerance. It counts pixels that exceed the tolerance in any channel and
returns the smallest region containing those pixels if their count exceeds the
allowed maximum. `compare_with_file` decodes approved PNGs to RGBA. When an
output directory is configured, a mismatch writes the actual render and a
difference PNG. The difference spans the maximum width and height of the actual
and approved images, marking pixels that exceed the tolerance or appear in only
one image in magenta.

`TestWindow` also speaks the clipboard and the primary selection. When the client binds the seat it binds `wl_data_device_manager` and `zwp_primary_selection_device_manager_v1` too and creates one device for each; a missing global makes that selection silently inert. `set_selection` and `set_primary_selection` create a source that offers one mime type and set it with serial 0 (Smithay checks the keyboard focus, not the serial). The devices keep the latest offer in a `SelectionSlot` and the offered types are read back with `offered_mime_types` and `offered_primary_mime_types`. `receive_selection` and `receive_primary_selection` never block, because the source client is usually dispatched by the same thread: the first call sends the `receive` request with a pipe, and each call polls the pipe and returns `None` until the source has written and closed it, then returns the bytes once.

`TestClient::set_cursor_shape` and `hide_cursor` drive the pointer cursor of the window queue's seat (T-1020). The first creates a `wp_cursor_shape_device_v1` for the client's `wl_pointer`, sends `set_shape` with the latest pointer serial and destroys the device; the second sends `wl_pointer.set_cursor` with a null surface. Both end in a roundtrip, so the compositor has handled the request when the call returns, and both fail with `InputOutput` (a missing global) before a window was opened or when the compositor lacks `wp_cursor_shape_manager_v1`. The pointer must have entered a window first, because the compositor ignores cursor requests from clients without pointer focus. `CursorShape` lists only the shapes the tests use.

`TestClient::set_cursor_surface` gives the pointer a cursor surface of its own (T-1020, review round 1): it creates a `wl_surface`, attaches an 8 by 8 opaque white `Argb8888` buffer, sends `wl_pointer.set_cursor` with the latest pointer serial, requests `wl_surface.frame` and commits, then ends in a roundtrip. `cursor_frame_callback_done` reports whether the compositor has fired that frame callback; the flag is shared with no window, so it stays `false` when no cursor surface was set. The same preconditions as `set_cursor_shape` apply.

`TestClient::set_cursor_image` does the same with a `CursorImage`, whose builder takes the buffer size and the hotspot sent with `wl_pointer.set_cursor` (T-1132). It ends in two roundtrips, so the `wl_surface.enter` and `leave` events the compositor sends after handling the commit have arrived when the call returns. `cursor_outputs` names, in the order they were entered, the outputs whose `wl_surface.enter` the latest cursor surface received and has not left; it is empty when there is no cursor surface. The window queue binds every `wl_output` advertised when it starts, at version 4 at most, to learn these names, so an output connected later is not named.

`request_cursor_presentation_feedback` asks `wp_presentation` for feedback on the latest cursor surface, commits it and ends in a roundtrip; `cursor_presentation_feedback` returns the outcome, `None` while none has arrived (T-1132). The request fails with `InputOutput` when there is no cursor surface; without the `wp_presentation` global it asks for nothing.

`CursorImage::badge` takes an optional `CursorBadge`, whose builder takes a buffer size and a position (T-1132). `set_cursor_image` then gives the cursor surface a subsurface there, with an opaque white buffer, before it commits the cursor surface. `cursor_badge_outputs` names the outputs the badge of the latest cursor image entered and has not left, as `cursor_outputs` does for the cursor surface; it is empty for an image without a badge.

`TestClient::destroy_cursor_surface` destroys the `wl_surface` the latest `set_cursor_surface` or `set_cursor_image` created, without another `set_cursor`, so the client keeps the pointer focus and the compositor is left with a dead cursor surface (T-1101). It ends in a roundtrip and fails with an `InputOutput` error that names the cursor surface when none is left to destroy.

`TestClient::request_move` sends `xdg_toplevel.move` for a window with the client's seat and a serial the caller chooses, then ends in a roundtrip, so the compositor has handled the request when the call returns (T-1092). `latest_press_serial` returns the serial of the latest `wl_pointer.button` press the client received on any of its windows; it is kept apart from the shared latest serial because a press that raises a window is followed by a `wl_keyboard.enter` with a newer serial. Tests pass a current, a released or another window's press serial to check which move requests the compositor honours. `request_move` fails with `InputOutput` (a missing global) before a window was opened.

## Scenario files and the virtual machine runner

`Scenario::from_toml` parses a `tests/scenarios/<name>.toml` file (T-1059): `name`, `description`, `theme`, an `output` table with `width`, `height` and `scale`, and one `[[step]]` table per `Step`, in file order. The `action` key picks the variant: `launch` (`application`), `wait` (`duration_milliseconds`), `capture` (`name`, optional `expect_reference`, parsed but not yet compared), `signal` (`application`, `signal`) and `expect` (`property`, `equals`, which keeps its TOML type as an `ExpectedValue`, and an optional `within_milliseconds`, an unsigned integer that names how long the state may take to appear; any other type fails with `WrongType` naming the field, T-1178). Later tasks add steps. Every error but a syntax error carries the 1-based line of the step's `action` value, or of the offending field when its type is wrong: `UnknownAction` names the action, `MissingField` the field, `WrongType` the field. A `touchpad_swipe` after one with `release = false` fails with `SwipeWhileFingersHeld` carrying the line of the second swipe's `action` value, because the held fingers would still be down; a held swipe as the last swipe is allowed, since the guest stops the devices at the end. The check sits in `step_sequence.rs`, which folds the parsed steps and carries the held flag, so a typo is caught on the host before the virtual machine boots (T-1171).

`scenario_runner --image <qcow2> --scenario <toml> --output <directory>` is the host side, started by `scripts/run_vm_scenario <name> [--scenarios DIRECTORY]`, which builds `openlde` and `scenario_guest` first (`--build-only` only builds; `scripts/nightly`, described in `docs/testing/nightly.md`, uses both to run every scenario and report the probe numbers). `ScenarioRunner::run` stages the debug `openlde` (every launched application) and `scenario_guest` beside a copy of the scenario file in `target/debug/scenario-build-<name>` (hard links, copies when that fails), empties `<output>.partial/` (the guest writes there, and `<output>/` is not touched yet), starts two rootless `virtiofsd --sandbox=none` daemons (`openlde-build` read-only, `openlde-output` read-write) with their sockets in the runtime directory, and boots QEMU with `-smp 1`, the image's `vmlinuz` and `initrd`, the two `vhost-user-fs-pci` devices and a virtio-gpu of the scenario's output size, without `openlde.boot_test=1`. It polls the output share for a complete `results.toml` for up to 240 s and ends the machine, also when `try_wait` fails, as soon as it reads one (the guest's `systemctl poweroff` is only a courtesy: the image has no polkit, so an unprivileged session is refused), then prints one line per step: `ok`, `FAILED` with the expected and the actual value, or `not run` when the guest stopped earlier. The daemons are killed on every path (`Drop`). Once the guest's `results.toml` is read, the runner replaces `<output>/` with `<output>.partial/`; a run that ends before the guest reports (exit status 2) leaves `<output>/` as the last good run left it and keeps `<output>.partial/` for diagnosis. Exit status 0 means every step passed, 1 that a step or expectation failed, 2 that the machine ended or timed out without leaving results; the last 30 serial lines accompany that message.

`scenario_guest <scenario.toml> <output directory>` is the guest side. The `tester` session on `tty1` starts it from `~/.bash_profile` when `/mnt/build/scenario_guest` and `/mnt/build/scenario.toml` exist and no `results.toml` is there yet, so a respawned login cannot run the scenario twice. `GuestAgent::run` performs the steps in order. `launch` starts `/mnt/build/<application>` with its output in `/mnt/output/<application>.log`; `wait` sleeps; `capture` waits for the socket `$XDG_RUNTIME_DIR/openlde-<pid>` of the running `openlde` process (not the last launched one, so a capture after `launch foot` still works; without a running `openlde` it fails with "capture needs a running openlde"), captures the first output through `OutputCapture` and writes `/mnt/output/<name>.png`; `signal` sends the named signal (`TERM`, `INT`, `HUP`, `KILL`, `USR1`, `USR2`) and waits up to 20 s; the process stays among the running ones until it has been reaped, so one that ignores the signal past the deadline is reported as a failure and is still killed at the end; a reaped process leaves them and its exit code is remembered (-1 after a death by signal). `expect` records what the guest sees, never judges it. Without `within_milliseconds` it observes once. With it the guest observes, and while the observation differs from the expected value and the deadline has not passed it sleeps 100 ms and observes again, then records the last observation (`GuestSession::observe_until`), so a loaded host makes a run slower, not red. The expected value is the one the host judges against: `resolve` in `expectation_check.rs` turns `background` into the theme's colour, and the guest calls the same function with the theme of the staged scenario; the runner does not pass resolved values, so a resolve error leaves the symbolic value in the guest, which then waits the full deadline before the host reports the same error. A `frame_*` property with a deadline captures again before each observation, a failed capture is recorded as the observation (its error text) and retried until the deadline, and it writes the last capture to `<name>.png`, where `<name>` is the `capture` step directly before the expectation, or `expect_<step number>` (1-based) when there is none; `capture` steps stay for frames meant for the human, and `wait` stays for a fixed pause. The properties: `guest_device_exists` (the path, or `missing`), `active_session_user` and `active_session_seat` (from `loginctl` for the seat's active session), `frame_size` (`WIDTHxHEIGHT`), `frame_uniform_colour` (`#rrggbb` when every pixel of the last capture is identical, else `mixed`), `process_exit_code`, and `console_active` (whether `kbd_mode` reports a text keyboard mode on the console; it observes the keyboard mode, not the display mode `KDGETMODE`, which needs an `ioctl` and so `unsafe`, therefore a compositor that restores one mode but not the other would pass). The agent writes the observations, the number of completed steps and the first failure to `results.toml.partial` and renames it to `results.toml`, so the host never reads an empty or half-written report (the share creates and fills a file in two requests); it kills what is still running and calls `systemctl poweroff`. `openlde` starts without options, which resolves to the DRM backend on the console; the guest needs `libegl1` for it, so the image package list names it.

The declared `output` of a scenario is the size of the frame the capture returns, which is the mode the compositor lights divided by its automatic scale (ADR-0043: the largest mode the connector lists that the kernel accepts, scale `min(width / 1920, height / 1080)` rounded to a quarter). The `xres` and `yres` of QEMU's `virtio-gpu-gl-pci` only decide which mode the kernel flags as preferred; the guest lists the same standard modes after it for every size, so no setting makes a small size the largest. Measured in T-1059 with `init=/bin/sh` and `modprobe virtio_gpu`: with `edid=on` (the default) `/sys/class/drm/card0-Virtual-1/modes` lists the preferred `xres`x`yres`, then 5120x2160, 4096x2160, 3840x2160 (three times), 1920x1440, 2560x1080, 1856x1392, 1792x1344, 2048x1152, 1920x1200, 1920x1080 (twice), 1600x1200, 1680x1050, 1400x1050, 1280x1024, 1440x900, 1280x960, 1360x768, 1280x768, 1024x768, 800x600, 640x480 (twice); with `edid=off` the largest is 4096x2160. The compositor lights 5120x2160 at 50 Hz, where ADR-0043 gives scale 2 (`min(5120 / 1920, 2160 / 1080)`), so the frame is 2560x1080 logical pixels and the scenarios declare `output = { width = 2560, height = 1080, scale = 2.0 }` and `frame_size = "2560x1080"`. QEMU passes the declared size as `xres` and `yres`.

The host compares. `frame_uniform_colour = "background"` stands for the desktop background of the theme the scenario declares: `light` and `dark` map to `ColourScheme::Light` and `Dark` and the colour is `DesktopTokens::for_scheme(scheme).background()` formatted as lower-case `#rrggbb` by one helper in `expectation_check.rs`, any other theme name is reported as an unsupported theme. The `theme` field does not configure the session, it says which scheme the scenario expects; the session follows `ColourScheme::DEFAULT` (dark) until T-2004. The crate depends on `openlde_theme` (Q-0090, answer A), so the check holds no colour literal and cannot drift from the session (T-1175). Host tests in `expectation_check/tests.rs` cover the branches without a virtual machine: the theme's dark colour passes for `dark` and fails for `light`, its light colour passes for `light`, a mismatch names both colours, `sepia` fails naming `unsupported theme "sepia"`, and the source of the check holds neither colour as text.

## Nested session harness

`NestedSession` starts `openlde --nested` for tests. `NestedSession::builder()` takes the binary path, the
host's socket path, the runtime directory and optionally a socket name, never a compositor type, and `start`
returns the running session. A `socket_name` set on the builder is passed as `--socket`; after `start` the
method `socket_name` returns the name the session announced on its standard output. `terminate` sends SIGTERM
and waits at most `EXIT_DEADLINE` for the exit status; a session that has already exited is not signalled, its
status is returned, so calling `terminate` twice is safe. `wait_for_exit(deadline)` sends no signal and waits
for the session to end by itself, for example after its host went away (T-1086), and returns `TimedOut` when
it is still alive. `standard_error` returns what the session wrote to standard error, at most the last
64 KiB that `CapturedProcess` keeps. It waits up to `EXIT_DEADLINE` for the pipe to close, so call it
after the session has exited; for a session that still runs it returns what has arrived by then, and
before `start` it returns an empty string. Dropping a running session kills it. The acceptance tests
live in `crates/session/tests/nested_session.rs` (T-1015, Q-0029), where the headless host and the test client
may both be used. `start` runs `openlde --nested` with the host socket as `WAYLAND_DISPLAY`, a state
directory inside the runtime directory and software GL, then waits at most 20 seconds for its
`WAYLAND_DISPLAY=<name>` line (`NoAnnouncement` otherwise). A helper thread keeps reading the standard output
so the session never meets a closed pipe. `terminate` returns `TimedOut` when the session is still alive after
that deadline.

## Process tests

`runtime_directory(prefix)` makes an ADR-0026 runtime directory for a test: a temporary directory whose name
starts with the prefix, under `XDG_RUNTIME_DIR`, or under the system temporary directory when that is unset.
`wait_for_exit(child, deadline)` polls the child until the deadline and then calls `try_wait` exactly once
more before it returns `None` (ADR-0027), so a test process that was descheduled past the deadline still sees
a child that exited in time. The session and compositor tests that start `openlde` or a headless compositor
use these two helpers instead of their own copies (T-1095); the session tests' `runtime_directory_support`
module is a thin wrapper that only fixes their prefix. The nested session's `terminate` waits through
`wait_for_exit` too, so it reports `TimedOut` only for a child that was still alive after the final check, and
the nested compositor tests (`nested_drop`, `nested_resize`) take their runtime directory from
`runtime_directory` and let its `TempDir` remove it (T-1096).

When the final check of `wait_for_exit` still finds the child alive, it writes a report to standard error
before it returns `None` (T-1117), so the caller has not killed the child yet and `cargo test` shows the
report with the failure. `NestedSession::terminate` waits through the same function. The report has one
line per entry of `/proc/<pid>/task` with the thread's `comm`, `wchan` and the `State`, `SigPnd`, `ShdPnd`
and `SigBlk` values of its `status` (`ShdPnd` belongs to the process, the other masks to the thread). These
are plain reads, without ptrace or root. A file that cannot be read, for example because its thread has just
ended, is named as unreadable and the rest of the report is still printed.

`process_runtime_directory(parent, name)` creates `parent/name-<process id>` and returns its path
(T-1115). Only its own test, `two_processes_of_one_test_binary_get_different_runtime_directories` in
`tests/runtime_directory.rs`, uses it now: every other test takes its runtime directory from
`runtime_directory`, whose `TempDir` removes it. It stays because that test shares its file with
`a_window_that_cannot_map_reports_the_real_error`, and a test file is not changed to remove it. The
directories are not removed; `cargo clean` removes them with the target directory. The suffix takes at
most 8 bytes, and a socket path may have at most 107, so keep the names short.
The compositor tests do not use it (T-1134): their `temporary_compositor` module holds a
`runtime_directory` for as long as the compositor runs, so the directory is removed with the
fixture. The cursor tests write their fixture cursor theme into a `runtime_directory` too, one per
test and process, so two copies of `cursor.rs` do not rewrite each other's theme files (T-1116).

`CapturedProcess::start(command)` starts a child for a process test (T-1120) and `child` gives
access to it; dropping it kills and reaps the child. It pipes the child's standard error, so a
session never writes to the file `scripts/check` collects test output in: such a write can wait
for the disk in uninterruptible sleep, where not even SIGKILL ends the process. The tests start
`openlde` and the nested test binaries through it or through `NestedSession`, which starts its
child the same way; `no_process_test_starts_openlde_outside_the_capturing_helper` fails when a
test file that does so calls `spawn` or `status` on a command.

A thread drains the pipe into memory, never to disk, and keeps the last 64 KiB, so a talkative
child never blocks on a full pipe. Dropping the process prints that tail, if there is any, with
`eprintln!`: the test harness captures it and shows it only when the test fails. It prints on
every drop because a session can be dropped before the test panics, for example inside
`NestedSession::start`.

A process the child started, such as a terminal, can hold the pipe open after the child is gone
(T-1121). The child is therefore the leader of its own process group. After the child has exited
or been killed and reaped, so its own exit status is unchanged, the drop waits
`STANDARD_ERROR_DEADLINE` for the drain thread to finish. If it has not finished and `poll` on
the read end shows the pipe is already closed (`POLLHUP`), only the drain was slow: the drop
waits up to `EXIT_DEADLINE` for the drain to finish before reading the text, sends no kill and
reports no holder (T-1124). Otherwise the drop sends `SIGKILL` to the group and prints
`process group <id> still held the standard error pipe; killed`. It then waits
`STANDARD_ERROR_DEADLINE` once more; if the drain has still not finished and `POLLHUP` is set, it
waits up to `EXIT_DEADLINE` for the drain to finish, while if `POLLHUP` is still unset, a holder
that left the group is still holding the pipe, and the drop reports that a process outside the
group still holds it and prints what has arrived. A process of the group that closed or redirected
standard error is not killed.

Because the child sits in its own process group, a signal sent to the test's process group such as
Ctrl-C (`SIGINT`) does not reach it directly (T-1124). Each `CapturedProcess` therefore also starts
a `GroupGuardian` (`/bin/sh` in its own process group with a piped standard input and null
standard output and error). Ctrl-C in the moment between the two spawns leaves the child unguarded.
If the test binary dies without running `Drop`, the guardian's standard
input hits end of file and it kills the child's process group with `SIGKILL`. On a normal `Drop`,
after pipe-holder cleanup finishes, the drop writes `ok` to the guardian's standard input and
reaps it so it exits without signalling the group.

`CapturedProcess::start_with_drain_delay(command, delay)` is a test hook that delays the drain
thread by `delay` before copying, so tests can observe dropping a closed pipe whose drain has not
finished yet (T-1124).

`every_spawned_command_in_test_code_sets_its_standard_error` fails when a `Command::new` in a
test directory or in this crate's sources neither goes through `CapturedProcess::start` nor sets
`.stderr(` in the same statement.

`TestBinaryRun` runs the current test binary again in a child process (T-1119). The builder takes
the `marker_variable` that tells the child its role and the `marker_value` (default `1`). With a
`test_name` the child runs only that test (`--exact`); a binary with its own `main`
(`harness = false`) leaves it out. `--nocapture` is always passed, because libtest would otherwise
keep what the child prints with `println!` from its parent; `include_ignored` and
`single_threaded` add `--include-ignored` and `--test-threads=1`. `removed_environment` is applied
before `environment` and the marker. `wrapper` is a command put in front of the binary, for example
`env --block-signal=USR1`, `working_directory` sets the child's directory and
`pipe_standard_input` pipes its standard input.

`run` waits for the child and returns its whole `Output`; both streams are collected in memory, so
nothing is written to the file `scripts/check` collects test output in, and the standard error is
not cut to a tail. It sets no deadline and no process group. `announced_path(announcement)` runs the
child the same way and returns the rest of the first standard output line after `announcement`, or
`None` when no line has it; it does not look at the exit status. The announcement need not start the
line, because with `--nocapture` and one test thread libtest's `test <name> ... ` precedes it.

`start` returns the running child as a `CapturedProcess` with its standard output piped, for a test
that signals the child or talks to it; the caller reads that pipe when the child prints more than
it holds. `TestBinaryRun::read_announced_line(output, announcement, deadline)` waits at most
`deadline` for a line of such a pipe that contains `announcement` and returns the whole line. It
closes its end of the pipe once it has found the line.

## Deadlines

`deadlines.rs` holds every bound on a wait for another process (T-1111, ADR-0039). A wait returns
as soon as its condition holds, so a wide bound costs nothing on an idle machine. The values are
twice the maximum measured under load, rounded up
(`docs/research/exit-deadlines-under-load.md`). `EXIT_DEADLINE`, 4 s, bounds the wait for
`openlde` to exit after SIGTERM: the session tests pass it to `wait_for_exit`, and
`NestedSession::terminate` uses it. `OPEN_WINDOW_DEADLINE`, 4 s, bounds `open_window`;
`tests/window_timeouts.rs` expects it to give up there, plus a margin of 500 ms. The crate-private
commit, popup and release deadlines take the same value. The crate-private `OUTPUT_CAPTURE_DEADLINE`, 8 s, bounds a whole `OutputCapture::capture` (T-1056). The crate-private
`STANDARD_ERROR_DEADLINE`, 250 ms, is not such a measured bound: `CapturedProcess` waits it at
most twice when the pipe stays open, after the child is already reaped, so that dropping stays
under one second (T-1121). Once `POLLHUP` shows the pipe is closed, the drop waits up to
`EXIT_DEADLINE` for the drain thread to finish so output is not lost under load (T-1124). The compositor tests and the session's
`nested_startup.rs` bound their event and window waits with `OPEN_WINDOW_DEADLINE` too;
`no_test_support_module_declares_its_own_event_timeout` fails when a test declares its own
(T-1115).

Virtual input (T-1060): the steps `type_text`, `key` and `touchpad_swipe` become `Step::TypeText`,
`Step::Key` and `Step::TouchpadSwipe`. `InputScript::from_step` turns one of them into
`TimedInputEvent`s (an offset in microseconds and an evdev type, code and value) without touching a
device or a clock; `InputScriptError` names what it cannot deliver: the character or key name it cannot map, a key the virtual keyboard does not declare, a finger count outside one to five, or a swipe that leaves the touchpad. The guest agent
creates the virtual keyboard and touchpad through `/dev/uinput` before its first step and plays the
events at their offsets: each frame sleeps until its offset and is written with `emit`, which adds
the `SYN_REPORT`. The `evdev` crate (Apache-2.0 or MIT) supplies the `VirtualDevice` builder, so the
crate holds no `unsafe`. Device creation sits in the `GuestSession` as a `Result`; a scenario without
input steps still runs when `/dev/uinput` is not writable, and an input step then fails with the
creation error.

Text maps through the US layout only (`character_keys.rs`); a shifted character is wrapped in
`KEY_LEFTSHIFT`, `\n` is Enter, `\t` is Tab. Key names come from the evdev `KEY_*` constants parsed
from the upper-cased name (`enter`, `f5`, `pageup`), with `return` and `escape` as aliases; the
modifiers are `ctrl`, `alt`, `shift` and `super`. A chord presses its modifiers in order, taps the
key and releases the modifiers in reverse. Keys are spaced 10 ms apart. The keyboard declares the
codes 1 to `LAST_KEY` (248, `virtual_keyboard.rs`); `named_key` compares against the same constant, so a
name above it (`fn`, `KEY_FN` is 0x1d0) fails with `UndeclaredKey` carrying the name as written
instead of the kernel dropping the event (T-1171).

A swipe (`swipe_script.rs`) lands the fingers in the first frame, 15 mm apart around the pad
centre, then moves them together in frames every 10 ms; the last frame sits at the duration. The
distance is converted from libinput's normalised units (1000 per inch) to touchpad units
(`delta × 25.4 / 1000 × 40`, rounded) and each frame moves by the remaining distance divided by the
frames left, so rounding never drifts. `SwipePlan` checks the start and the end of every finger against the declared axes, 0..=4000 horizontally and 0..=2800 vertically; positions in between lie on the line. A swipe that leaves the pad fails with `SwipeLeavesTouchpad` carrying the fingers and the deltas, and so does a delta too large for touchpad units, instead of the kernel or libinput dropping the events. `release = true` adds one frame with every tracking id -1 and
the touch and tool buttons up, 10 ms after the duration. `VIRTUAL_TOUCHPAD` describes the pad:
100 mm by 70 mm at 40 units per millimetre, five slots; the guest agent creates it with
`INPUT_PROP_POINTER`, `INPUT_PROP_BUTTONPAD`, `BTN_TOUCH`, `BTN_TOOL_FINGER` to `BTN_TOOL_QUINTTAP`
and `BTN_LEFT`, so libinput reports its size in millimetres.

`stage_build` copies only the launched applications the build directory holds (`openlde`, not
`foot`); for each launched application missing from the build the host prints one line saying the guest looks
for it on `PATH`. `compositor_socket_name` gives `openlde-<pid>` to both the launch and the capture. `launch` starts `/mnt/build/<application>` when that file exists, otherwise
`<application>` from `PATH`, with `WAYLAND_DISPLAY=openlde-<pid>` of the running `openlde` for every other application.
The guest observations `output_file:<name>` (the trimmed content of `/mnt/output/<name>`, or
`missing`) and `touchpad_size_millimetres` (the `Size:` line of `libinput list-devices` for the
device `openlde virtual touchpad`, as `100x70`) back the `type_in_terminal` scenario.
The guest observation `process_running:<name>` is `true` when some `/proc/<pid>/comm` equals
`<name>` and `false` otherwise; the `open_terminal` scenario uses it to see that the shortcut
started `foot`. `/proc/<pid>/comm` holds at most 15 bytes, so a longer name cannot match: the
observation is then the text `name longer than 15 bytes cannot match /proc/<pid>/comm`, not
`false`. The guest has `LANG=C.UTF-8` (`/etc/default/locale` and the tester's `.bash_profile`),
which Debian ships without the `locales` package.

## Boundaries

- May depend on: `openlde_configuration`. The graph is enforced from `tools/code_style_check/allowed_dependencies.toml`.
- Built in: M1 (headless and nested), M1/M3 (virtual machine scenarios).

## Public interface

Generated by `cargo run -q -p code_style_check -- --print-interface end_to_end_testing`; `scripts/check` fails when it no longer matches the code.

```public-interface
anchor.rs: enum Anchor { None, Top, Bottom, Left, Right, TopLeft, BottomLeft, TopRight, BottomRight }
captured_process.rs: impl CapturedProcess: fn child(&mut self) -> &mut Child
captured_process.rs: impl CapturedProcess: fn start(command: &mut Command) -> InputOutputResult<Self>
captured_process.rs: impl CapturedProcess: fn start_with_drain_delay(command: &mut Command, delay: Duration,) -> InputOutputResult<Self>
captured_process.rs: struct CapturedProcess
colour.rs: impl Colour: fn opaque(red: u8, green: u8, blue: u8) -> Self
colour.rs: impl Colour: fn with_alpha(self, alpha: u8) -> Self
colour.rs: struct Colour
comparison_outcome.rs: enum ComparisonOutcome { Match, SizeMismatch{ actual:(u32, u32), approved:(u32, u32), }, Mismatch{ differing_region: Rectangle, differing_pixels: usize, } }
constraint_adjustment.rs: enum ConstraintAdjustment { None, SlideX, SlideY, FlipX, FlipY, ResizeX, ResizeY }
cursor_badge.rs: struct CursorBadge
cursor_image.rs: struct CursorImage
cursor_shape.rs: enum CursorShape { Default, Text }
deadlines.rs: const EXIT_DEADLINE: Duration
deadlines.rs: const OPEN_WINDOW_DEADLINE: Duration
decoration_mode.rs: enum DecorationMode { ServerSide, ClientSide }
decoration_preference.rs: enum DecorationPreference { ServerSide, ClientSide, NoPreference, NotNegotiated }
expected_value.rs: enum ExpectedValue { Text(String), Integer(i64), Float(f64), Boolean(bool) }
gravity.rs: enum Gravity { None, Top, Bottom, Left, Right, TopLeft, BottomLeft, TopRight, BottomRight }
guest_agent.rs: impl GuestAgent: fn new(output_directory: PathBuf) -> Self
guest_agent.rs: impl GuestAgent: fn power_off(&self) -> InputOutputResult<()>
guest_agent.rs: impl GuestAgent: fn run(&self, scenario_path: &Path) -> InputOutputResult<()>
guest_agent.rs: struct GuestAgent
image_buffer.rs: impl ImageBuffer: fn from_rgba(width: u32, height: u32, rgba_bytes: Vec<u8>,) -> Result<Self, ImageComparisonError>
image_buffer.rs: impl ImageBuffer: fn write_png(&self, path: &Path) -> Result<(), ImageComparisonError>
image_buffer.rs: struct ImageBuffer
image_comparison.rs: impl ImageComparison: fn compare(&self, actual: &ImageBuffer, approved: &ImageBuffer) -> ComparisonOutcome
image_comparison.rs: impl ImageComparison: fn compare_with_file(&self, actual: &ImageBuffer, approved_path: &Path,) -> Result<ComparisonOutcome, ImageComparisonError>
image_comparison.rs: struct ImageComparison
image_comparison_error.rs: enum ImageComparisonError { InputOutput(InputOutputError), Decode(DecodingError), Encode(EncodingError), InvalidPixels, InvalidFileName }
input_script.rs: impl InputScript: fn from_step(step: &Step) -> Result<Self, InputScriptError>
input_script.rs: struct InputScript
input_script.rs: struct InputScript.events: Vec<TimedInputEvent>
input_script_error.rs: enum InputScriptError { UnmappedCharacter(char), UnknownKey(String), UnsupportedFingerCount(u8), UndeclaredKey(String), SwipeLeavesTouchpad{ fingers: u8, delta_x: f64, delta_y: f64, } }
lib.rs: use anchor::Anchor
lib.rs: use captured_process::CapturedProcess
lib.rs: use colour::Colour
lib.rs: use comparison_outcome::ComparisonOutcome
lib.rs: use constraint_adjustment::ConstraintAdjustment
lib.rs: use cursor_badge::CursorBadge
lib.rs: use cursor_image::CursorImage
lib.rs: use cursor_shape::CursorShape
lib.rs: use deadlines::EXIT_DEADLINE
lib.rs: use deadlines::OPEN_WINDOW_DEADLINE
lib.rs: use decoration_mode::DecorationMode
lib.rs: use decoration_preference::DecorationPreference
lib.rs: use expected_value::ExpectedValue
lib.rs: use gravity::Gravity
lib.rs: use guest_agent::GuestAgent
lib.rs: use image_buffer::ImageBuffer
lib.rs: use image_comparison::ImageComparison
lib.rs: use image_comparison_error::ImageComparisonError
lib.rs: use input_script::InputScript
lib.rs: use input_script_error::InputScriptError
lib.rs: use nested_session::NestedSession
lib.rs: use nested_session_error::NestedSessionError
lib.rs: use output_capture::OutputCapture
lib.rs: use output_description::OutputDescription
lib.rs: use output_size::OutputSize
lib.rs: use pointer_event::PointerEvent
lib.rs: use popup_request::PopupRequest
lib.rs: use presentation_feedback::PresentationFeedback
lib.rs: use process_waiting::wait_for_exit
lib.rs: use rectangle::Rectangle
lib.rs: use resize_edge::ResizeEdge
lib.rs: use runtime_directory::process_runtime_directory
lib.rs: use runtime_directory::runtime_directory
lib.rs: use scenario::Scenario
lib.rs: use scenario_error::ScenarioError
lib.rs: use scenario_runner::ScenarioRunner
lib.rs: use shared_memory_buffer::SharedMemoryBuffer
lib.rs: use step::Step
lib.rs: use surface_session::SurfaceSession
lib.rs: use test_binary_run::TestBinaryRun
lib.rs: use test_client::TestClient
lib.rs: use test_client_error::TestClientError
lib.rs: use test_popup::TestPopup
lib.rs: use test_subsurface::TestSubsurface
lib.rs: use test_surface::TestSurface
lib.rs: use test_window::TestWindow
lib.rs: use timed_input_event::TimedInputEvent
lib.rs: use touchpad_description::TouchpadDescription
lib.rs: use virtual_touchpad::VIRTUAL_TOUCHPAD
lib.rs: use window_request::WindowRequest
nested_session.rs: impl NestedSession: fn socket_name(&self) -> &str
nested_session.rs: impl NestedSession: fn standard_error(&self) -> String
nested_session.rs: impl NestedSession: fn start(self) -> Result<Self, NestedSessionError>
nested_session.rs: impl NestedSession: fn terminate(&mut self) -> Result<ExitStatus, NestedSessionError>
nested_session.rs: impl NestedSession: fn wait_for_exit(&mut self, deadline: Duration) -> Result<ExitStatus, NestedSessionError>
nested_session.rs: struct NestedSession
nested_session_error.rs: enum NestedSessionError { InputOutput(InputOutputError), NotRunning, NoAnnouncement, TimedOut }
output_capture.rs: impl OutputCapture: fn capture(&self, output_name: &str) -> Result<ImageBuffer, TestClientError>
output_capture.rs: impl OutputCapture: fn connect(socket_path: &Path) -> Result<Self, TestClientError>
output_capture.rs: impl OutputCapture: fn output_names(&self) -> Vec<String>
output_capture.rs: struct OutputCapture
output_description.rs: impl OutputDescription: fn logical_position(&self) ->(i32, i32)
output_description.rs: impl OutputDescription: fn logical_size(&self) ->(i32, i32)
output_description.rs: impl OutputDescription: fn mode(&self) ->(i32, i32, i32)
output_description.rs: impl OutputDescription: fn name(&self) -> &str
output_description.rs: impl OutputDescription: fn scale(&self) -> i32
output_description.rs: struct OutputDescription
output_size.rs: struct OutputSize
output_size.rs: struct OutputSize.height: u32
output_size.rs: struct OutputSize.scale: f64
output_size.rs: struct OutputSize.width: u32
pointer_event.rs: enum PointerEvent { Enter{ x: f64, y: f64 }, Leave, Motion{ x: f64, y: f64 }, Button{ button: u32, pressed: bool }, Axis{ horizontal: f64, vertical: f64 } }
popup_request.rs: impl PopupRequest: fn anchor(&self) -> Anchor
popup_request.rs: impl PopupRequest: fn anchor_rectangle(&self) -> Rectangle
popup_request.rs: impl PopupRequest: fn colour(&self) -> Colour
popup_request.rs: impl PopupRequest: fn constraint_adjustment(&self) -> ConstraintAdjustment
popup_request.rs: impl PopupRequest: fn grab(&self) -> bool
popup_request.rs: impl PopupRequest: fn gravity(&self) -> Gravity
popup_request.rs: impl PopupRequest: fn size(&self) ->(u32, u32)
popup_request.rs: impl PopupRequest: fn window_geometry(&self) -> Option<Rectangle>
popup_request.rs: struct PopupRequest
presentation_feedback.rs: enum PresentationFeedback { Presented{ refresh_nanoseconds: u32 }, Discarded }
process_waiting.rs: fn wait_for_exit(child: &mut Child, deadline: Duration,) -> InputOutputResult<Option<ExitStatus>>
rectangle.rs: struct Rectangle
rectangle.rs: struct Rectangle.height: u32
rectangle.rs: struct Rectangle.width: u32
rectangle.rs: struct Rectangle.x: u32
rectangle.rs: struct Rectangle.y: u32
resize_edge.rs: enum ResizeEdge { Top, Bottom, Left, TopLeft, BottomLeft, Right, TopRight, BottomRight }
runtime_directory.rs: fn process_runtime_directory(parent: &Path, name: &str) -> InputOutputResult<PathBuf>
runtime_directory.rs: fn runtime_directory(prefix: &str) -> InputOutputResult<TempDir>
scenario.rs: impl Scenario: fn from_toml(text: &str) -> Result<Self, ScenarioError>
scenario.rs: struct Scenario
scenario.rs: struct Scenario.description: String
scenario.rs: struct Scenario.name: String
scenario.rs: struct Scenario.output: OutputSize
scenario.rs: struct Scenario.steps: Vec<Step>
scenario.rs: struct Scenario.theme: String
scenario_error.rs: enum ScenarioError { Syntax(String), UnknownAction{ line: usize, action: String }, MissingField{ line: usize, field: String }, WrongType{ line: usize, field: String }, SwipeWhileFingersHeld{ line: usize } }
scenario_runner.rs: impl ScenarioRunner: fn run(&self) -> InputOutputResult<bool>
scenario_runner.rs: struct ScenarioRunner
shared_memory_buffer.rs: impl SharedMemoryBuffer: fn fill(&self, area: Rectangle, colour: Colour) -> Result<(), TestClientError>
shared_memory_buffer.rs: impl SharedMemoryBuffer: fn new(width: u32, height: u32, colour: Colour) -> Result<Self, TestClientError>
shared_memory_buffer.rs: impl SharedMemoryBuffer: fn pixel_at(&self, x: u32, y: u32) -> Option<Colour>
shared_memory_buffer.rs: struct SharedMemoryBuffer
step.rs: enum Step { Launch{ application: String, }, Wait{ duration_milliseconds: u64, }, Capture{ name: String, expect_reference: Option<PathBuf>, }, Signal{ application: String, signal: String, }, Expect{ property: String, equals: ExpectedValue, within_milliseconds: Option<u64>, }, TypeText{ text: String, }, Key{ chord: String, }, TouchpadSwipe{ fingers: u8, delta_x: f64, delta_y: f64, duration_milliseconds: u64, release: bool, } }
surface_session.rs: impl SurfaceSession: fn commit_buffer(&self, surface: &TestSurface, buffer: &SharedMemoryBuffer,) -> Result<(), TestClientError>
surface_session.rs: impl SurfaceSession: fn create_subsurface(&self, parent: &TestSurface) -> TestSubsurface
surface_session.rs: impl SurfaceSession: fn create_surface(&self) -> TestSurface
surface_session.rs: impl SurfaceSession: fn roundtrip(&mut self) -> Result<(), TestClientError>
surface_session.rs: struct SurfaceSession
test_binary_run.rs: impl TestBinaryRun: fn announced_path(&self, announcement: &str) -> InputOutputResult<Option<PathBuf>>
test_binary_run.rs: impl TestBinaryRun: fn read_announced_line(output: ChildStdout, announcement: &str, deadline: Duration,) -> Option<String>
test_binary_run.rs: impl TestBinaryRun: fn run(&self) -> InputOutputResult<Output>
test_binary_run.rs: impl TestBinaryRun: fn start(&self) -> InputOutputResult<CapturedProcess>
test_binary_run.rs: struct TestBinaryRun
test_client.rs: impl TestClient: fn answer_held_configure(&mut self, window: &TestWindow, shortfall:(i32, i32),) -> Result<(i32, i32), TestClientError>
test_client.rs: impl TestClient: fn attach_single_pixel_buffer(&self, surface: &TestSurface, colour: Colour,) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn commit_window_geometry(&mut self, window: &TestWindow, size:(i32, i32),) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn commit_window_size(&mut self, window: &TestWindow, size:(u32, u32),) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn connect(socket_path: &Path) -> Result<Self, TestClientError>
test_client.rs: impl TestClient: fn cursor_badge_outputs(&self) -> Vec<String>
test_client.rs: impl TestClient: fn cursor_frame_callback_done(&self) -> bool
test_client.rs: impl TestClient: fn cursor_outputs(&self) -> Vec<String>
test_client.rs: impl TestClient: fn cursor_presentation_feedback(&self) -> Option<PresentationFeedback>
test_client.rs: impl TestClient: fn destroy_cursor_surface(&mut self) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn dispatch_pending(&mut self) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn global_interfaces(&self) -> Result<Vec<String>, TestClientError>
test_client.rs: impl TestClient: fn hide_cursor(&mut self) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn keyboard_leave_count(&self) -> usize
test_client.rs: impl TestClient: fn keymap_text(&self) -> Option<String>
test_client.rs: impl TestClient: fn latest_press_serial(&self) -> u32
test_client.rs: impl TestClient: fn open_window(&mut self, request: &WindowRequest) -> Result<TestWindow, TestClientError>
test_client.rs: impl TestClient: fn outputs(&self) -> Result<Vec<OutputDescription>, TestClientError>
test_client.rs: impl TestClient: fn registry_states(&self) -> Vec<Weak<dyn Any + Send + Sync>>
test_client.rs: impl TestClient: fn request_cursor_presentation_feedback(&mut self) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_decoration_mode(&mut self, window: &TestWindow, mode: DecorationMode,) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_fullscreen(&mut self, window: &TestWindow) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_fullscreen_on(&mut self, window: &TestWindow, output_name: &str,) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_maximize(&mut self, window: &TestWindow) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_move(&mut self, window: &TestWindow, serial: u32,) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_remaximize(&mut self, window: &TestWindow) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_resize(&mut self,(window, serial):(&TestWindow, u32), edge: ResizeEdge,) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_unfullscreen(&mut self, window: &TestWindow) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn request_unmaximize(&mut self, window: &TestWindow) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn set_cursor_image(&mut self, image: CursorImage) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn set_cursor_shape(&mut self, shape: CursorShape) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn set_cursor_surface(&mut self) -> Result<(), TestClientError>
test_client.rs: impl TestClient: fn surface_session(&self) -> Result<SurfaceSession, TestClientError>
test_client.rs: struct TestClient
test_client_error.rs: enum TestClientError { InputOutput(InputOutputError), Connection(ConnectError), Registry(GlobalError), InvalidDimensions, Binding(BindError), Dispatch(DispatchError) }
test_popup.rs: impl TestPopup: fn configured_rectangle(&self) -> Option<Rectangle>
test_popup.rs: impl TestPopup: fn dismissed(&self) -> bool
test_popup.rs: impl TestPopup: fn open_popup(&self, request: &PopupRequest) -> Result<Self, TestClientError>
test_popup.rs: impl TestPopup: fn pointer_events(&self) -> Vec<PointerEvent>
test_popup.rs: impl TestPopup: fn received_keys(&self) -> Vec<(u32, bool)>
test_popup.rs: impl TestPopup: fn reposition(&self, request: &PopupRequest) -> Result<(), TestClientError>
test_popup.rs: struct TestPopup
test_subsurface.rs: impl TestSubsurface: fn set_position(&self, position:(i32, i32))
test_subsurface.rs: impl TestSubsurface: fn surface(&self) -> &TestSurface
test_subsurface.rs: struct TestSubsurface
test_surface.rs: impl TestSurface: fn commit(&self)
test_surface.rs: impl TestSurface: fn set_viewport_destination(&self,(width, height):(u32, u32),) -> Result<(), TestClientError>
test_surface.rs: impl TestSurface: fn set_viewport_source(&self, source: Rectangle) -> Result<(), TestClientError>
test_surface.rs: struct TestSurface
test_window.rs: impl TestWindow: fn close_requested(&self) -> bool
test_window.rs: impl TestWindow: fn configured_decoration_mode(&self) -> Option<DecorationMode>
test_window.rs: impl TestWindow: fn configured_fullscreen(&self) -> bool
test_window.rs: impl TestWindow: fn configured_maximized(&self) -> bool
test_window.rs: impl TestWindow: fn frame_callback_done(&self) -> bool
test_window.rs: impl TestWindow: fn hold_configures(&self)
test_window.rs: impl TestWindow: fn initial_fullscreen_size(&self) -> Option<(i32, i32)>
test_window.rs: impl TestWindow: fn is_configured_resizing(&self) -> bool
test_window.rs: impl TestWindow: fn latest_configure_size(&self) -> Option<(i32, i32)>
test_window.rs: impl TestWindow: fn maximized_configures(&self) -> Vec<bool>
test_window.rs: impl TestWindow: fn offered_mime_types(&self) -> Vec<String>
test_window.rs: impl TestWindow: fn offered_primary_mime_types(&self) -> Vec<String>
test_window.rs: impl TestWindow: fn open_popup(&self, request: &PopupRequest) -> Result<TestPopup, TestClientError>
test_window.rs: impl TestWindow: fn pointer_events(&self) -> Vec<PointerEvent>
test_window.rs: impl TestWindow: fn presentation_feedback(&self) -> Option<PresentationFeedback>
test_window.rs: impl TestWindow: fn receive_primary_selection(&self, mime_type: &str) -> Option<Vec<u8>>
test_window.rs: impl TestWindow: fn receive_selection(&self, mime_type: &str) -> Option<Vec<u8>>
test_window.rs: impl TestWindow: fn received_keys(&self) -> Vec<(u32, bool)>
test_window.rs: impl TestWindow: fn request_frame_callback(&self)
test_window.rs: impl TestWindow: fn request_presentation_feedback(&self)
test_window.rs: impl TestWindow: fn set_maximum_size(&self, size:(i32, i32))
test_window.rs: impl TestWindow: fn set_minimum_size(&self, size:(i32, i32))
test_window.rs: impl TestWindow: fn set_primary_selection(&self, mime_type: &str, bytes: &[u8])
test_window.rs: impl TestWindow: fn set_selection(&self, mime_type: &str, bytes: &[u8])
test_window.rs: impl TestWindow: fn surface(&self) -> TestSurface
test_window.rs: struct TestWindow
timed_input_event.rs: struct TimedInputEvent
timed_input_event.rs: struct TimedInputEvent.code: u16
timed_input_event.rs: struct TimedInputEvent.event_type: u16
timed_input_event.rs: struct TimedInputEvent.offset_microseconds: u64
timed_input_event.rs: struct TimedInputEvent.value: i32
touchpad_description.rs: impl TouchpadDescription: fn maximum_x(&self) -> i32
touchpad_description.rs: impl TouchpadDescription: fn maximum_y(&self) -> i32
touchpad_description.rs: struct TouchpadDescription
touchpad_description.rs: struct TouchpadDescription.height_millimetres: i32
touchpad_description.rs: struct TouchpadDescription.name: &'static str
touchpad_description.rs: struct TouchpadDescription.slot_count: u8
touchpad_description.rs: struct TouchpadDescription.units_per_millimetre: i32
touchpad_description.rs: struct TouchpadDescription.width_millimetres: i32
virtual_touchpad.rs: const VIRTUAL_TOUCHPAD: TouchpadDescription
window_request.rs: impl WindowRequest: fn application_identifier(&self) -> &str
window_request.rs: impl WindowRequest: fn colour(&self) -> Colour
window_request.rs: impl WindowRequest: fn decoration(&self) -> DecorationPreference
window_request.rs: impl WindowRequest: fn height(&self) -> u32
window_request.rs: impl WindowRequest: fn opaque_buffer(&self) -> bool
window_request.rs: impl WindowRequest: fn title(&self) -> &str
window_request.rs: impl WindowRequest: fn width(&self) -> u32
window_request.rs: impl WindowRequest: fn window_geometry(&self) -> Option<Rectangle>
window_request.rs: struct WindowRequest
```
