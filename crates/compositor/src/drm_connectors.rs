use bon::Builder;
use smithay::backend::drm::DrmDevice;
use smithay::output::Mode as OutputMode;
use smithay::reexports::drm::control::connector::{
    Info as ConnectorInformation, State as ConnectorState,
};
use smithay::reexports::drm::control::crtc::Handle as CrtcHandle;
use smithay::reexports::drm::control::{
    Device, Mode as DisplayMode, ModeTypeFlags, ResourceHandles,
};

use crate::drm_graphics::unavailable;
use crate::{CompositorError, ConnectorMode, preferred_mode};

#[derive(Builder)]
pub(crate) struct LitConnector {
    pub(crate) connector: ConnectorInformation,
    pub(crate) crtc: CrtcHandle,
    pub(crate) mode: DisplayMode,
}

impl LitConnector {
    pub(crate) fn name(&self) -> String {
        format!(
            "{}-{}",
            self.connector.interface().as_str(),
            self.connector.interface_id()
        )
    }
}

pub(crate) fn lit_connectors(device: &DrmDevice) -> Result<Vec<LitConnector>, CompositorError> {
    let resources = device.resource_handles().map_err(unavailable)?;
    let connected = resources
        .connectors()
        .iter()
        .filter_map(|handle| device.get_connector(*handle, true).ok())
        .filter(|connector| connector.state() == ConnectorState::Connected);
    Ok(connected.fold(Vec::new(), |mut lit, connector| {
        let taken: Vec<CrtcHandle> = lit
            .iter()
            .map(|chosen: &LitConnector| chosen.crtc)
            .collect();
        let crtc = possible_crtcs(device, &resources, &connector)
            .into_iter()
            .find(|crtc| !taken.contains(crtc));
        if let (Some(crtc), Some(mode)) = (crtc, chosen_mode(&connector)) {
            lit.push(
                LitConnector::builder()
                    .connector(connector)
                    .crtc(crtc)
                    .mode(mode)
                    .build(),
            );
        }
        lit
    }))
}

fn possible_crtcs(
    device: &DrmDevice,
    resources: &ResourceHandles,
    connector: &ConnectorInformation,
) -> Vec<CrtcHandle> {
    connector
        .encoders()
        .iter()
        .filter_map(|encoder| device.get_encoder(*encoder).ok())
        .flat_map(|encoder| resources.filter_crtcs(encoder.possible_crtcs()))
        .collect()
}

fn chosen_mode(connector: &ConnectorInformation) -> Option<DisplayMode> {
    let modes = connector.modes();
    let described: Vec<ConnectorMode> = modes.iter().map(connector_mode).collect();
    let chosen = preferred_mode(&described)?;
    described
        .iter()
        .zip(modes)
        .find(|(described_mode, _)| **described_mode == chosen)
        .map(|(_, mode)| *mode)
}

fn connector_mode(mode: &DisplayMode) -> ConnectorMode {
    let (width, height) = mode.size();
    let refresh = u32::try_from(OutputMode::from(*mode).refresh).unwrap_or_default();
    ConnectorMode::builder()
        .width(u32::from(width))
        .height(u32::from(height))
        .refresh_millihertz(refresh)
        .preferred(mode.mode_type().contains(ModeTypeFlags::PREFERRED))
        .build()
}
