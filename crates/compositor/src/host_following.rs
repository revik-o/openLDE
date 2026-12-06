use std::sync::mpsc::Sender;

use smithay::backend::winit::{WinitEvent, WinitEventLoop};
use smithay::reexports::calloop::{EventLoop, LoopSignal};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::host_view::HostView;
use crate::input_action::InputAction;
use crate::nested_backend::HostMessage;

pub(crate) type HostSource = (WinitEventLoop, HostView);

struct StopOnDrop(LoopSignal);

impl Drop for StopOnDrop {
    fn drop(&mut self) {
        self.0.stop();
    }
}

pub(crate) fn follow_host(
    event_loop: &EventLoop<'static, HeadlessState>,
    (host_events, view): HostSource,
    messages: Sender<HostMessage>,
) -> Result<(), CompositorError> {
    let stop = StopOnDrop(event_loop.get_signal());
    event_loop
        .handle()
        .insert_source(host_events, move |event, (), state| match event {
            WinitEvent::CloseRequested => stop.0.stop(),
            WinitEvent::Redraw => {
                let _ = messages.send(HostMessage::RedrawDue);
            }
            WinitEvent::Resized { size, .. } => {
                let _ = view
                    .output_record(size)
                    .and_then(|record| state.follow_output(record));
                let _ = messages.send(HostMessage::ContentChanged);
            }
            WinitEvent::Input(input) => {
                let arrangement = state.windows.arrangement();
                forward(state, InputAction::from_backend(&input, view));
                if state.windows.arrangement() != arrangement {
                    let _ = messages.send(HostMessage::ContentChanged);
                }
            }
            WinitEvent::Focus(false) => forward(state, Some(InputAction::ReleaseHeld)),
            WinitEvent::Focus(true) => {}
        })
        .map_err(|_| CompositorError::Unavailable)?;
    Ok(())
}

fn forward(state: &mut HeadlessState, action: Option<InputAction>) {
    if let Some(action) = action {
        let _ = state.apply_input(action);
    }
}
