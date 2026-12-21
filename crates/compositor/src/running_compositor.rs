use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender as ReplySender, channel};
use std::time::Duration;

use bon::Builder;
use openlde_window_management::{
    OutputIdentifier, OutputRecord, Rectangle, WindowIdentifier, WindowRecord,
};
use smithay::backend::input::{ButtonState, KeyState};
use smithay::reexports::calloop::EventSource;
use smithay::reexports::calloop::channel::Sender;

use crate::compositor_state::{CompositorRequest, HeadlessState};
use crate::compositor_thread::CompositorThread;
use crate::drm_backend::DrmBackend;
use crate::host_following::HostChange;
use crate::input_action::InputAction;
use crate::nested_backend::NestedBackend;
use crate::parked_backend::ParkedBackend;
use crate::{CapturedFrame, CompositorError, SurfaceSnapshot, ToplevelSnapshot};

pub(crate) enum CompositorLoop {
    Thread(CompositorThread),
    Nested(ParkedBackend),
    Drm(ParkedBackend),
}

#[derive(Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct RunningCompositor {
    socket_path: PathBuf,
    requests: Sender<CompositorRequest>,
    compositor_loop: CompositorLoop,
}

impl RunningCompositor {
    pub fn connect_output(&self, record: OutputRecord) -> Result<(), CompositorError> {
        self.perform(move |state| state.connect_output(record))
    }

    pub fn disconnect_output(&self, identifier: OutputIdentifier) -> Result<(), CompositorError> {
        self.perform(move |state| state.disconnect_output(identifier))
    }

    pub fn maximize_window(&self, title: &str) -> Result<(), CompositorError> {
        let title = title.to_owned();
        self.perform(move |state| state.maximize_window(&title))
    }

    pub fn socket_path(&self) -> &Path {
        &self.socket_path
    }

    pub fn press_key(&self, keycode: u32) -> Result<(), CompositorError> {
        self.send_input(InputAction::evdev_key(keycode, KeyState::Pressed))
    }

    pub fn release_key(&self, keycode: u32) -> Result<(), CompositorError> {
        self.send_input(InputAction::evdev_key(keycode, KeyState::Released))
    }

    pub fn move_pointer_to(&self, x: f64, y: f64) -> Result<(), CompositorError> {
        self.send_input(InputAction::motion_to(x, y))
    }

    pub fn move_pointer_to_at(
        &self,
        location: (f64, f64),
        time: Duration,
    ) -> Result<(), CompositorError> {
        self.send_input(InputAction::motion_to_at(location, time))
    }

    pub fn press_pointer_button(&self, button: u32) -> Result<(), CompositorError> {
        self.send_input(InputAction::button(button, ButtonState::Pressed))
    }

    pub fn release_pointer_button(&self, button: u32) -> Result<(), CompositorError> {
        self.send_input(InputAction::button(button, ButtonState::Released))
    }

    pub fn scroll(&self, horizontal: f64, vertical: f64) -> Result<(), CompositorError> {
        self.send_input(InputAction::scroll(horizontal, vertical))
    }

    pub fn pause_session(&self) -> Result<(), CompositorError> {
        self.request(CompositorRequest::PauseSession)?
    }

    pub fn activate_session(&self) -> Result<(), CompositorError> {
        self.request(CompositorRequest::ActivateSession)?
    }

    fn perform(
        &self,
        action: impl FnOnce(&mut HeadlessState) -> Result<(), CompositorError> + Send + 'static,
    ) -> Result<(), CompositorError> {
        self.request(|reply| CompositorRequest::Perform(Box::new(action), reply))?
    }

    fn send_input(&self, action: InputAction) -> Result<(), CompositorError> {
        self.request(|reply| CompositorRequest::Input(action, reply))?
    }

    pub fn render_frame(&self) -> Result<CapturedFrame, CompositorError> {
        self.request(CompositorRequest::RenderFrame)?
    }

    pub fn render_frame_at(&self, time: Duration) -> Result<CapturedFrame, CompositorError> {
        self.perform(move |state| {
            state.advance_cursor_to(time);
            Ok(())
        })?;
        self.render_frame()
    }

    pub fn frame_wanted_at(&self, time: Duration) -> Result<bool, CompositorError> {
        let (sender, receiver) = channel();
        self.perform(move |state| {
            let _ = sender.send(state.advance_cursor_to(time));
            Ok(())
        })?;
        receiver.recv().map_err(|_| CompositorError::Unavailable)
    }

    pub fn present_output(&self, identifier: OutputIdentifier) -> Result<(), CompositorError> {
        self.request(|reply| CompositorRequest::PresentOutput(identifier, reply))?
    }

    pub fn fail_frames(
        &self,
        identifier: OutputIdentifier,
        count: u32,
    ) -> Result<(), CompositorError> {
        self.request(|reply| CompositorRequest::FailFrames(identifier, count, reply))?
    }

    pub fn surface_snapshots(&self) -> Result<Vec<SurfaceSnapshot>, CompositorError> {
        self.request(CompositorRequest::SurfaceSnapshots)
    }

    pub fn toplevel_snapshots(&self) -> Result<Vec<ToplevelSnapshot>, CompositorError> {
        self.request(CompositorRequest::ToplevelSnapshots)
    }

    pub fn window_list_snapshot(&self) -> Result<Vec<WindowRecord>, CompositorError> {
        self.request(CompositorRequest::WindowListSnapshot)
    }

    pub fn window_geometry(
        &self,
        identifier: WindowIdentifier,
    ) -> Result<Option<Rectangle>, CompositorError> {
        self.request(|reply| CompositorRequest::WindowGeometry(identifier, reply))
    }

    pub fn window_frame(&self, title: &str) -> Result<Option<Rectangle>, CompositorError> {
        self.request(|reply| CompositorRequest::WindowFrame(title.to_owned(), reply))
    }

    pub fn scanout_candidate(
        &self,
        identifier: OutputIdentifier,
    ) -> Result<Option<String>, CompositorError> {
        let ask = |reply| CompositorRequest::ScanoutCandidate(identifier, reply);
        self.request(ask)
    }

    pub fn resize_toplevel(&self, title: &str, size: (i32, i32)) -> Result<(), CompositorError> {
        self.request(|reply| CompositorRequest::ResizeToplevel(title.to_owned(), size, reply))?
    }

    pub fn rescale_host(&self, scale: f64) -> Result<(), CompositorError> {
        self.change_host(Box::new(move |record| record.scale = scale))
    }

    pub fn resize_host(&self, width: u32, height: u32) -> Result<(), CompositorError> {
        self.change_host(Box::new(move |record| {
            record.pixel_width = width;
            record.pixel_height = height;
        }))
    }

    fn change_host(&self, change: HostChange) -> Result<(), CompositorError> {
        self.request(|reply| CompositorRequest::ChangeHost(change, reply))?
    }

    pub fn run_until<Shutdown>(self, shutdown: Shutdown) -> Result<(), CompositorError>
    where
        Shutdown: EventSource<Ret = ()> + 'static,
    {
        match self.compositor_loop {
            CompositorLoop::Nested(_) => NestedBackend::unpark()?.run_until(shutdown),
            CompositorLoop::Drm(_) => DrmBackend::unpark()?.run_until(shutdown),
            CompositorLoop::Thread(thread) => thread.run_until(shutdown),
        }
    }

    pub fn stop(self) -> Result<(), CompositorError> {
        match self.compositor_loop {
            CompositorLoop::Nested(_) => NestedBackend::unpark().map(drop),
            CompositorLoop::Drm(_) => DrmBackend::unpark().map(drop),
            CompositorLoop::Thread(thread) => thread.stop(),
        }
    }

    fn request<Reply>(
        &self,
        into_request: impl FnOnce(ReplySender<Reply>) -> CompositorRequest,
    ) -> Result<Reply, CompositorError> {
        let (sender, receiver) = channel();
        self.requests
            .send(into_request(sender))
            .map_err(|_| CompositorError::Unavailable)?;
        receiver.recv().map_err(|_| CompositorError::Unavailable)
    }
}
