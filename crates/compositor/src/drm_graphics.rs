use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use bon::Builder;
use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::allocator::format::FormatSet;
use smithay::backend::allocator::gbm::{GbmAllocator, GbmBufferFlags, GbmDevice};
use smithay::backend::drm::exporter::gbm::GbmFramebufferExporter;
use smithay::backend::drm::{
    DrmDevice, DrmDeviceFd, DrmDeviceNotifier, DrmEvent, DrmNode, NodeType,
};
use smithay::backend::renderer::ImportDma;
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::backend::renderer::multigpu::gbm::GbmGlesBackend;
use smithay::backend::renderer::multigpu::{GpuManager, MultiRenderer};
use smithay::backend::session::libseat::{LibSeatSession, LibSeatSessionNotifier};
use smithay::backend::session::{Event as SessionEvent, Session};
use smithay::backend::udev::{UdevBackend, UdevEvent, all_gpus, primary_gpu};
use smithay::reexports::calloop::LoopHandle;
use smithay::reexports::input::Libinput;
use smithay::reexports::rustix::fs::{Dev, OFlags};
use smithay::utils::DeviceFd;
use tracing::error;

use crate::CompositorError;
use crate::compositor_state::HeadlessState;
use crate::drm_input::listen_to_devices;
use crate::drm_message::DrmMessage;
use crate::presentation_timing::PresentationTiming;

type GraphicsApi = GbmGlesBackend<GlesRenderer, DrmDeviceFd>;
pub(crate) type DrmRenderer<'graphics> =
    MultiRenderer<'graphics, 'graphics, GraphicsApi, GraphicsApi>;
pub(crate) type ScanoutAllocator = GbmAllocator<DrmDeviceFd>;
pub(crate) type ScanoutExporter = GbmFramebufferExporter<DrmDeviceFd>;

#[derive(Builder)]
pub(crate) struct DrmGraphics {
    gpus: GpuManager<GraphicsApi>,
    render_node: DrmNode,
    gbm: GbmDevice<DrmDeviceFd>,
    device: DrmDevice,
    session: LibSeatSession,
}

impl DrmGraphics {
    pub(crate) fn open(
        loop_handle: &LoopHandle<'static, HeadlessState>,
        messages: &Sender<DrmMessage>,
    ) -> Result<Self, CompositorError> {
        let (mut session, session_events) = LibSeatSession::new().map_err(unavailable)?;
        let path = gpu_path(&session.seat())?;
        let descriptor = session
            .open(
                &path,
                OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
            )
            .map_err(unavailable)?;
        let device_descriptor = DrmDeviceFd::new(DeviceFd::from(descriptor));
        let (device, device_events) =
            DrmDevice::new(device_descriptor.clone(), true).map_err(unavailable)?;
        let gbm = GbmDevice::new(device_descriptor).map_err(unavailable)?;
        let render_node = render_node_of(&path)?;
        let mut gpus = GpuManager::new(GraphicsApi::default()).map_err(unavailable)?;
        gpus.as_mut()
            .add_node(render_node, gbm.clone())
            .map_err(unavailable)?;
        let devices = listen_to_devices(loop_handle, &session, messages.clone())?;
        forward_session_events(loop_handle, session_events, (messages.clone(), devices))?;
        forward_device_events(loop_handle, device_events, messages.clone())?;
        let watched = (device.device_id(), messages.clone());
        forward_connector_events(loop_handle, &session.seat(), watched)?;
        Ok(Self::builder()
            .gpus(gpus)
            .render_node(render_node)
            .gbm(gbm)
            .device(device)
            .session(session)
            .build())
    }

    pub(crate) fn device(&self) -> &DrmDevice {
        &self.device
    }

    pub(crate) fn device_mutable(&mut self) -> &mut DrmDevice {
        &mut self.device
    }

    pub(crate) fn renderer(&mut self) -> Result<DrmRenderer<'_>, CompositorError> {
        self.gpus
            .single_renderer(&self.render_node)
            .map_err(unavailable)
    }

    pub(crate) fn render_formats(&mut self) -> Result<FormatSet, CompositorError> {
        let mut renderer = self.renderer()?;
        let gles: &mut GlesRenderer = renderer.as_mut();
        Ok(gles.egl_context().dmabuf_render_formats().clone())
    }

    pub(crate) fn advertise_dmabuf(
        &mut self,
        state: &mut HeadlessState,
    ) -> Result<(), CompositorError> {
        let formats = self.render_formats()?;
        state.advertise_dmabuf(Some(self.render_node.dev_id()), formats)
    }

    pub(crate) fn advertise_syncobj(
        &self,
        state: &mut HeadlessState,
        loop_handle: LoopHandle<'static, HeadlessState>,
    ) {
        state.advertise_syncobj((self.device.device_fd().clone(), loop_handle));
    }

    pub(crate) fn import_dmabuf(&mut self, dmabuf: &Dmabuf) -> bool {
        let render_node = self.render_node;
        let imported = self
            .renderer()
            .is_ok_and(|mut renderer| renderer.import_dmabuf(dmabuf, None).is_ok());
        if imported && dmabuf.node().is_none() {
            dmabuf.set_node(render_node);
        }
        imported
    }

    pub(crate) fn scanout_allocator(&self) -> ScanoutAllocator {
        GbmAllocator::new(
            self.gbm.clone(),
            GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT,
        )
    }

    pub(crate) fn scanout_exporter(&self) -> ScanoutExporter {
        GbmFramebufferExporter::new(self.gbm.clone(), Some(self.render_node).into())
    }

    pub(crate) fn gbm(&self) -> GbmDevice<DrmDeviceFd> {
        self.gbm.clone()
    }

    pub(crate) fn pause(&mut self) {
        self.device.pause();
    }

    pub(crate) fn activate(&mut self) -> Result<(), CompositorError> {
        self.device.activate(false).map_err(unavailable)
    }

    pub(crate) fn is_active(&self) -> bool {
        self.session.is_active()
    }
}

pub(crate) fn unavailable<Failure>(_failure: Failure) -> CompositorError {
    CompositorError::Unavailable
}

fn gpu_path(seat: &str) -> Result<PathBuf, CompositorError> {
    let primary = primary_gpu(seat).map_err(unavailable)?;
    match primary {
        Some(path) => Ok(path),
        None => all_gpus(seat)
            .map_err(unavailable)?
            .into_iter()
            .next()
            .ok_or(CompositorError::Unavailable),
    }
}

fn render_node_of(path: &Path) -> Result<DrmNode, CompositorError> {
    let primary = DrmNode::from_path(path).map_err(unavailable)?;
    Ok(primary
        .node_with_type(NodeType::Render)
        .and_then(Result::ok)
        .unwrap_or(primary))
}

fn forward_session_events(
    loop_handle: &LoopHandle<'static, HeadlessState>,
    session_events: LibSeatSessionNotifier,
    (messages, mut devices): (Sender<DrmMessage>, Libinput),
) -> Result<(), CompositorError> {
    loop_handle
        .insert_source(session_events, move |event, (), state| {
            let message = match event {
                SessionEvent::PauseSession => {
                    devices.suspend();
                    let _ = state.pause_session();
                    DrmMessage::SessionPaused
                }
                SessionEvent::ActivateSession => {
                    if devices.resume().is_err() {
                        error!("input devices stay closed after the session was activated");
                    }
                    let _ = state.activate_session();
                    DrmMessage::SessionActivated
                }
            };
            let _ = messages.send(message);
        })
        .map(drop)
        .map_err(unavailable)
}

fn forward_device_events(
    loop_handle: &LoopHandle<'static, HeadlessState>,
    device_events: DrmDeviceNotifier,
    messages: Sender<DrmMessage>,
) -> Result<(), CompositorError> {
    loop_handle
        .insert_source(device_events, move |event, metadata, _state| {
            if let DrmEvent::VBlank(crtc) = event {
                let timing = PresentationTiming::vblank(metadata.as_ref());
                let _ = messages.send(DrmMessage::FrameShown(crtc, timing));
            }
        })
        .map(drop)
        .map_err(unavailable)
}

fn forward_connector_events(
    loop_handle: &LoopHandle<'static, HeadlessState>,
    seat: &str,
    (device_in_use, messages): (Dev, Sender<DrmMessage>),
) -> Result<(), CompositorError> {
    let udev = UdevBackend::new(seat).map_err(unavailable)?;
    loop_handle
        .insert_source(udev, move |event, _, _state| {
            if let UdevEvent::Changed { device_id } = event
                && device_id == device_in_use
            {
                let _ = messages.send(DrmMessage::ConnectorsChanged);
            }
        })
        .map(drop)
        .map_err(unavailable)
}
