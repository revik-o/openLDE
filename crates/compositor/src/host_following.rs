use std::sync::mpsc::Sender;

use openlde_window_management::OutputRecord;
use smithay::backend::winit::{WinitEvent, WinitEventLoop};
use smithay::reexports::calloop::{EventLoop, LoopSignal};

use crate::compositor_state::HeadlessState;
use crate::host_view::HostView;
use crate::nested_backend::HostMessage;
use crate::{CompositorError, HeadlessOutput};

pub(crate) type HostChange = Box<dyn FnOnce(&mut OutputRecord) + Send>;

struct StopOnDrop(LoopSignal);

pub(crate) fn captured_like(record: &OutputRecord) -> HeadlessOutput {
    HeadlessOutput::builder()
        .width(record.pixel_width)
        .height(record.pixel_height)
        .scale(record.scale)
        .build()
}

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.stop();
    }
}

pub(crate) fn follow_host(
    event_loop: &EventLoop<'static, HeadlessState>,
    host_events: WinitEventLoop,
    messages: Sender<HostMessage>,
) -> Result<(), CompositorError> {
    let stop = StopOnDrop(event_loop.get_signal());
    event_loop
        .handle()
        .insert_source(host_events, move |event, (), _| {
            let message = match event {
                WinitEvent::CloseRequested => return stop.0.stop(),
                WinitEvent::Redraw => HostMessage::RedrawDue,
                WinitEvent::Resized { .. } => HostMessage::HostResized,
                WinitEvent::Input(input) => HostMessage::Input(input),
                WinitEvent::Focus(false) => HostMessage::FocusLost,
                WinitEvent::Focus(true) => return,
            };
            let _ = messages.send(message);
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(())
}

impl HeadlessState {
    pub(crate) fn host_view(&self) -> HostView {
        HostView {
            scale: self.outputs.scale_at(0.0, 0.0).unwrap_or(1.0),
        }
    }

    pub(crate) fn change_host(&mut self, change: HostChange) -> Result<(), CompositorError> {
        let mut record = self
            .outputs
            .primary_record()
            .ok_or(CompositorError::Unavailable)?;
        change(&mut record);
        let captured = captured_like(&record);
        self.follow_output(record)?;
        self.offscreen.follow(captured);
        self.refresh_capture_constraints();
        Ok(())
    }
}
