use std::mem::take;

use smithay::backend::allocator::dmabuf::Dmabuf;
use smithay::backend::allocator::format::FormatSet;
use smithay::backend::renderer::ImportDma;
use smithay::backend::renderer::pixman::PixmanRenderer;
use smithay::wayland::dmabuf::{
    DmabufFeedbackBuilder, DmabufGlobal, DmabufHandler, DmabufState, ImportNotifier,
};

use crate::CompositorError;
use crate::compositor_state::HeadlessState;

const NO_DEVICE: u64 = 0;

type WaitingImport = (Dmabuf, ImportNotifier);

pub(crate) struct LinuxDmabuf {
    globals: DmabufState,
    waiting: Vec<WaitingImport>,
}

impl Default for LinuxDmabuf {
    fn default() -> Self {
        Self {
            globals: DmabufState::new(),
            waiting: Vec::new(),
        }
    }
}

impl DmabufHandler for HeadlessState {
    fn dmabuf_state(&mut self) -> &mut DmabufState {
        &mut self.linux_dmabuf.globals
    }

    fn dmabuf_imported(
        &mut self,
        _global: &DmabufGlobal,
        dmabuf: Dmabuf,
        notifier: ImportNotifier,
    ) {
        self.linux_dmabuf.waiting.push((dmabuf, notifier));
    }
}

impl HeadlessState {
    pub(crate) fn advertise_offscreen_dmabuf(&mut self) -> Result<(), CompositorError> {
        let renderer = PixmanRenderer::new().map_err(|_| CompositorError::Unavailable)?;
        self.advertise_dmabuf(Some(NO_DEVICE), renderer.dmabuf_formats())
    }

    pub(crate) fn advertise_dmabuf(
        &mut self,
        main_device: Option<u64>,
        formats: FormatSet,
    ) -> Result<(), CompositorError> {
        let globals = &mut self.linux_dmabuf.globals;
        let Some(main_device) = main_device else {
            globals.create_global::<Self>(&self.display, formats);
            return Ok(());
        };
        let feedback = DmabufFeedbackBuilder::new(main_device, formats)
            .build()
            .map_err(|_| CompositorError::Unavailable)?;
        globals.create_global_with_default_feedback::<Self>(&self.display, &feedback);
        Ok(())
    }

    pub(crate) fn answer_dmabuf_imports(&mut self, mut import: impl FnMut(&Dmabuf) -> bool) {
        let answered = take(&mut self.linux_dmabuf.waiting);
        if answered.is_empty() {
            return;
        }
        answered.into_iter().for_each(|(dmabuf, notifier)| {
            if import(&dmabuf) {
                let _ = notifier.successful::<Self>();
            } else {
                notifier.failed();
            }
        });
        let _ = self.display.flush_clients();
    }
}
