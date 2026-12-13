use std::error::Error;

use bon::Builder;
use wayland_client::protocol::{wl_compositor::WlCompositor, wl_shm::WlShm, wl_surface::WlSurface};
use wayland_client::{Connection, Dispatch, EventQueue};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::XdgSurface, xdg_toplevel::XdgToplevel, xdg_wm_base::XdgWmBase,
};

use crate::registry_support::GlobalNames;

#[derive(Builder)]
pub struct NewToplevel {
    pub shared_memory: WlShm,
    pub surface: WlSurface,
    pub shell_surface: XdgSurface,
    pub toplevel: XdgToplevel,
}

pub fn create_toplevel<Events>(
    connection: &Connection,
    queue: &EventQueue<Events>,
) -> Result<NewToplevel, Box<dyn Error>>
where
    Events: Dispatch<WlCompositor, ()>
        + Dispatch<WlShm, ()>
        + Dispatch<WlSurface, ()>
        + Dispatch<XdgWmBase, ()>
        + Dispatch<XdgSurface, ()>
        + Dispatch<XdgToplevel, ()>
        + 'static,
{
    let globals = GlobalNames::collect(connection).ok_or("no registry")?;
    let handle = queue.handle();
    let compositor: WlCompositor = globals.bind(&handle, 1).ok_or("no wl_compositor")?;
    let shell: XdgWmBase = globals.bind(&handle, 1).ok_or("no xdg_wm_base")?;
    let surface = compositor.create_surface(&handle, ());
    let shell_surface = shell.get_xdg_surface(&surface, &handle, ());
    let toplevel = shell_surface.get_toplevel(&handle, ());
    Ok(NewToplevel::builder()
        .shared_memory(globals.bind(&handle, 1).ok_or("no wl_shm")?)
        .surface(surface)
        .shell_surface(shell_surface)
        .toplevel(toplevel)
        .build())
}
