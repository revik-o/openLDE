use std::collections::{BTreeMap, HashMap, HashSet};
use std::mem::take;
use std::sync::mpsc::Sender;

use bon::Builder;
use openlde_window_management::{
    OutputIdentifier, OutputLayout, OutputRecord, Rectangle, WindowIdentifier, WindowRecord,
};
use smithay::delegate_dispatch2;
use smithay::desktop::{PopupGrab, PopupManager};
use smithay::input::keyboard::Keycode;
use smithay::input::{Seat, SeatState};
use smithay::reexports::calloop::LoopSignal;
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::WmCapabilities;
use smithay::reexports::wayland_server::backend::{ClientData, ObjectId};
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use smithay::reexports::wayland_server::{Client, DisplayHandle};
use smithay::utils::{Clock, ClockSource, Logical, Monotonic, Point, Serial};
use smithay::wayland::compositor::{CompositorClientState, CompositorState};
use smithay::wayland::cursor_shape::CursorShapeManagerState;
use smithay::wayland::output::OutputManagerState;
use smithay::wayland::presentation::PresentationState;
use smithay::wayland::selection::data_device::DataDeviceState;
use smithay::wayland::selection::primary_selection::PrimarySelectionState;
use smithay::wayland::selection::{SelectionSource, SelectionTarget};
use smithay::wayland::shell::xdg::XdgShellState;
use smithay::wayland::shell::xdg::decoration::XdgDecorationState;
use smithay::wayland::shm::ShmState;
use smithay::wayland::single_pixel_buffer::SinglePixelBufferState;
use smithay::wayland::viewporter::ViewporterState;

use crate::capture::ImageCapture;
use crate::drm_syncobj::DrmSyncobj;
use crate::headless_screens::HeadlessScreens;
use crate::host_following::HostChange;
use crate::input_action::InputAction;
use crate::linux_dmabuf::LinuxDmabuf;
use crate::offscreen_output::OffscreenOutput;
use crate::output_registry::OutputRegistry;
use crate::pointer_cursor::PointerCursor;
use crate::pointer_handling::Focus;
use crate::pointer_visibility::PointerVisibility;
use crate::recent_press::RecentPress;
use crate::retired_outputs::RetiredOutputs;
use crate::shadow_textures::ShadowTextures;
use crate::shortcut_actions::{FrameObserver, TerminalLauncher};
use crate::title_bar_worker::PaintedTitleBar;
use crate::title_bars::TitleBars;
use crate::window_open_timing::WindowOpenTimings;
use crate::window_registry::{TitleBarTarget, WindowRegistry};
use crate::{CapturedFrame, CompositorError, SurfaceIdentifier, SurfaceSnapshot, ToplevelSnapshot};

const SEAT_NAME: &str = "seat0";

pub(crate) type StateAction =
    Box<dyn FnOnce(&mut HeadlessState) -> Result<(), CompositorError> + Send>;

pub(crate) enum CompositorRequest {
    Input(InputAction, Sender<Result<(), CompositorError>>),
    SurfaceSnapshots(Sender<Vec<SurfaceSnapshot>>),
    ToplevelSnapshots(Sender<Vec<ToplevelSnapshot>>),
    RenderFrame(Sender<Result<CapturedFrame, CompositorError>>),
    Perform(StateAction, Sender<Result<(), CompositorError>>),
    PresentOutput(OutputIdentifier, Sender<Result<(), CompositorError>>),
    FailFrames(OutputIdentifier, u32, Sender<Result<(), CompositorError>>),
    WindowListSnapshot(Sender<Vec<WindowRecord>>),
    WindowGeometry(WindowIdentifier, Sender<Option<Rectangle>>),
    WindowFrame(String, Sender<Option<Rectangle>>),
    ScanoutCandidate(OutputIdentifier, Sender<Option<String>>),
    ResizeToplevel(String, (i32, i32), Sender<Result<(), CompositorError>>),
    ChangeHost(HostChange, Sender<Result<(), CompositorError>>),
    PauseSession(Sender<Result<(), CompositorError>>),
    ActivateSession(Sender<Result<(), CompositorError>>),
}

#[derive(Builder)]
pub(crate) struct HeadlessState {
    pub(crate) compositor: CompositorState,
    pub(crate) shell: XdgShellState,
    #[builder(default)]
    pub(crate) popups: PopupManager,
    pub(crate) popup_grab: Option<PopupGrab<Self>>,
    pub(crate) shared_memory: ShmState,
    #[builder(default)]
    pub(crate) linux_dmabuf: LinuxDmabuf,
    #[builder(default)]
    pub(crate) syncobj: DrmSyncobj,
    pub(crate) image_capture: ImageCapture,
    pub(crate) data_device: DataDeviceState,
    pub(crate) primary_selection: PrimarySelectionState,
    pub(crate) surfaces: HashMap<WlSurface, SurfaceIdentifier>,
    pub(crate) next_identifier: u64,
    pub(crate) offscreen: OffscreenOutput,
    pub(crate) display: DisplayHandle,
    pub(crate) seat_state: SeatState<Self>,
    pub(crate) seat: Seat<Self>,
    pub(crate) pointer_location: Option<Point<f64, Logical>>,
    pub(crate) cursor: PointerCursor,
    #[builder(default)]
    pub(crate) cursor_frame_pending: bool,
    pub(crate) pointer_focus: Option<Focus>,
    pub(crate) selection_focus: Option<Client>,
    #[builder(default)]
    pub(crate) known_selection_devices: HashSet<ObjectId>,
    #[builder(default)]
    pub(crate) published_selections: Vec<(SelectionTarget, SelectionSource)>,
    #[builder(default)]
    pub(crate) due_initial_configures: Vec<WlSurface>,
    #[builder(default)]
    pub(crate) pressed_buttons: BTreeMap<u32, Serial>,
    #[builder(default)]
    pub(crate) recent_press: RecentPress,
    pub(crate) title_bar_hover: Option<TitleBarTarget>,
    pub(crate) title_bar_press: Option<TitleBarTarget>,
    #[builder(default)]
    pub(crate) outputs: OutputRegistry,
    #[builder(default)]
    pub(crate) retired_outputs: RetiredOutputs,
    #[builder(default)]
    connected_before: bool,
    pub(crate) dragged_window: Option<WindowIdentifier>,
    pub(crate) windows: WindowRegistry,
    #[builder(default)]
    pub(crate) open_timings: WindowOpenTimings,
    pub(crate) title_bars: TitleBars,
    #[builder(default)]
    pub(crate) shadows: ShadowTextures,
    #[builder(default)]
    waiting_renders: Vec<Sender<Result<CapturedFrame, CompositorError>>>,
    pub(crate) clock: Clock<Monotonic>,
    #[builder(default)]
    pub(crate) session_paused: bool,
    #[builder(default)]
    pub(crate) swallowed_keys: HashSet<Keycode>,
    pub(crate) open_terminal: Option<TerminalLauncher>,
    pub(crate) frame_observer: Option<FrameObserver>,
    pub(crate) loop_signal: Option<LoopSignal>,
    #[builder(default)]
    pub(crate) headless_screens: HeadlessScreens,
    pub(crate) failure: Option<CompositorError>,
}

impl HeadlessState {
    pub(crate) fn new(
        display: &DisplayHandle,
        offscreen: OffscreenOutput,
        title_bars: TitleBars,
    ) -> Self {
        OutputManagerState::new_with_xdg_output::<Self>(display);
        let mut seat_state = SeatState::new();
        let mut seat = seat_state.new_wl_seat(display, SEAT_NAME);
        seat.add_pointer();
        PresentationState::new::<Self>(display, Monotonic::ID as u32);
        CursorShapeManagerState::new::<Self>(display);
        XdgDecorationState::new::<Self>(display);
        ViewporterState::new::<Self>(display);
        SinglePixelBufferState::new::<Self>(display);
        Self::builder()
            .display(display.clone())
            .seat_state(seat_state)
            .seat(seat)
            .cursor(PointerCursor::load())
            .compositor(CompositorState::new_v6::<Self>(display))
            .shell(XdgShellState::new_with_capabilities::<Self>(
                display,
                [WmCapabilities::Maximize, WmCapabilities::Fullscreen],
            ))
            .shared_memory(ShmState::new::<Self>(display, vec![]))
            .image_capture(ImageCapture::new(display))
            .data_device(DataDeviceState::new::<Self>(display))
            .primary_selection(PrimarySelectionState::new::<Self>(display))
            .surfaces(HashMap::new())
            .next_identifier(0)
            .windows(WindowRegistry::builder().build())
            .title_bars(title_bars)
            .offscreen(offscreen)
            .clock(Clock::new())
            .build()
    }

    pub(crate) fn connect_output(&mut self, record: OutputRecord) -> Result<(), CompositorError> {
        if !self.connected_before && !self.offscreen.matches(&record) {
            return Err(CompositorError::Unavailable);
        }
        let (identifier, name) = (record.identifier, record.name.clone());
        self.outputs.connect(&self.display, record)?;
        self.connected_before = true;
        self.follow_primary_capture();
        self.bring_back_windows();
        self.return_windows(identifier, name);
        self.cover_fullscreen_windows();
        self.place_waiting_windows();
        self.announce_changes()
    }

    pub(crate) fn announce_changes(&mut self) -> Result<(), CompositorError> {
        self.refresh_pointer_focus();
        self.refresh_surface_outputs();
        self.display
            .flush_clients()
            .map_err(|_| CompositorError::Unavailable)
    }

    pub(crate) fn follow_output(&mut self, record: OutputRecord) -> Result<(), CompositorError> {
        let changed = record.identifier;
        let held = self.outputs.windows_by_output(&self.windows);
        self.outputs.reconfigure(record)?;
        self.windows.follow_layout(held, (changed, &self.outputs));
        self.cover_fullscreen_windows();
        self.place_waiting_windows();
        self.announce_changes()
    }

    pub(crate) fn answer(&mut self, request: CompositorRequest) {
        match request {
            CompositorRequest::Input(action, reply) => {
                respond(&reply, self.apply_input(action).map(|_shortcut| ()));
            }
            CompositorRequest::Perform(action, reply) => respond(&reply, action(self)),
            CompositorRequest::PresentOutput(identifier, reply) => {
                respond(&reply, self.present_output(identifier));
            }
            CompositorRequest::FailFrames(identifier, count, reply) => {
                respond(&reply, self.fail_frames(identifier, count));
            }
            CompositorRequest::SurfaceSnapshots(reply) => respond(&reply, self.surface_snapshots()),
            CompositorRequest::ToplevelSnapshots(reply) => {
                respond(&reply, self.toplevel_snapshots());
            }
            CompositorRequest::RenderFrame(reply) => {
                self.waiting_renders.push(reply);
                self.answer_waiting_renders();
            }
            CompositorRequest::WindowListSnapshot(reply) => {
                respond(&reply, self.windows.snapshot());
            }
            CompositorRequest::WindowGeometry(identifier, reply) => {
                respond(&reply, self.windows.geometry(identifier));
            }
            CompositorRequest::WindowFrame(title, reply) => {
                respond(&reply, self.windows.frame_titled(&title));
            }
            CompositorRequest::ScanoutCandidate(identifier, reply) => {
                respond(&reply, self.scanout_candidate_title(identifier));
            }
            CompositorRequest::ResizeToplevel(title, size, reply) => {
                respond(&reply, self.resize_toplevel(&title, size));
            }
            CompositorRequest::ChangeHost(change, reply) => {
                respond(&reply, self.change_host(change));
            }
            CompositorRequest::PauseSession(reply) => respond(&reply, self.pause_session()),
            CompositorRequest::ActivateSession(reply) => respond(&reply, self.activate_session()),
        }
    }

    pub(crate) fn refresh_title_bars(&mut self, painted: Option<PaintedTitleBar>) {
        painted
            .into_iter()
            .for_each(|painted| self.title_bars.receive(painted));
        self.title_bars
            .request(self.windows.title_bar_keys(self.title_bar_hover));
        self.answer_waiting_renders();
    }

    fn answer_waiting_renders(&mut self) {
        if self.title_bars.settled() {
            take(&mut self.waiting_renders)
                .into_iter()
                .for_each(|reply| {
                    let _ = reply.send(self.render_offscreen(PointerVisibility::Shown));
                });
            self.answer_pending_captures();
        }
    }

    pub(crate) fn render_offscreen(
        &mut self,
        pointer: PointerVisibility,
    ) -> Result<CapturedFrame, CompositorError> {
        let advertised = self.outputs.primary_area(OutputLayout::logical_geometry);
        let (frame, states) = self.with_scene(pointer, |offscreen, scene| {
            offscreen.render(scene, advertised)
        })?;
        self.send_primary_frame_feedback(&states);
        Ok(frame)
    }
}

fn respond<Reply>(reply: &Sender<Reply>, value: Reply) {
    let _ = reply.send(value);
}

#[derive(Default)]
pub(crate) struct HeadlessClient {
    pub(crate) compositor: CompositorClientState,
}

impl ClientData for HeadlessClient {}
delegate_dispatch2!(HeadlessState);
