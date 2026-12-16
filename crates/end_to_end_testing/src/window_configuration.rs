use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

use bon::Builder;
use wayland_client::QueueHandle;
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_protocols::xdg::shell::client::xdg_toplevel::State;

use crate::colour::Colour;
use crate::decoration_mode::DecorationMode;
use crate::shared_memory_buffer::SharedMemoryBuffer;
use crate::test_client_error::TestClientError;
use crate::window_dispatch::WindowDispatch;

type BufferLayout = (i32, i32, i32, i32);
pub(crate) type BufferGlobals<'globals> = (&'globals WlShm, &'globals QueueHandle<WindowDispatch>);
pub(crate) type PopupPlacement = ((i32, i32), (i32, i32));
pub(crate) type HeldConfigure = (u32, Option<(i32, i32)>, Vec<u8>);

#[derive(Debug, Builder)]
pub(crate) struct WindowConfiguration {
    surface: WlSurface,
    colour: Colour,
    opaque_buffer: bool,
    requested_size: (u32, u32),
    chosen_size: Option<(u32, u32)>,
    buffer_size: Option<(u32, u32)>,
    pending_size: Option<(i32, i32)>,
    latest_size: Option<(i32, i32)>,
    pending_origin: Option<(i32, i32)>,
    latest_origin: Option<(i32, i32)>,
    #[builder(default)]
    pending_states: Vec<u8>,
    #[builder(default)]
    latest_states: Vec<u8>,
    initial_fullscreen_size: Option<(i32, i32)>,
    #[builder(default)]
    close_requested: bool,
    #[builder(default)]
    maximized_configures: Vec<bool>,
    configured_decoration_mode: Option<DecorationMode>,
    held: Option<VecDeque<HeldConfigure>>,
}

impl WindowConfiguration {
    pub(crate) fn lock(configuration: &Mutex<Self>) -> MutexGuard<'_, Self> {
        configuration.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn is_mapped(&self) -> bool {
        self.buffer_size.is_some()
    }

    pub(crate) fn latest_size(&self) -> Option<(i32, i32)> {
        self.latest_size
    }

    pub(crate) fn initial_fullscreen_size(&self) -> Option<(i32, i32)> {
        self.initial_fullscreen_size
    }

    pub(crate) fn is_resizing(&self) -> bool {
        self.holds_state(State::Resizing)
    }

    pub(crate) fn is_fullscreen(&self) -> bool {
        self.holds_state(State::Fullscreen)
    }

    fn holds_state(&self, state: State) -> bool {
        let wire = u32::from(state).to_ne_bytes();
        self.latest_states.as_chunks().0.contains(&wire)
    }

    pub(crate) fn stage_states(&mut self, states: Vec<u8>) {
        self.pending_states = states;
    }

    pub(crate) fn latest_placement(&self) -> Option<PopupPlacement> {
        self.latest_origin.zip(self.latest_size)
    }

    pub(crate) fn stage_placement(&mut self, origin: (i32, i32), size: (i32, i32)) {
        self.pending_origin = Some(origin);
        self.stage_size(size);
    }

    pub(crate) fn close_requested(&self) -> bool {
        self.close_requested
    }

    pub(crate) fn configured_maximized(&self) -> bool {
        self.maximized_configures
            .last()
            .copied()
            .unwrap_or_default()
    }

    pub(crate) fn maximized_configures(&self) -> Vec<bool> {
        self.maximized_configures.clone()
    }

    pub(crate) fn record_maximized(&mut self, maximized: bool) {
        self.maximized_configures.push(maximized);
    }

    pub(crate) fn configured_decoration_mode(&self) -> Option<DecorationMode> {
        self.configured_decoration_mode
    }

    pub(crate) fn record_decoration_mode(&mut self, mode: DecorationMode) {
        self.configured_decoration_mode = Some(mode);
    }

    pub(crate) fn request_close(&mut self) {
        self.close_requested = true;
    }

    pub(crate) fn stage_size(&mut self, size: (i32, i32)) {
        self.pending_size = Some(size);
    }

    pub(crate) fn hold_configures(&mut self) {
        self.held.get_or_insert_default();
    }

    pub(crate) fn hold(&mut self, serial: u32) -> bool {
        let Some(held) = &mut self.held else {
            return false;
        };
        held.push_back((
            serial,
            self.pending_size.take(),
            self.pending_states.clone(),
        ));
        true
    }

    pub(crate) fn next_held(&mut self) -> Option<HeldConfigure> {
        self.held.as_mut()?.pop_front()
    }

    pub(crate) fn answer(
        &mut self,
        ((_, size, states), shortfall): (HeldConfigure, (i32, i32)),
        globals: BufferGlobals<'_>,
    ) -> Result<(i32, i32), TestClientError> {
        self.latest_size = size.or(self.latest_size);
        self.latest_states = states;
        let (width, height) = self.latest_size.unwrap_or_default();
        let rounded = |length: i32, shortfall: i32| {
            u32::try_from(length.saturating_sub(shortfall))
                .map_err(|_| TestClientError::InvalidDimensions)
        };
        let chosen = (rounded(width, shortfall.0)?, rounded(height, shortfall.1)?);
        self.commit_size(chosen, globals)?;
        Ok((width, height))
    }

    pub(crate) fn apply(
        &mut self,
        shared_memory: &WlShm,
        queue: &QueueHandle<WindowDispatch>,
    ) -> Result<(), TestClientError> {
        if let Some(size) = self.pending_size.take() {
            self.latest_size = Some(size);
        }
        if let Some(origin) = self.pending_origin.take() {
            self.latest_origin = Some(origin);
        }
        self.latest_states.clone_from(&self.pending_states);
        if self.buffer_size.is_none() {
            self.initial_fullscreen_size = self.latest_size.filter(|_| self.is_fullscreen());
        }
        let size = self.effective_size();
        self.attach_buffer(size, (shared_memory, queue))
    }

    pub(crate) fn commit_size(
        &mut self,
        size: (u32, u32),
        globals: BufferGlobals<'_>,
    ) -> Result<(), TestClientError> {
        self.chosen_size = Some(size);
        self.attach_buffer(size, globals)
    }

    fn attach_buffer(
        &mut self,
        (width, height): (u32, u32),
        (shared_memory, queue): BufferGlobals<'_>,
    ) -> Result<(), TestClientError> {
        if self.buffer_size == Some((width, height)) {
            self.surface.commit();
            return Ok(());
        }
        let (wire_width, wire_height, stride, size) = Self::buffer_layout(width, height)?;
        let backing = SharedMemoryBuffer::builder()
            .width(width)
            .height(height)
            .colour(self.colour)
            .build()?;
        let pool = shared_memory.create_pool(backing.descriptor(), size, queue, ());
        let format = self.buffer_format();
        let buffer = pool.create_buffer(0, wire_width, wire_height, stride, format, queue, ());
        pool.destroy();
        self.surface.attach(Some(&buffer), 0, 0);
        self.surface.damage(0, 0, wire_width, wire_height);
        self.surface.commit();
        buffer.destroy();
        self.buffer_size = Some((width, height));
        Ok(())
    }

    fn buffer_format(&self) -> Format {
        if self.opaque_buffer {
            Format::Xrgb8888
        } else {
            Format::Argb8888
        }
    }

    fn effective_size(&self) -> (u32, u32) {
        if let Some(size) = self.chosen_size {
            return size;
        }
        let (fallback_width, fallback_height) = self.buffer_size.unwrap_or(self.requested_size);
        let (width, height) = self.latest_size.unwrap_or_default();
        (
            positive_size(width, fallback_width),
            positive_size(height, fallback_height),
        )
    }

    fn buffer_layout(width: u32, height: u32) -> Result<BufferLayout, TestClientError> {
        let wire_width = i32::try_from(width).map_err(|_| TestClientError::InvalidDimensions)?;
        let wire_height = i32::try_from(height).map_err(|_| TestClientError::InvalidDimensions)?;
        let stride = wire_width
            .checked_mul(4)
            .ok_or(TestClientError::InvalidDimensions)?;
        let size = stride
            .checked_mul(wire_height)
            .filter(|size| *size > 0)
            .ok_or(TestClientError::InvalidDimensions)?;
        Ok((wire_width, wire_height, stride, size))
    }
}

fn positive_size(size: i32, fallback: u32) -> u32 {
    u32::try_from(size)
        .ok()
        .filter(|size| *size > 0)
        .unwrap_or(fallback)
}
