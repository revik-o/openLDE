use std::sync::mpsc::Sender;

use openlde_input::{DeviceCapabilities, DeviceKind, DeviceSettings, SessionShortcut};
use openlde_window_management::OutputLayout;
use smithay::backend::input::{AbsolutePositionEvent, Event, InputEvent, PointerMotionEvent};
use smithay::backend::libinput::{LibinputInputBackend, LibinputSessionInterface};
use smithay::backend::session::Session;
use smithay::backend::session::libseat::LibSeatSession;
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::input::{Device as LibinputDevice, DeviceCapability, Libinput};
use smithay::utils::Point;
use tracing::warn;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::drm_graphics::unavailable;
use crate::drm_message::DrmMessage;
use crate::host_view::HostView;
use crate::input_action::InputAction;

type DeviceEvent = InputEvent<LibinputInputBackend>;

const UNSCALED: HostView = HostView { scale: 1.0 };

pub(crate) fn listen_to_devices(
    loop_handle: &LoopHandle<'static, HeadlessState>,
    session: &LibSeatSession,
    messages: Sender<DrmMessage>,
) -> Result<Libinput, CompositorError> {
    let mut devices = Libinput::new_with_udev(LibinputSessionInterface::<LibSeatSession>::from(
        session.clone(),
    ));
    devices
        .udev_assign_seat(&session.seat())
        .map_err(unavailable)?;
    let mut session = session.clone();
    loop_handle
        .insert_source(
            LibinputInputBackend::new(devices.clone()),
            move |event, (), state| {
                let before = state.visible_state();
                let shortcut = translate(event, state)
                    .and_then(|action| state.apply_input(action).ok())
                    .flatten();
                switch_terminal(&mut session, shortcut);
                if state.visible_state() != before {
                    let _ = messages.send(DrmMessage::ContentChanged);
                }
            },
        )
        .map_err(unavailable)?;
    Ok(devices)
}

fn switch_terminal(session: &mut LibSeatSession, shortcut: Option<SessionShortcut>) {
    if let Some(SessionShortcut::SwitchToVirtualTerminal(terminal)) = shortcut
        && let Err(error) = session.change_vt(i32::from(terminal))
    {
        warn!(terminal, ?error, "virtual terminal switch failed");
    }
}

fn translate(event: DeviceEvent, state: &HeadlessState) -> Option<InputAction> {
    match event {
        InputEvent::DeviceAdded { mut device } => {
            configure(&mut device);
            None
        }
        InputEvent::PointerMotion { event } => {
            Some(InputAction::PointerMotionBy(event.delta(), event.time()))
        }
        InputEvent::PointerMotionAbsolute { event } => {
            let area = state.outputs.primary_area(OutputLayout::logical_geometry)?;
            let location = Point::from((
                f64::from(area.x) + event.x_transformed(area.width),
                f64::from(area.y) + event.y_transformed(area.height),
            ));
            Some(InputAction::PointerMotion(location, event.time()))
        }
        other => InputAction::from_backend(&other, UNSCALED),
    }
}

fn configure(device: &mut LibinputDevice) {
    let settings = DeviceSettings::for_kind(DeviceKind::classify(capabilities_of(device)));
    let _ = device.config_tap_set_enabled(settings.tap_to_click());
    let _ = device.config_scroll_set_natural_scroll_enabled(settings.natural_scrolling());
    let _ = device.config_dwt_set_enabled(settings.disable_while_typing());
}

fn capabilities_of(device: &LibinputDevice) -> DeviceCapabilities {
    DeviceCapabilities::builder()
        .keyboard(device.has_capability(DeviceCapability::Keyboard))
        .pointer(device.has_capability(DeviceCapability::Pointer))
        .touch(device.has_capability(DeviceCapability::Touch))
        .gesture(device.has_capability(DeviceCapability::Gesture))
        .tap_finger_count(device.config_tap_finger_count())
        .build()
}
