# Crate `compositor` (`openlde_compositor`)

Owns Smithay state, Wayland protocols, outputs and rendering. Everything that touches Smithay lives here. The workspace pins Smithay to the ADR-0004 master revision and enables the M1 Wayland frontend, desktop, winit, EGL, GL and pixman features.

## Responsibilities

- Wayland globals and handlers: core, xdg-shell, layer-shell, xdg-activation, xdg-decoration, presentation-time, fractional-scale, viewporter, linux-dmabuf, ext-image-copy-capture, ext-session-lock and more.
- Backends: DRM/KMS with libinput and libseat, and the nested winit backend for development.
- Render list: client surfaces plus one texture layer per shell surface, with damage tracking and direct scanout.
- Never blocks: slow work is sent to the services runtime and comes back as a channel message.

## Main types and data flow

The headless compositor (`Compositor`, returning `RunningCompositor`) binds an absolute Wayland socket and runs Smithay core, shared memory, seat and xdg-shell globals on its own calloop thread. A calloop channel wakes the thread for shutdown; joining it releases the socket. Startup and loop failures currently map to `CompositorError::Unavailable`. Smithay-facing state stays inside this crate; the window management model uses `WindowIdentifier` and `WindowRecord` rather than Smithay types.

`RunningCompositor::surface_snapshots` returns copies (`SurfaceSnapshot`) of the tracked surfaces: identifier, committed buffer size, parent identifier and offset from the parent. A root surface has no parent and the offset `(0, 0)`. Requests travel over a calloop channel; the compositor copies its committed surface state into the reply. Surface identifiers remain stable for the lifetime of each surface. Buffer sizes use Smithay’s logical coordinates, accounting for buffer scale and transform. Smithay retains committed buffers and releases them when replaced, removed or the surface is destroyed.

`RunningCompositor::toplevel_snapshots` returns one `ToplevelSnapshot` for each live xdg toplevel, in creation order: title, application identifier, whether it is mapped and its size. A title or application identifier the client never set is the empty string. A toplevel is mapped while its surface holds a committed buffer, and its size is that buffer's logical size, `(0, 0)` while unmapped; window geometry set by the client is not applied yet. The list is Smithay's `XdgShellState::toplevel_surfaces`, so destroying the toplevel removes it. The initial configure answers the client's first commit: `new_toplevel` adds a post-commit hook to the surface, once per surface, which sends the configure if none was sent. A maximize or fullscreen request before that commit therefore sends nothing; afterwards each is answered with a configure that changes no state. `wm_capabilities` lists nothing, because no window menu, maximize, fullscreen or minimize is implemented; a task that implements one adds it to `XdgShellState::new_with_capabilities`. Popups are ignored. Remapping after a commit that removes the buffer has no test.

The internal `WindowRegistry` holds the `WindowList` from `openlde_window_management` and maps each listed `WindowIdentifier` to its Smithay `ToplevelSurface`. `CompositorHandler::commit` updates it after Smithay has taken the buffer: the first commit that leaves a toplevel with a buffer adds it on top of the list, and a commit that removes the buffer, destroying the toplevel, or destroying its `wl_surface` while the toplevel object is still alive removes it together with its geometry. Identifiers are never reused, so a toplevel that maps again gets a new one and a new position. `Placement` chooses the position once, at mapping, from the buffer's logical size, the usable area of the output at `(0, 0)` and a cascade step of 32; later size changes do not update the geometry. Without an output the window is listed with no geometry; when the first output connects, the waiting windows are placed bottom to top, each from the size of the buffer it holds then.

`RunningCompositor::window_list_snapshot` returns the records bottom to top with their state, and `RunningCompositor::window_geometry` returns the geometry of a listed window, `None` for any other identifier. The snapshot copies the records stored in `WindowList`. `XdgShellHandler::title_changed` and `app_id_changed` pass the new names of a listed toplevel to `WindowList::rename`, which keeps the stacking order; a change before mapping is picked up when the record is added.

The window list places waiting records as a batch. It builds the set of occupied origins once
and adds each newly placed window to that set before placing the next one.

`Compositor` also takes an optional `HeadlessOutput` and an RGBA `background_colour` (default opaque black). Width and height are physical pixels. A `headless_output` is the advertised output at `(0, 0)`, the one windows are placed on: the two never differ. Without `outputs`, the default `HEADLESS-1` record takes its pixel size and scale. The first output to connect, from `outputs` at start or through `connect_output` later, must have exactly its pixel size and scale, or it is refused with `CompositorError::Unavailable` (at start `start_headless` fails); later outputs are not restricted. The capture has its pixel size, and windows and their surfaces are drawn at their logical positions and sizes multiplied by its scale. While no output is connected, the capture still has that size and shows only the background. Without a `headless_output`, each capture takes the logical size of the advertised output at `(0, 0)`, the one windows are placed on, at one pixel per logical unit, so that placed windows lie inside it; with the default outputs that is 1920 by 1080. With no output connected it is `HeadlessOutput::default`, 640 by 480 at scale 1.0. A change of capture size, as when the first output connects after a frame was drawn, replaces the `Canvas` and so damages the whole new frame. `RunningCompositor::render_frame` asks the compositor thread, over the same request channel as the snapshots, to draw the output with Smithay's pixman renderer into an `Abgr8888` offscreen image, whose bytes are in RGBA order, and returns a copy as a `CapturedFrame`. `CapturedFrame::pixel_at` returns `None` outside the frame. The internal `OffscreenOutput` allocates its renderer, image and `OutputDamageTracker` (the `Canvas`) at the first request and keeps them, so nothing is allocated unless a frame is asked for, and the image still holds the previous frame when the next one is drawn. The first frame is drawn with buffer age 0 and damages the whole output; later frames use age 1, redraw only what changed and report those regions in `CapturedFrame::damage`, in physical pixels. A frame without changes reports no damage and still holds the whole picture. A failed frame drops the `Canvas`, so the next request starts again with full damage. The background colour is written as configured.

The internal `render_list` function builds the render elements: the surface tree (the surface and its subsurfaces) of every listed window that has a geometry, topmost first, with the surface origin at the geometry's position multiplied by the capture's scale and rounded to whole pixels. The order and surfaces come from `WindowRegistry::placed_top_to_bottom`, which copies only the identifiers of the window list and looks each up in the registry's map. `WindowList` has no geometry lookup that avoids searching the list, so the registry keeps each window's origin beside its surface and fills it after placement. Placement is the only thing that sets geometry today; code that later moves a window must also update this origin. It takes any Smithay renderer that can import client buffers, so other backends can use it. The buffer is drawn at its own logical size times the capture's scale, which differs from the geometry after a client resizes. The window state is not looked at, and popups and xdg window geometry are not applied. The pixman renderer does not copy shared memory buffers: it reads the client's pool at each draw and remaps its pointer after a pool resize. A surface whose buffer cannot be imported is left out of the frame; a failure while drawing fails the whole frame.

Width and height must each be from 1 to 16384 pixels; any other size maps to `CompositorError::Unavailable` before any Pixman call. Pixman readback of an empty image aborts the process in debug builds, and an edge of 32767 returns a frame of transparent black instead of the background colour, because Pixman addresses pixels in 16.16 fixed point. The limit of 16384 stays well below that. A size of zero without `outputs` already fails in `start_headless`, because the advertised output derived from it is refused. Any renderer failure maps to the same error. At the largest size each pixel buffer is 1 GiB. The image stays allocated until the compositor stops; during a request it exists together with Pixman's readback copy and the capture, so at most three buffers are live at once. The capture is reserved with `Vec::try_reserve_exact`, whose failure also maps to `CompositorError::Unavailable` instead of aborting the process.

`Compositor` takes `outputs`, a list of `OutputRecord` values; by default there is one output named `HEADLESS-1` with `OutputIdentifier` 0, 1920 by 1080 at scale 1.0 unless a `headless_output` defines its size and scale. Each record becomes a `wl_output` global, and `OutputManagerState` adds xdg-output. `RunningCompositor::connect_output` sends a record to the compositor thread, which adds the global and flushes the clients, so a connected client learns of it without sending anything first. The internal `OutputRegistry` places the records left to right with `OutputLayout` from `openlde_window_management`, which is the source of each logical position, and maps each Smithay `Output` to its `OutputIdentifier`. The mode is the record's pixel size at a fixed 60000 mHz, the transform is normal, and the physical size is unknown. `wl_output.scale` is the record's scale rounded up, while the xdg-output logical size is the pixel size divided by the exact scale and rounded. A record whose identifier is already connected, whose name is empty, holds anything but ASCII letters, digits and dashes, or equals the name of a connected output, whose name makes the description too long for the wire, whose scale or size gives no positive logical size, whose scale rounded up does not fit `i32`, or whose pixel size does not fit `i32` is refused with `CompositorError::Unavailable`; at start this makes `start_headless` fail. Names are checked before the record reaches the layout or gets a global: xdg-output limits `zxdg_output_v1.name` to those characters (which also keeps out NUL, whose serialisation would panic the compositor thread), and both protocols require output names to be unique. A Wayland event is at most 4096 bytes, which leaves 4083 bytes for a lone string after the header, length, terminating NUL and padding. The longest string sent is the description Smithay generates from the make, model and name, so the length of that description is what is limited. Disconnecting and changing an output are not implemented.

## Keyboard

The compositor advertises one `wl_seat`, `seat0`, with a keyboard and a pointer (below) and no touch. `HeadlessState::add_keyboard` compiles the XKB keymap from the `keyboard_layout` of the `Compositor` builder before any client is served, with a repeat delay of 600 ms and a rate of 25 per second, which clients apply themselves. An empty `options` string means no options, not `XKB_DEFAULT_OPTIONS`. Rules and model are left to xkbcommon's defaults. A layout that does not compile, or a name holding a NUL character (which the xkbcommon binding would panic on), makes both start functions fail with `CompositorError::Unavailable`.

All input is an `InputAction`, applied by `HeadlessState::apply_input`, which then flushes the clients: a key (XKB key code, state and time), a pointer motion, button or axis frame, or the release of every key and button still held. `RunningCompositor::press_key` and `release_key` take evdev key codes, add the XKB offset of 8, stamp the monotonic time and return after the compositor thread has applied the action. Backends build the same actions from their events with `InputAction::from_backend`, which takes the keyboard, absolute pointer motion, button and axis events and ignores the rest. Every key is forwarded to the focused client; there are no compositor shortcuts yet.

## Pointer

The seat has a pointer. `RunningCompositor::move_pointer_to(x, y)` (logical output coordinates), `press_pointer_button` and `release_pointer_button` (evdev button codes) and `scroll(horizontal, vertical)` (continuous distance in logical units) are `InputAction`s like the keys, applied on the compositor thread. After each action the pointer sends `wl_pointer.frame`.

Hit testing is `HeadlessState::surface_under`: no surface when the point lies on no connected output, otherwise `WindowRegistry::placed_top_to_bottom` is walked and the first surface tree that contains the point wins, through Smithay's `under_from_surface_tree`, so subsurfaces and input regions count and the result agrees with what `render_list` draws. The surface-local coordinates a client sees are the point minus the surface origin. The xdg window geometry is not applied, as in rendering. A move that changes the surface sends leave and enter without a motion; a move within one surface sends motion.

Pressing a button holds the focus on that surface until every button is up (Smithay's click grab), so a drag keeps reporting to the surface it started on, also outside it. `HeadlessState` keeps the set of pressed buttons and the last pointer location. `refresh_pointer_focus` repeats the hit test at the last location and moves the focus if the surface under the cursor changed, so a click reaches the window that covers the cursor now. It runs when a window is placed, unmapped or destroyed, after every surface commit (which covers a new input region, buffer size or subsurface position under a stationary cursor), and when the last pressed button is released, because Smithay's click grab ends without restoring the focus. Until the first move the pointer has no focus. Clicking does not move keyboard focus (T-1019). `ReleaseHeld` releases pressed keys and buttons. Dropping `HeadlessState` also releases the buttons and clears the pointer focus, like the keyboard focus.

`scroll` sends a continuous axis event (`AxisSource::Continuous`) with a value for each non-zero direction. Cursor images that clients set are ignored.

Until the focus policy lands (T-1018, T-1019), the topmost window of the window list has keyboard focus: `focus_topmost_window` runs when a window enters or leaves the list, so the most recently mapped window gets the keys and focus falls to the next one down when it unmaps or is destroyed. With no listed window nothing is focused and keys reach no client. The fall back on unmap has no automated test.

Dropping `HeadlessState` clears the keyboard focus, so this happens on every way a compositor ends, headless or nested. Smithay hooks the destruction of the focused surface with a handle to the seat; left in place when the compositor stops under a connected client, it keeps the seat and its keymap file descriptor open for the rest of the process. No automated test covers this; it was probed with a headless compositor by counting the process's `smithay-keymap` descriptors after stopping.

## Nested backend

`Compositor::start_nested` opens a 1280 by 800 (logical) window titled `openLDE` in the host session with Smithay's winit backend and a `GlesRenderer`, and binds the socket. `RunningCompositor::run_until(shutdown)` then serves clients and draws until the shutdown event source fires or the host window closes. Nothing is served before `run_until`; clients that connect earlier wait in the socket's backlog. `outputs` and `headless_output` are not used: the one output, `NESTED-1`, takes the window's pixel size and the host's scale factor at start, and keeps that mode, scale and window placement for the whole run. When the host resizes or rescales the window, the whole output is drawn scaled to fit it, with its aspect ratio kept and anchored at the top left: the render scale is the output's scale times the smaller of the width and height ratios of window to output, so a placed client stays where it was on the output and stays in view. The rest of the window shows only the background colour: each render element is wrapped in a `CropRenderElement` that cuts it to the scaled bounds of `NESTED-1`, so a client that reaches past the output's edge is clipped there, and one wholly outside is left out. Making the output follow the host size, which means announcing a new mode and moving windows, is not implemented. Pointer input divides by the same fit factor: `HostView` (host window size, output size and scale) gives both the render scale and `output_location`, which turns a position in host window pixels into output logical coordinates. The nested event source keeps its own `HostView` up to date from the resize events; on a resize it maps the last pointer location back to host pixels with the old fit and moves the pointer to the same host pixel under the new fit, so the focus follows the new layout without a host motion event. A host position in the unused strip of the window lies on no output, so no window is under it.

winit requires the main thread and panics elsewhere, so there is no compositor thread: call `start_nested` and `run_until` on the main thread. winit allows one event loop per process, so a second start fails. The calloop loop, `!Send` because of the renderer, is parked in a thread-local of the starting thread, which keeps `RunningCompositor` `Send`. `run_until` or `stop` takes it from there; on another thread both return `CompositorError::Unavailable`. Dropping a nested `RunningCompositor` on the starting thread before `run_until` releases the socket, window and renderer, through the `ParkedBackend` guard it holds. Dropped on another thread, which cannot reach the thread-local, they stay until the starting thread ends. `run_until` on a headless compositor returns `CompositorError::Unavailable` and stops it. The snapshot, render and `connect_output` requests of a nested compositor return `CompositorError::Unavailable`, because the thread that would answer them is the caller.

`WinitEventLoop` is a calloop source. Its redraw events and the client dispatch send messages that the loop's per-iteration callback handles: client traffic and host resizes request a redraw, a redraw draws `render_list` through an `OutputDamageTracker` (transform `Flipped180`, as GL framebuffers are upside down) and swaps. The tracker is replaced when the window size changes. winit holds back redraws while the host owes a frame callback for the last swap, so the loop does not block in a swap on a host that stops drawing the window. This holds for a Wayland host; X11 hosts are untried. The window closing stops the loop. When the host connection is lost, calloop drops the winit source and a guard in its callback stops the loop, which counts as a normal end. A drawing failure ends `run_until` with `CompositorError::Unavailable`.

Host keyboard events go through the input path above. Only their key codes are used: the keymap is the one from the builder, not the host's layout. When the host window loses keyboard focus, every pressed key is released, because the host does not report the release of a key let go elsewhere. No automated test covers either; both were probed with a nested compositor inside a headless one.

Host pointer motion, buttons and scrolling go through the same path. Smithay's winit backend reports the pointer position in host physical pixels, unclamped, so motion maps through the render scale once and keeps negative positions during a drag at any host scale. Wheel steps give a value of 15 logical units per step and the v120 amount; touchpad scrolling gives the host's pixel distance divided by the render scale, and the finger lifting sends a stop. Smithay's winit backend reports neither the host cursor entering nor leaving the window (a click right after entering, without a motion, carries no position and is dropped until the first motion), so the entry coordinates and exit cannot be carried to the seat. A client keeps its last enter until the cursor moves onto the letterbox strip or another window; the cursor image stays the host's. When the host window loses keyboard focus, the pressed buttons are released together with the keys. No automated test covers the nested pointer; see the journal for the probe.

Not yet done: clients get no frame callbacks (T-1039), so a client that waits for them shows only its first frame.

## Boundaries

- May depend on: `openlde_window_management`, `openlde_input`, `openlde_shell_interface`, `openlde_application_launch`, `openlde_theme`, `openlde_configuration`. The graph is enforced from `tools/code_style_check/allowed_dependencies.toml`. Its tests may also use `openlde_end_to_end_testing`, as a dev-dependency only.
- Built in: M1 onward.
- Smithay is pinned to the ADR-0004 master revision with the M1 Wayland frontend, desktop, winit, EGL, GL and pixman features. DRM, GBM and libinput features arrive with T-1041 and T-1042.

## Public interface

Generated by `cargo run -q -p code_style_check -- --print-interface compositor`; `scripts/check` fails when it no longer matches the code.

```public-interface
captured_frame.rs: impl CapturedFrame: fn damage(&self) -> &[Rectangle]
captured_frame.rs: impl CapturedFrame: fn height(&self) -> u32
captured_frame.rs: impl CapturedFrame: fn pixel_at(&self, x: u32, y: u32) -> Option<[u8 ; 4]>
captured_frame.rs: impl CapturedFrame: fn width(&self) -> u32
captured_frame.rs: struct CapturedFrame
compositor.rs: impl Compositor: fn start_headless(self) -> Result<RunningCompositor, CompositorError>
compositor.rs: impl Compositor: fn start_nested(self) -> Result<RunningCompositor, CompositorError>
compositor.rs: struct Compositor
compositor_error.rs: enum CompositorError { Unavailable }
headless_output.rs: struct HeadlessOutput
headless_output.rs: struct HeadlessOutput.height: u32
headless_output.rs: struct HeadlessOutput.scale: f64
headless_output.rs: struct HeadlessOutput.width: u32
lib.rs: use captured_frame::CapturedFrame
lib.rs: use compositor::Compositor
lib.rs: use compositor_error::CompositorError
lib.rs: use headless_output::HeadlessOutput
lib.rs: use running_compositor::RunningCompositor
lib.rs: use surface_identifier::SurfaceIdentifier
lib.rs: use surface_snapshot::SurfaceSnapshot
lib.rs: use toplevel_snapshot::ToplevelSnapshot
running_compositor.rs: impl RunningCompositor: fn connect_output(&self, record: OutputRecord) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn move_pointer_to(&self, x: f64, y: f64) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn press_key(&self, keycode: u32) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn press_pointer_button(&self, button: u32) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn release_key(&self, keycode: u32) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn release_pointer_button(&self, button: u32) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn render_frame(&self) -> Result<CapturedFrame, CompositorError>
running_compositor.rs: impl RunningCompositor: fn run_until<Shutdown>(self, shutdown: Shutdown) -> Result<(), CompositorError> where Shutdown: EventSource<Ret =()> + 'static,
running_compositor.rs: impl RunningCompositor: fn scroll(&self, horizontal: f64, vertical: f64) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn socket_path(&self) -> &Path
running_compositor.rs: impl RunningCompositor: fn stop(self) -> Result<(), CompositorError>
running_compositor.rs: impl RunningCompositor: fn surface_snapshots(&self) -> Result<Vec<SurfaceSnapshot>, CompositorError>
running_compositor.rs: impl RunningCompositor: fn toplevel_snapshots(&self) -> Result<Vec<ToplevelSnapshot>, CompositorError>
running_compositor.rs: impl RunningCompositor: fn window_geometry(&self, identifier: WindowIdentifier,) -> Result<Option<Rectangle>, CompositorError>
running_compositor.rs: impl RunningCompositor: fn window_list_snapshot(&self) -> Result<Vec<WindowRecord>, CompositorError>
running_compositor.rs: struct RunningCompositor
surface_identifier.rs: struct SurfaceIdentifier
surface_snapshot.rs: impl SurfaceSnapshot: fn buffer_size(&self) -> Option<(i32, i32)>
surface_snapshot.rs: impl SurfaceSnapshot: fn identifier(&self) -> SurfaceIdentifier
surface_snapshot.rs: impl SurfaceSnapshot: fn offset(&self) ->(i32, i32)
surface_snapshot.rs: impl SurfaceSnapshot: fn parent(&self) -> Option<SurfaceIdentifier>
surface_snapshot.rs: struct SurfaceSnapshot
toplevel_snapshot.rs: impl ToplevelSnapshot: fn application_identifier(&self) -> &str
toplevel_snapshot.rs: impl ToplevelSnapshot: fn is_mapped(&self) -> bool
toplevel_snapshot.rs: impl ToplevelSnapshot: fn size(&self) ->(i32, i32)
toplevel_snapshot.rs: impl ToplevelSnapshot: fn title(&self) -> &str
toplevel_snapshot.rs: struct ToplevelSnapshot
```
