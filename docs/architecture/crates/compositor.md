# Crate `compositor` (`openlde_compositor`)

Owns Smithay state, Wayland protocols, outputs and rendering. Everything that touches Smithay lives here. The workspace pins Smithay to the ADR-0004 master revision and enables the M1 Wayland frontend, desktop, winit, EGL, GL and pixman features.

## Responsibilities

- Wayland globals and handlers: core, xdg-shell, layer-shell, xdg-activation, xdg-decoration, presentation-time, fractional-scale, viewporter, linux-dmabuf, ext-image-copy-capture, ext-session-lock and more.
- Backends: DRM/KMS with libinput and libseat, and the nested winit backend for development.
- Render list: client surfaces plus one texture layer per shell surface, with damage tracking and direct scanout.
- Never blocks: slow work is sent to the services runtime and comes back as a channel message.

## Main types and data flow

The headless compositor (`Compositor`, returning `RunningCompositor`) binds an absolute Wayland socket and runs Smithay core, shared memory and xdg-shell globals on its own calloop thread. A calloop channel wakes the thread for shutdown; joining it releases the socket. Startup and loop failures currently map to `CompositorError::Unavailable`. Smithay-facing state stays inside this crate; the window management model uses `WindowIdentifier` and `WindowRecord` rather than Smithay types.

`RunningCompositor::surface_snapshots` returns copies (`SurfaceSnapshot`) of the tracked surfaces: identifier, committed buffer size, parent identifier and offset from the parent. A root surface has no parent and the offset `(0, 0)`. Requests travel over a calloop channel; the compositor copies its committed surface state into the reply. Surface identifiers remain stable for the lifetime of each surface. Buffer sizes use Smithay’s logical coordinates, accounting for buffer scale and transform. Smithay retains committed buffers and releases them when replaced, removed or the surface is destroyed.

`RunningCompositor::toplevel_snapshots` returns one `ToplevelSnapshot` for each live xdg toplevel, in creation order: title, application identifier, whether it is mapped and its size. A title or application identifier the client never set is the empty string. A toplevel is mapped while its surface holds a committed buffer, and its size is that buffer's logical size, `(0, 0)` while unmapped; window geometry set by the client is not applied yet. The list is Smithay's `XdgShellState::toplevel_surfaces`, so destroying the toplevel removes it. The initial configure answers the client's first commit: `new_toplevel` adds a post-commit hook to the surface, once per surface, which sends the configure if none was sent. A maximize or fullscreen request before that commit therefore sends nothing; afterwards each is answered with a configure that changes no state. `wm_capabilities` lists nothing, because no window menu, maximize, fullscreen or minimize is implemented; a task that implements one adds it to `XdgShellState::new_with_capabilities`. Popups are ignored. Remapping after a commit that removes the buffer has no test.

The internal `WindowRegistry` holds the `WindowList` from `openlde_window_management` and maps each listed `WindowIdentifier` to its Smithay `ToplevelSurface`. `CompositorHandler::commit` updates it after Smithay has taken the buffer: the first commit that leaves a toplevel with a buffer adds it on top of the list, and a commit that removes the buffer, destroying the toplevel, or destroying its `wl_surface` while the toplevel object is still alive removes it together with its geometry. Identifiers are never reused, so a toplevel that maps again gets a new one and a new position. `Placement` chooses the position once, at mapping, from the buffer's logical size, the usable area of the output at `(0, 0)` and a cascade step of 32; later size changes do not update the geometry. Without an output the window is listed with no geometry; when the first output connects, the waiting windows are placed bottom to top, each from the size of the buffer it holds then.

`RunningCompositor::window_list_snapshot` returns the records bottom to top with their state, and `RunningCompositor::window_geometry` returns the geometry of a listed window, `None` for any other identifier. The snapshot copies the records stored in `WindowList`. `XdgShellHandler::title_changed` and `app_id_changed` pass the new names of a listed toplevel to `WindowList::rename`, which keeps the stacking order; a change before mapping is picked up when the record is added.

The window list places waiting records as a batch. It builds the set of occupied origins once
and adds each newly placed window to that set before placing the next one.

`Compositor` also takes a `HeadlessOutput` (default 640 by 480 at scale 1.0) and an RGBA `background_colour` (default opaque black). Width and height are physical pixels. `RunningCompositor::render_frame` asks the compositor thread, over the same request channel as the snapshots, to draw the output with Smithay's pixman renderer into an `Abgr8888` offscreen image, whose bytes are in RGBA order, and returns a copy as a `CapturedFrame`. `CapturedFrame::pixel_at` returns `None` outside the frame. The internal `OffscreenOutput` creates the renderer and image for each request, so nothing is allocated unless a frame is asked for. The frame holds only the background colour, written as configured; surfaces are not drawn and the scale has no effect yet. Width and height must each be from 1 to 16384 pixels; any other size maps to `CompositorError::Unavailable` before any Pixman call. Pixman readback of an empty image aborts the process in debug builds, and an edge of 32767 returns a frame of transparent black instead of the background colour, because Pixman addresses pixels in 16.16 fixed point. The limit of 16384 stays well below that. Any renderer failure maps to the same error. At the largest size each pixel buffer is 1 GiB. The render target is released as soon as it has been copied out of Pixman, so at most two buffers are live at once, and the capture is reserved with `Vec::try_reserve_exact`, whose failure also maps to `CompositorError::Unavailable` instead of aborting the process.

`Compositor` takes `outputs`, a list of `OutputRecord` values; by default there is one 1920 by 1080 output at scale 1.0 named `HEADLESS-1` with `OutputIdentifier` 0. Each record becomes a `wl_output` global, and `OutputManagerState` adds xdg-output. `RunningCompositor::connect_output` sends a record to the compositor thread, which adds the global and flushes the clients, so a connected client learns of it without sending anything first. The internal `OutputRegistry` places the records left to right with `OutputLayout` from `openlde_window_management`, which is the source of each logical position, and maps each Smithay `Output` to its `OutputIdentifier`. The mode is the record's pixel size at a fixed 60000 mHz, the transform is normal, and the physical size is unknown. `wl_output.scale` is the record's scale rounded up, while the xdg-output logical size is the pixel size divided by the exact scale and rounded. A record whose identifier is already connected, whose name is empty, holds anything but ASCII letters, digits and dashes, or equals the name of a connected output, whose name makes the description too long for the wire, whose scale or size gives no positive logical size, whose scale rounded up does not fit `i32`, or whose pixel size does not fit `i32` is refused with `CompositorError::Unavailable`; at start this makes `start_headless` fail. Names are checked before the record reaches the layout or gets a global: xdg-output limits `zxdg_output_v1.name` to those characters (which also keeps out NUL, whose serialisation would panic the compositor thread), and both protocols require output names to be unique. A Wayland event is at most 4096 bytes, which leaves 4083 bytes for a lone string after the header, length, terminating NUL and padding. The longest string sent is the description Smithay generates from the make, model and name, so the length of that description is what is limited. Disconnecting and changing an output are not implemented. These outputs are independent of the offscreen `HeadlessOutput` below.

## Boundaries

- May depend on: `openlde_window_management`, `openlde_input`, `openlde_shell_interface`, `openlde_application_launch`, `openlde_theme`, `openlde_configuration`. The graph is enforced from `tools/code_style_check/allowed_dependencies.toml`. Its tests may also use `openlde_end_to_end_testing`, as a dev-dependency only.
- Built in: M1 onward.
- Smithay is pinned to the ADR-0004 master revision with the M1 Wayland frontend, desktop, winit, EGL, GL and pixman features. DRM, GBM and libinput features arrive with T-1041 and T-1042.

## Public interface

Generated by `cargo run -q -p code_style_check -- --print-interface compositor`; `scripts/check` fails when it no longer matches the code.

```public-interface
captured_frame.rs: impl CapturedFrame: fn height(&self) -> u32
captured_frame.rs: impl CapturedFrame: fn pixel_at(&self, x: u32, y: u32) -> Option<[u8 ; 4]>
captured_frame.rs: impl CapturedFrame: fn width(&self) -> u32
captured_frame.rs: struct CapturedFrame
compositor.rs: impl Compositor: fn start_headless(self) -> Result<RunningCompositor, CompositorError>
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
running_compositor.rs: impl RunningCompositor: fn render_frame(&self) -> Result<CapturedFrame, CompositorError>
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
