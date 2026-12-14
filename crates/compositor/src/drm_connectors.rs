use std::hash::{DefaultHasher, Hash, Hasher};

use bon::Builder;
use drm_ffi::drm_sys::{
    DRM_MODE_FLAG_PHSYNC, DRM_MODE_FLAG_PVSYNC, DRM_MODE_TYPE_USERDEF, drm_mode_modeinfo,
};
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
use crate::{CompositorError, ConnectorMode, modes_in_order};

#[derive(Builder)]
pub(crate) struct ConnectedConnector {
    pub(crate) connector: ConnectorInformation,
    pub(crate) crtcs: Vec<CrtcHandle>,
    pub(crate) modes: Vec<DisplayMode>,
    pub(crate) fingerprint: u64,
}

impl ConnectedConnector {
    pub(crate) fn name(&self) -> String {
        format!(
            "{}-{}",
            self.connector.interface().as_str(),
            self.connector.interface_id()
        )
    }

    pub(crate) fn identity(&self) -> String {
        format!("{} {:016x}", self.name(), self.fingerprint)
    }

    pub(crate) fn free_crtc(&self, taken: &[CrtcHandle]) -> Option<CrtcHandle> {
        self.crtcs
            .iter()
            .copied()
            .find(|crtc| !taken.contains(crtc))
    }
}

pub(crate) fn connected_connectors(
    device: &DrmDevice,
) -> Result<Vec<ConnectedConnector>, CompositorError> {
    let resources = device.resource_handles().map_err(unavailable)?;
    Ok(resources
        .connectors()
        .iter()
        .filter_map(|handle| device.get_connector(*handle, true).ok())
        .filter(|connector| connector.state() == ConnectorState::Connected)
        .map(|connector| connected_connector(device, &resources, connector))
        .collect())
}

fn connected_connector(
    device: &DrmDevice,
    resources: &ResourceHandles,
    connector: ConnectorInformation,
) -> ConnectedConnector {
    let modes = ordered_modes(&connector);
    ConnectedConnector::builder()
        .crtcs(possible_crtcs(device, resources, &connector))
        .fingerprint(fingerprint(device, &connector, &modes))
        .modes(modes)
        .connector(connector)
        .build()
}

fn fingerprint(device: &DrmDevice, connector: &ConnectorInformation, modes: &[DisplayMode]) -> u64 {
    let mut hasher = DefaultHasher::new();
    monitor_description(device, connector).hash(&mut hasher);
    modes.hash(&mut hasher);
    hasher.finish()
}

fn monitor_description(device: &DrmDevice, connector: &ConnectorInformation) -> Option<Vec<u8>> {
    let properties = device.get_properties(connector.handle()).ok()?;
    let (handles, values) = properties.as_props_and_values();
    handles
        .iter()
        .zip(values)
        .find(|(handle, _)| {
            device
                .get_property(**handle)
                .is_ok_and(|property| property.name().to_bytes() == b"EDID")
        })
        .and_then(|(_, blob)| device.get_property_blob(*blob).ok())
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

fn ordered_modes(connector: &ConnectorInformation) -> Vec<DisplayMode> {
    let mut remaining: Vec<DisplayMode> = connector.modes().to_vec();
    if remaining.is_empty() {
        return vec![fallback_mode()];
    }
    let described: Vec<ConnectorMode> = remaining.iter().map(connector_mode).collect();
    modes_in_order(&described)
        .into_iter()
        .filter_map(|chosen| {
            remaining
                .iter()
                .position(|mode| connector_mode(mode) == chosen)
                .map(|position| remaining.remove(position))
        })
        .collect()
}

fn fallback_mode() -> DisplayMode {
    DisplayMode::from(drm_mode_modeinfo {
        clock: 74_250,
        hdisplay: 1280,
        hsync_start: 1390,
        hsync_end: 1430,
        htotal: 1650,
        hskew: 0,
        vdisplay: 720,
        vsync_start: 725,
        vsync_end: 730,
        vtotal: 750,
        vscan: 0,
        vrefresh: 60,
        flags: DRM_MODE_FLAG_PHSYNC | DRM_MODE_FLAG_PVSYNC,
        type_: DRM_MODE_TYPE_USERDEF,
        name: [0; 32],
    })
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
