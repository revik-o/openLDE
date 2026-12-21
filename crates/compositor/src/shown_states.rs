use openlde_window_management::OutputIdentifier;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;

#[derive(Default)]
pub(crate) struct ShownStates {
    by_output: Vec<(OutputIdentifier, RenderElementStates)>,
}

impl ShownStates {
    pub(crate) fn record(&mut self, identifier: OutputIdentifier, states: &RenderElementStates) {
        self.forget(identifier);
        self.by_output.push((identifier, states.clone()));
    }

    pub(crate) fn forget(&mut self, identifier: OutputIdentifier) {
        self.by_output.retain(|(known, _)| *known != identifier);
    }

    pub(crate) fn may_show(
        &self,
        identifier: OutputIdentifier,
        surfaces: &[WlSurface],
    ) -> Option<bool> {
        self.by_output
            .iter()
            .find(|(known, _)| *known == identifier)
            .map(|(_, states)| {
                surfaces
                    .iter()
                    .any(|surface| states.element_was_presented(surface))
            })
    }
}
