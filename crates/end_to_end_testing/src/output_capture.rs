use std::io::{Error as InputOutputError, ErrorKind};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Instant;

use bon::Builder;
use wayland_client::Connection;

use crate::capture_session::capture_output;
use crate::connection_wait::ClientConnection;
use crate::deadlines::OUTPUT_CAPTURE_DEADLINE;
use crate::output_events::OutputEvents;
use crate::queue_states::QueueStates;
use crate::registry_watch::RegistryWatch;
use crate::test_client_error::TestClientError;
use crate::{ImageBuffer, OutputDescription};

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct OutputCapture {
    connection: ClientConnection,
    registry_watch: RegistryWatch,
    outputs: Vec<(u32, String)>,
}

impl OutputCapture {
    pub fn connect(socket_path: &Path) -> Result<Self, TestClientError> {
        let stream = UnixStream::connect(socket_path).map_err(TestClientError::InputOutput)?;
        let transport = Connection::from_socket(stream).map_err(TestClientError::Connection)?;
        let connection = ClientConnection::new(transport);
        let registry_watch = RegistryWatch::new(&connection)?;
        let globals = registry_watch.refresh(&connection)?;
        let descriptions =
            OutputEvents::collect(&connection, &registry_watch, &QueueStates::default())?;
        let outputs = globals
            .iter()
            .filter(|global| global.interface == "wl_output")
            .map(|global| global.name)
            .zip(descriptions.iter().map(OutputDescription::name))
            .map(|(global, name)| (global, name.to_owned()))
            .collect();
        Ok(Self::builder()
            .connection(connection)
            .registry_watch(registry_watch)
            .outputs(outputs)
            .build())
    }

    pub fn output_names(&self) -> Vec<String> {
        self.outputs.iter().map(|(_, name)| name.clone()).collect()
    }

    pub fn capture(&self, output_name: &str) -> Result<ImageBuffer, TestClientError> {
        let (global, _) = self
            .outputs
            .iter()
            .find(|(_, name)| name == output_name)
            .ok_or_else(|| {
                TestClientError::InputOutput(InputOutputError::new(
                    ErrorKind::NotFound,
                    format!("no output is named {output_name}"),
                ))
            })?;
        capture_output(
            (&self.connection, &self.registry_watch),
            *global,
            Instant::now() + OUTPUT_CAPTURE_DEADLINE,
        )
    }
}
