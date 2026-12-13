use std::thread::sleep;
use std::time::Duration;

use wayland_client::protocol::wl_buffer::WlBuffer;
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop, event_created_child,
};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_buffer_params_v1::{
        EVT_CREATED_OPCODE, Event as ParametersEvent, ZwpLinuxBufferParamsV1,
    },
    zwp_linux_dmabuf_feedback_v1::{Event as FeedbackEvent, ZwpLinuxDmabufFeedbackV1},
    zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
};

use super::{ClientResult, CreationAnswer, Feedback};

const ANSWER_ATTEMPTS: u32 = 200;
const ANSWER_POLL_INTERVAL: Duration = Duration::from_millis(10);

#[derive(Default)]
pub struct ClientEvents {
    pub feedback: Feedback,
    pub answer: Option<CreationAnswer>,
}

impl ClientEvents {
    pub fn await_answer(
        &mut self,
        connection: &Connection,
        queue: &mut EventQueue<Self>,
    ) -> ClientResult<CreationAnswer> {
        for _attempt in 0..ANSWER_ATTEMPTS {
            if let Err(failure) = queue.roundtrip(self) {
                let refused = connection.protocol_error().ok_or(failure)?;
                return Ok(CreationAnswer::ProtocolError(refused.object_interface));
            }
            if let Some(answer) = self.answer.take() {
                return Ok(answer);
            }
            sleep(ANSWER_POLL_INTERVAL);
        }
        Ok(CreationAnswer::Unanswered)
    }
}

delegate_noop!(ClientEvents: ignore WlBuffer);
delegate_noop!(ClientEvents: ignore ZwpLinuxDmabufV1);

impl Dispatch<ZwpLinuxDmabufFeedbackV1, ()> for ClientEvents {
    fn event(
        state: &mut Self,
        _: &ZwpLinuxDmabufFeedbackV1,
        event: FeedbackEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        state.feedback.record(event);
    }
}

impl Dispatch<ZwpLinuxBufferParamsV1, ()> for ClientEvents {
    fn event(
        state: &mut Self,
        _: &ZwpLinuxBufferParamsV1,
        event: ParametersEvent,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        state.answer = match event {
            ParametersEvent::Created { .. } => Some(CreationAnswer::Created),
            ParametersEvent::Failed => Some(CreationAnswer::Failed),
            _ => None,
        };
    }

    event_created_child!(ClientEvents, ZwpLinuxBufferParamsV1, [
        EVT_CREATED_OPCODE => (WlBuffer, ()),
    ]);
}
