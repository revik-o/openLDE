use std::collections::HashMap;
use std::fs::File;
use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::Duration;

use bon::Builder;
use rustix::process::{Pid, Signal, kill_process};

use crate::ImageBuffer;
use crate::guest_capture::{capture_frame, compositor_socket_path};
use crate::guest_observation::observe;
use crate::guest_report::GuestReport;
use crate::process_waiting::wait_for_exit;
use crate::step::Step;

const SIGNAL_DEADLINE: Duration = Duration::from_secs(20);

#[derive(Builder)]
pub(crate) struct GuestSession {
    build_directory: PathBuf,
    output_directory: PathBuf,
    #[builder(skip)]
    processes: HashMap<String, Child>,
    #[builder(skip)]
    last_frame: Option<ImageBuffer>,
    #[builder(skip)]
    last_exit_code: Option<i64>,
    #[builder(skip)]
    last_process_identifier: Option<u32>,
}

fn named_signal(name: &str) -> InputOutputResult<Signal> {
    match name.trim_start_matches("SIG") {
        "TERM" => Ok(Signal::TERM),
        "INT" => Ok(Signal::INT),
        "HUP" => Ok(Signal::HUP),
        "KILL" => Ok(Signal::KILL),
        "USR1" => Ok(Signal::USR1),
        "USR2" => Ok(Signal::USR2),
        _ => Err(InputOutputError::other(format!("unknown signal {name}"))),
    }
}

impl GuestSession {
    pub(crate) fn last_frame(&self) -> Option<&ImageBuffer> {
        self.last_frame.as_ref()
    }

    pub(crate) fn last_exit_code(&self) -> Option<i64> {
        self.last_exit_code
    }

    pub(crate) fn perform(
        &mut self,
        (index, step): (usize, &Step),
        report: &mut GuestReport,
    ) -> InputOutputResult<()> {
        match step {
            Step::Launch { application } => self.launch(application),
            Step::Wait {
                duration_milliseconds,
            } => {
                sleep(Duration::from_millis(*duration_milliseconds));
                Ok(())
            }
            Step::Capture { name, .. } => self.capture(name),
            Step::Signal {
                application,
                signal,
            } => self.signal(application, signal),
            Step::Expect { property, equals } => {
                report.record(index, observe(property, equals, self));
                Ok(())
            }
        }
    }

    fn launch(&mut self, application: &str) -> InputOutputResult<()> {
        let log = File::create(self.output_directory.join(format!("{application}.log")))?;
        let child = Command::new(self.build_directory.join(application))
            .stdin(Stdio::null())
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?;
        self.last_process_identifier = Some(child.id());
        self.processes.insert(application.to_owned(), child);
        Ok(())
    }

    fn capture(&mut self, name: &str) -> InputOutputResult<()> {
        let identifier = self
            .last_process_identifier
            .ok_or_else(|| InputOutputError::other("capture needs a launched application"))?;
        let frame = capture_frame(&compositor_socket_path(identifier)?)?;
        frame
            .write_png(&self.output_directory.join(format!("{name}.png")))
            .map_err(|error| InputOutputError::other(format!("cannot write {name}: {error:?}")))?;
        self.last_frame = Some(frame);
        Ok(())
    }

    fn signal(&mut self, application: &str, signal: &str) -> InputOutputResult<()> {
        let mut child = self
            .processes
            .remove(application)
            .ok_or_else(|| InputOutputError::other(format!("{application} is not running")))?;
        kill_process(Pid::from_child(&child), named_signal(signal)?)?;
        let status = wait_for_exit(&mut child, SIGNAL_DEADLINE)?
            .ok_or_else(|| InputOutputError::other(format!("{application} did not exit")))?;
        self.last_exit_code = Some(status.code().map_or(-1, i64::from));
        Ok(())
    }

    pub(crate) fn stop_all(&mut self) {
        self.processes.drain().for_each(|(_, mut child)| {
            let _ = child.kill();
            let _ = child.wait();
        });
    }
}
