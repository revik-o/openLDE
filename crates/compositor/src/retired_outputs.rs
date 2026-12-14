use bon::Builder;
use std::mem::take;

use smithay::output::Output;
use smithay::reexports::wayland_server::Resource;
use smithay::reexports::wayland_server::backend::GlobalId;
use smithay::reexports::wayland_server::protocol::wl_output::WlOutput;
use smithay::wayland::output::OutputHandler;

use crate::compositor_state::HeadlessState;

#[derive(Builder, Default)]
pub(crate) struct RetiredOutputs {
    #[builder(default)]
    resources: Vec<(Output, WlOutput)>,
    #[builder(default)]
    unscheduled: Vec<GlobalId>,
    #[builder(default)]
    retired: Vec<(Output, Option<GlobalId>)>,
}

impl RetiredOutputs {
    pub(crate) fn retire(&mut self, output: Output, global: GlobalId) {
        self.unscheduled.push(global.clone());
        self.retired.push((output, Some(global)));
    }

    pub(crate) fn take_unscheduled(&mut self) -> Vec<GlobalId> {
        take(&mut self.unscheduled)
    }

    pub(crate) fn forget_global(&mut self, destroyed: &GlobalId) {
        self.retired
            .iter_mut()
            .filter(|(_, global)| global.as_ref() == Some(destroyed))
            .for_each(|(_, global)| *global = None);
    }

    pub(crate) fn reclaim(&mut self) {
        self.resources.retain(|(_, resource)| resource.is_alive());
        self.retired.retain(|(output, global)| {
            global.is_some() || self.resources.iter().any(|(held, _)| held == output)
        });
    }
}

impl OutputHandler for HeadlessState {
    fn output_bound(&mut self, output: Output, resource: WlOutput) {
        self.retired_outputs.resources.push((output, resource));
    }
}
