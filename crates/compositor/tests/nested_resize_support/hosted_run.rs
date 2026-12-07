use std::cell::RefCell;
use std::env::{current_exe, temp_dir};
use std::fmt::Debug;
use std::fs::{create_dir_all, remove_dir_all};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio, id};
use std::sync::mpsc::{Receiver, channel};
use std::thread::spawn;
use std::time::Duration;

use bon::Builder;
use openlde_compositor::{CapturedFrame, Compositor, RunningCompositor, ToplevelSnapshot};

use super::waiting::wait_for;

pub const HOSTED_SCENARIO: &str = "OPENLDE_NESTED_RESIZE_SCENARIO";
const HOST_WINDOW_TITLE: &str = "openLDE";
type Mode = (i32, i32);
const WAIT: Duration = Duration::from_secs(20);

#[derive(Builder)]
pub struct HostedRun {
    host: RunningCompositor,
    child: Child,
    lines: Receiver<String>,
    #[builder(default)]
    modes: RefCell<Vec<(i32, i32)>>,
}

fn described(error: impl Debug) -> String {
    format!("{error:?}")
}

fn parse_mode(line: &str) -> Option<(i32, i32)> {
    let mut words = line.split_whitespace();
    (words.next() == Some("output")).then_some(())?;
    Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
}

impl HostedRun {
    fn start(scenario: &str, directory: &Path) -> Result<Self, String> {
        let host = Compositor::builder()
            .runtime_directory(directory.to_path_buf())
            .socket_name("host")
            .build()
            .start_headless()
            .map_err(described)?;
        let mut child = Command::new(current_exe().map_err(described)?)
            .env(HOSTED_SCENARIO, scenario)
            .env("XDG_RUNTIME_DIR", directory)
            .env("WAYLAND_DISPLAY", host.socket_path())
            .env("LIBGL_ALWAYS_SOFTWARE", "1")
            .env("MESA_SHADER_CACHE_DISABLE", "true")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DISPLAY")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(described)?;
        let output = child.stdout.take().ok_or("child has no output")?;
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
        drop(self.child.stdin.take());
        drop(self.child.wait());
        drop(self.host.stop());
    }

    pub fn frame(&self) -> Result<CapturedFrame, String> {
        self.host.render_frame().map_err(described)
    }

    fn host_buffer_size(&self) -> Result<(i32, i32), String> {
        self.frame()?;
        let snapshots = self.host.toplevel_snapshots().map_err(described)?;
        Ok(snapshots
            .iter()
            .find(|snapshot| snapshot.title() == HOST_WINDOW_TITLE)
            .map_or((0, 0), ToplevelSnapshot::size))
    }

    pub fn initial_buffer_size(&self) -> Result<(i32, i32), String> {
        wait_for(
            ("the host must show the openLDE window", WAIT),
            || self.host_buffer_size(),
            |size| *size != (0, 0),
        )
    }

    pub fn changed_buffer_size(&self, previous: (i32, i32)) -> Result<(i32, i32), String> {
        wait_for(
            (
                "the openLDE window must submit a buffer of a new size",
                WAIT,
            ),
            || self.host_buffer_size(),
            |size| *size != previous && *size != (0, 0),
        )
    }

    pub fn wait_for_mode(&self, expected: Option<(i32, i32)>) -> Result<Vec<Mode>, String> {
        let description = format!("the nested output must announce {expected:?} (None: any mode)");
        wait_for(
            (&description, WAIT),
            || {
                let mut modes = self.modes.borrow_mut();
                modes.extend(self.lines.try_iter().filter_map(|line| parse_mode(&line)));
                Ok(modes.clone())
            },
            |modes| expected.map_or(!modes.is_empty(), |mode| modes.contains(&mode)),
        )
    }

    pub fn resize_host_window(&self, size: (i32, i32)) -> Result<(), String> {
        wait_for(
            ("the host must accept a resize of the openLDE window", WAIT),
            || Ok(self.host.resize_toplevel(HOST_WINDOW_TITLE, size).is_ok()),
            |accepted| *accepted,
        )
        .map(drop)
    }
}

pub fn with_hosted(
    scenario: &str,
    body: impl FnOnce(&HostedRun) -> Result<(), String>,
) -> Result<(), String> {
    let directory = temp_dir().join(format!("openlde-nested-resize-{}-{scenario}", id()));
    create_dir_all(&directory).map_err(described)?;
    let outcome = HostedRun::start(scenario, &directory).and_then(|run| {
        let outcome = body(&run);
        run.finish();
        outcome
    });
    drop(remove_dir_all(&directory));
    outcome
}
