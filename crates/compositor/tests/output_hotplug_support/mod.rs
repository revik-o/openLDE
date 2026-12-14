pub mod frames;
pub mod records;
pub mod returning;
pub mod state_client;
pub mod window_driver;

use std::collections::BTreeMap;
use std::error::Error;
use std::os::unix::net::UnixStream;
use std::path::Path;

use bon::Builder;
use wayland_client::protocol::wl_output::{Event as OutputEvent, Mode, WlOutput};
use wayland_client::protocol::wl_registry::{Event as RegistryEvent, WlRegistry};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols::xdg::xdg_output::zv1::client::zxdg_output_manager_v1::ZxdgOutputManagerV1;
use wayland_protocols::xdg::xdg_output::zv1::client::zxdg_output_v1::ZxdgOutputV1;

const OUTPUT_VERSION: u32 = 4;
const OUTPUT_MANAGER_VERSION: u32 = 3;

#[derive(Builder)]
struct AnnouncedOutput {
    global: u32,
    proxy: WlOutput,
    #[builder(default)]
    name: String,
    #[builder(default)]
    mode: (i32, i32),
}

#[derive(Builder, Default)]
struct OutputGlobals {
    #[builder(default)]
    outputs: Vec<AnnouncedOutput>,
    #[builder(default)]
    removed_globals: Vec<u32>,
    logical_manager: Option<ZxdgOutputManagerV1>,
}

pub struct OutputWatcher {
    queue: EventQueue<OutputGlobals>,
    globals: OutputGlobals,
}

impl OutputWatcher {
    pub fn connect(socket_path: &Path) -> Result<Self, Box<dyn Error>> {
        let connection = Connection::from_socket(UnixStream::connect(socket_path)?)?;
        let queue = connection.new_event_queue::<OutputGlobals>();
        let _registry = connection.display().get_registry(&queue.handle(), ());
        let mut watcher = Self {
            queue,
            globals: OutputGlobals::default(),
        };
        watcher.synchronize()?;
        Ok(watcher)
    }

    pub fn synchronize(&mut self) -> Result<(), Box<dyn Error>> {
        self.queue.roundtrip(&mut self.globals)?;
        self.queue.roundtrip(&mut self.globals)?;
        Ok(())
    }

    pub fn announced(&self) -> BTreeMap<String, (i32, i32)> {
        self.globals
            .outputs
            .iter()
            .map(|output| (output.name.clone(), output.mode))
            .collect()
    }

    pub fn removed(&self) -> Vec<String> {
        self.globals
            .removed_outputs()
            .map(|output| output.name.clone())
            .collect()
    }

    pub fn ask_for_removed_logical_outputs(&mut self) -> Result<usize, Box<dyn Error>> {
        let manager = self
            .globals
            .logical_manager
            .clone()
            .ok_or("no xdg output manager")?;
        let handle = self.queue.handle();
        let asked = self
            .globals
            .removed_outputs()
            .map(|output| {
                let _logical = manager.get_xdg_output(&output.proxy, &handle, ());
                output.proxy.release();
            })
            .count();
        self.synchronize()?;
        Ok(asked)
    }
}

impl OutputGlobals {
    fn removed_outputs(&self) -> impl Iterator<Item = &AnnouncedOutput> {
        self.outputs
            .iter()
            .filter(|output| self.removed_globals.contains(&output.global))
    }
}

impl Dispatch<WlRegistry, ()> for OutputGlobals {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: RegistryEvent,
        _data: &(),
        _connection: &Connection,
        queue: &QueueHandle<Self>,
    ) {
        match event {
            RegistryEvent::Global {
                name,
                interface,
                version,
            } if interface == "wl_output" => {
                let proxy: WlOutput = registry.bind(name, version.min(OUTPUT_VERSION), queue, name);
                let output = AnnouncedOutput::builder().global(name).proxy(proxy);
                state.outputs.push(output.build());
            }
            RegistryEvent::Global {
                name,
                interface,
                version,
            } if interface == "zxdg_output_manager_v1" => {
                let version = version.min(OUTPUT_MANAGER_VERSION);
                state.logical_manager = Some(registry.bind(name, version, queue, ()));
            }
            RegistryEvent::GlobalRemove { name } => state.removed_globals.push(name),
            _ => {}
        }
    }
}

impl Dispatch<WlOutput, u32> for OutputGlobals {
    fn event(
        state: &mut Self,
        _proxy: &WlOutput,
        event: OutputEvent,
        global: &u32,
        _connection: &Connection,
        _queue: &QueueHandle<Self>,
    ) {
        let Some(output) = state
            .outputs
            .iter_mut()
            .find(|output| output.global == *global)
        else {
            return;
        };
        match event {
            OutputEvent::Name { name } => output.name = name,
            OutputEvent::Mode {
                flags: WEnum::Value(flags),
                width,
                height,
                ..
            } if flags.contains(Mode::Current) => output.mode = (width, height),
            _ => {}
        }
    }
}

delegate_noop!(OutputGlobals: ignore ZxdgOutputManagerV1);
delegate_noop!(OutputGlobals: ignore ZxdgOutputV1);
