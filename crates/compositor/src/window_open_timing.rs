use std::collections::HashMap;
use std::time::Instant;

use smithay::backend::renderer::element::RenderElementStates;
use smithay::desktop::utils::with_surfaces_surface_tree;
use smithay::reexports::wayland_server::protocol::wl_surface::WlSurface;
use tracing::info;

use crate::xdg_shell_handler::names;

#[derive(Default)]
pub(crate) struct WindowOpenTimings {
    pending: HashMap<WlSurface, Instant>,
    mapped: HashMap<WlSurface, Instant>,
}

impl WindowOpenTimings {
    pub(crate) fn note_commit(&mut self, surface: &WlSurface) {
        self.pending
            .entry(surface.clone())
            .or_insert_with(Instant::now);
    }

    pub(crate) fn mark_mapped(&mut self, surface: &WlSurface) {
        if let Some(started) = self.pending.remove(surface) {
            self.mapped.insert(surface.clone(), started);
        }
    }

    pub(crate) fn forget(&mut self, surface: &WlSurface) {
        self.pending.remove(surface);
        self.mapped.remove(surface);
    }

    pub(crate) fn log_presented(&mut self, states: &RenderElementStates) {
        if self.mapped.is_empty() {
            return;
        }
        let shown: Vec<WlSurface> = self
            .mapped
            .keys()
            .filter(|surface| tree_was_presented(surface, states))
            .cloned()
            .collect();
        shown.into_iter().for_each(|surface| {
            if let Some(started) = self.mapped.remove(&surface) {
                log_window_open(&surface, started);
            }
        });
    }
}

fn tree_was_presented(surface: &WlSurface, states: &RenderElementStates) -> bool {
    let mut presented = false;
    with_surfaces_surface_tree(surface, |tree_surface, _| {
        if states.element_was_presented(tree_surface) {
            presented = true;
        }
    });
    presented
}

fn log_window_open(surface: &WlSurface, started: Instant) {
    let elapsed_milliseconds = started.elapsed().as_secs_f64() * 1000.0;
    let (_, application_identifier) = names(surface);
    info!(
        application_identifier,
        open_milliseconds = %format_args!("{elapsed_milliseconds:.2}"),
        "window shown"
    );
}
