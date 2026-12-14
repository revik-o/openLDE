use std::time::Duration;

use openlde_compositor::ToplevelSnapshot;

use super::hosted_run::HostedRun;
use super::waiting::wait_for;

const HOST_WINDOW_TITLE: &str = "openLDE";
type Mode = (i32, i32);
const WAIT: Duration = Duration::from_secs(20);

fn parse_mode(line: &str) -> Option<(i32, i32)> {
    let mut words = line.split_whitespace();
    (words.next() == Some("output")).then_some(())?;
    Some((words.next()?.parse().ok()?, words.next()?.parse().ok()?))
}

impl HostedRun {
    fn host_buffer_size(&self) -> Result<(i32, i32), String> {
        self.frame()?;
        let snapshots = self
            .host()
            .toplevel_snapshots()
            .map_err(|error| format!("{error:?}"))?;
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
                let lines = self.reported_lines();
                Ok(lines.iter().filter_map(|line| parse_mode(line)).collect())
            },
            |modes: &Vec<Mode>| expected.map_or(!modes.is_empty(), |mode| modes.contains(&mode)),
        )
    }

    pub fn resize_host_window(&self, size: (i32, i32)) -> Result<(), String> {
        wait_for(
            ("the host must accept a resize of the openLDE window", WAIT),
            || Ok(self.host().resize_toplevel(HOST_WINDOW_TITLE, size).is_ok()),
            |accepted| *accepted,
        )
        .map(drop)
    }
}
