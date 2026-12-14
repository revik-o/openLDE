use std::cell::RefCell;
use std::fmt::Debug;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::thread::spawn;

use bon::Builder;
use openlde_compositor::{CapturedFrame, Compositor, RunningCompositor};
use openlde_end_to_end_testing::{CapturedProcess, TestBinaryRun, runtime_directory};

use crate::host_environment::{host_environment, removed_host_variables};

pub const HOSTED_SCENARIO: &str = "OPENLDE_NESTED_RESIZE_SCENARIO";

#[derive(Builder)]
pub struct HostedRun {
    host: RunningCompositor,
    child: CapturedProcess,
    lines: Receiver<String>,
    #[builder(default)]
    received: RefCell<Vec<String>>,
}

fn described(error: impl Debug) -> String {
    format!("{error:?}")
}

impl HostedRun {
    fn start(scenario: &str, directory: &Path) -> Result<Self, String> {
        let host = Compositor::builder()
            .runtime_directory(directory.to_path_buf())
            .socket_name("host")
            .build()
            .start_headless()
            .map_err(described)?;
        let mut child = TestBinaryRun::builder()
            .marker_variable(HOSTED_SCENARIO)
            .marker_value(scenario)
            .environment(host_environment(directory, host.socket_path()))
            .removed_environment(removed_host_variables())
            .pipe_standard_input(true)
            .build()
            .start()
            .map_err(described)?;
        let output = child.child().stdout.take().ok_or("child has no output")?;
        let (sender, lines) = channel();
        spawn(move || {
            BufReader::new(output)
                .lines()
                .map_while(Result::ok)
                .for_each(|line| drop(sender.send(line)));
        });
        Ok(Self::builder().host(host).child(child).lines(lines).build())
    }

    fn finish(mut self) {
        drop(self.child.child().stdin.take());
        drop(self.child.child().wait());
        drop(self.host.stop());
    }

    pub fn host(&self) -> &RunningCompositor {
        &self.host
    }

    pub fn frame(&self) -> Result<CapturedFrame, String> {
        self.host.render_frame().map_err(described)
    }

    pub fn reported_lines(&self) -> Vec<String> {
        let mut received = self.received.borrow_mut();
        received.extend(self.lines.try_iter());
        received.clone()
    }
}

pub fn with_hosted(
    scenario: &str,
    body: impl FnOnce(&HostedRun) -> Result<(), String>,
) -> Result<(), String> {
    let directory = runtime_directory("openlde-nested-resize-").map_err(described)?;
    HostedRun::start(scenario, directory.path()).and_then(|run| {
        let outcome = body(&run);
        run.finish();
        outcome
    })
}
