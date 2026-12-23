use std::collections::HashMap;
use std::io::{Error as InputOutputError, Result as InputOutputResult};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::thread::sleep;
use std::time::{Duration, Instant};

use bon::Builder;
use rustix::process::{Pid, Signal, kill_process};

use crate::ImageBuffer;
use crate::expectation_check::resolve;
use crate::expected_value::ExpectedValue;
use crate::guest_capture::{capture_frame, compositor_socket_name, compositor_socket_path};
use crate::guest_launch::GuestLaunch;
use crate::guest_observation::observe;
use crate::guest_report::GuestReport;
use crate::process_waiting::wait_for_exit;
use crate::step::Step;
use crate::virtual_input_devices::VirtualInputDevices;

const COMPOSITOR: &str = "openlde";
const SIGNAL_DEADLINE: Duration = Duration::from_secs(20);
const OBSERVATION_INTERVAL: Duration = Duration::from_millis(100);
const FRAME_PROPERTY_PREFIX: &str = "frame_";

#[derive(Builder)]
pub(crate) struct GuestSession {
    build_directory: PathBuf,
    output_directory: PathBuf,
    theme: String,
    input: InputOutputResult<VirtualInputDevices>,
    #[builder(skip)]
    processes: HashMap<String, Child>,
    #[builder(skip)]
    last_frame: Option<ImageBuffer>,
    #[builder(skip)]
    last_exit_code: Option<i64>,
    #[builder(skip)]
    preceding_capture: Option<String>,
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

    pub(crate) fn output_directory(&self) -> &Path {
        &self.output_directory
    }

    pub(crate) fn last_exit_code(&self) -> Option<i64> {
        self.last_exit_code
    }

    pub(crate) fn perform(
        &mut self,
        (index, step): (usize, &Step),
        report: &mut GuestReport,
    ) -> InputOutputResult<()> {
        let preceding_capture = self.preceding_capture.take();
        match step {
            Step::Launch { application } => self.launch(application),
            Step::Wait {
                duration_milliseconds,
            } => {
                sleep(Duration::from_millis(*duration_milliseconds));
                Ok(())
            }
            Step::Capture { name, .. } => {
                self.capture(name)?;
                self.preceding_capture = Some(name.clone());
                Ok(())
            }
            Step::Signal {
                application,
                signal,
            } => self.signal(application, signal),
            Step::Expect {
                property,
                equals,
                within_milliseconds,
            } => {
                let observed = match within_milliseconds {
                    Some(milliseconds) => {
                        let frame_name = preceding_capture
                            .unwrap_or_else(|| format!("expect_{}", index.saturating_add(1)));
                        self.observe_until((property, equals), (*milliseconds, &frame_name))
                    }
                    None => observe(property, equals, self),
                };
                report.record(index, observed);
                Ok(())
            }
            Step::TypeText { .. } | Step::Key { .. } | Step::TouchpadSwipe { .. } => {
                self.play_input(step)
            }
        }
    }

    fn observe_until(
        &mut self,
        (property, equals): (&str, &ExpectedValue),
        (milliseconds, frame_name): (u64, &str),
    ) -> ExpectedValue {
        let expected = resolve(property, equals, &self.theme).unwrap_or_else(|_| equals.clone());
        let deadline = Instant::now() + Duration::from_millis(milliseconds);
        loop {
            let observed = match self.capture_for(property, frame_name) {
                Ok(()) => observe(property, equals, self),
                Err(error) => ExpectedValue::Text(error.to_string()),
            };
            if observed == expected || Instant::now() >= deadline {
                return observed;
            }
            sleep(OBSERVATION_INTERVAL);
        }
    }

    fn capture_for(&mut self, property: &str, frame_name: &str) -> InputOutputResult<()> {
        if property.starts_with(FRAME_PROPERTY_PREFIX) {
            self.capture(frame_name)
        } else {
            Ok(())
        }
    }

    fn play_input(&mut self, step: &Step) -> InputOutputResult<()> {
        self.input
            .as_mut()
            .map_err(|error| {
                InputOutputError::other(format!("virtual input is unavailable: {error}"))
            })?
            .perform(step)
    }

    fn launch(&mut self, application: &str) -> InputOutputResult<()> {
        let display = (application != COMPOSITOR)
            .then(|| self.processes.get(COMPOSITOR))
            .flatten()
            .map(|compositor| compositor_socket_name(compositor.id()));
        let child = GuestLaunch::builder()
            .build_directory(self.build_directory.clone())
            .output_directory(self.output_directory.clone())
            .application(application.to_owned())
            .maybe_display(display)
            .build()
            .spawn()?;
        self.processes.insert(application.to_owned(), child);
        Ok(())
    }

    fn capture(&mut self, name: &str) -> InputOutputResult<()> {
        let identifier = self
            .processes
            .get(COMPOSITOR)
            .map(Child::id)
            .ok_or_else(|| InputOutputError::other("capture needs a running openlde"))?;
        let frame = capture_frame(&compositor_socket_path(identifier)?)?;
        frame
            .write_png(&self.output_directory.join(format!("{name}.png")))
            .map_err(|error| InputOutputError::other(format!("cannot write {name}: {error:?}")))?;
        self.last_frame = Some(frame);
        Ok(())
    }

    fn signal(&mut self, application: &str, signal: &str) -> InputOutputResult<()> {
        let child = self
            .processes
            .get_mut(application)
            .ok_or_else(|| InputOutputError::other(format!("{application} is not running")))?;
        kill_process(Pid::from_child(child), named_signal(signal)?)?;
        let status = wait_for_exit(child, SIGNAL_DEADLINE)?
            .ok_or_else(|| InputOutputError::other(format!("{application} did not exit")))?;
        self.processes.remove(application);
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
