use std::fmt::Debug;
use std::path::Path;
use std::process::id;
use std::thread::sleep;
use std::time::Duration;

use openlde_end_to_end_testing::{Colour, PointerEvent, TestClient, TestWindow, WindowRequest};

use crate::hosted_run::HostedRun;
use crate::suspended_process::SuspendedProcess;
use crate::waiting::wait_for;

const READY: &str = "pointer window ready in process ";
const POINTED: &str = "pointed ";
const HOST_WINDOW: &str = "openLDE";
const ENTRY: (i32, i32) = (520, 360);
const FIRST: (i32, i32) = (500, 340);
const SECOND: (i32, i32) = (440, 300);
const TOLERANCE: f64 = 1.0;
const WAIT: Duration = Duration::from_secs(20);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

type Position = (f64, f64);

fn described(error: impl Debug) -> String {
    format!("{error:?}")
}

pub fn observe_pointer(socket_path: &Path) -> Result<(), String> {
    let mut client = TestClient::connect(socket_path).map_err(described)?;
    let request = WindowRequest::builder()
        .title("Pointed")
        .application_identifier("org.openlde.Pointed")
        .width(600)
        .height(400)
        .colour(Colour::opaque(90, 60, 30))
        .build();
    let window = client.open_window(&request).map_err(described)?;
    println!("{READY}{}", id());
    report_positions(&mut client, &window)
}

fn report_positions(client: &mut TestClient, window: &TestWindow) -> Result<(), String> {
    let mut reported = 0;
    loop {
        client.global_interfaces().map_err(described)?;
        client.dispatch_pending().map_err(described)?;
        let events = window.pointer_events();
        events
            .iter()
            .skip(reported)
            .filter_map(position)
            .for_each(|(x, y)| println!("{POINTED}{x} {y}"));
        reported = events.len();
        sleep(POLL_INTERVAL);
    }
}

fn position(event: &PointerEvent) -> Option<Position> {
    match *event {
        PointerEvent::Enter { x, y } | PointerEvent::Motion { x, y } => Some((x, y)),
        _ => None,
    }
}

fn parse_position(line: &str) -> Option<Position> {
    let (x, y) = line.strip_prefix(POINTED)?.split_once(' ')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn near(left: Position, right: Position) -> bool {
    (left.0 - right.0).abs() <= TOLERANCE && (left.1 - right.1).abs() <= TOLERANCE
}

fn positions(run: &HostedRun) -> Result<Vec<Position>, String> {
    run.frame()?;
    let lines = run.reported_lines();
    Ok(lines
        .iter()
        .filter_map(|line| parse_position(line))
        .collect())
}

fn nested_process(run: &HostedRun) -> Result<u32, String> {
    let ready = || {
        run.frame()?;
        let lines = run.reported_lines();
        Ok(lines
            .iter()
            .find_map(|line| line.strip_prefix(READY)?.parse::<u32>().ok()))
    };
    wait_for(
        ("the nested client must open its window", WAIT),
        ready,
        Option::is_some,
    )?
    .ok_or_else(|| "the nested client reported no process".to_owned())
}

fn window_origin(run: &HostedRun) -> Result<(i32, i32), String> {
    let frame = run.host().window_frame(HOST_WINDOW).map_err(described)?;
    let frame = frame.ok_or("the host has no nested window")?;
    Ok((frame.x, frame.y))
}

fn move_host_pointer(
    run: &HostedRun,
    origin: (i32, i32),
    offset: (i32, i32),
) -> Result<(), String> {
    let x = f64::from(origin.0 + offset.0);
    let y = f64::from(origin.1 + offset.1);
    run.host().move_pointer_to(x, y).map_err(described)
}

fn rescale_then_move(run: &HostedRun, process: u32) -> Result<(), String> {
    let _suspended = SuspendedProcess::suspend(process)?;
    run.host().rescale_host(2.0).map_err(described)?;
    let origin = window_origin(run)?;
    move_host_pointer(run, origin, SECOND)
}

fn wait_until_pointed(
    run: &HostedRun,
    description: &str,
    accept: impl Fn(Position) -> bool,
) -> Result<Position, String> {
    wait_for(
        (description, WAIT),
        || positions(run),
        |seen| seen.last().is_some_and(|&latest| accept(latest)),
    )?
    .pop()
    .ok_or_else(|| description.to_owned())
}

pub fn expect_motion_at_the_new_scale(run: &HostedRun) -> Result<(), String> {
    let process = nested_process(run)?;
    let origin = window_origin(run)?;
    move_host_pointer(run, origin, ENTRY)?;
    move_host_pointer(run, origin, FIRST)?;
    let before = wait_until_pointed(run, "the nested client must receive a motion", |_| true)?;
    rescale_then_move(run, process)?;
    let expected = (
        before.0 + f64::from(SECOND.0 - FIRST.0),
        before.1 + f64::from(SECOND.1 - FIRST.1),
    );
    let description = format!(
        "a motion sent right after the host rescales to 2 must reach the nested client at \
         {expected:?}, the new logical position"
    );
    wait_until_pointed(run, &description, |latest| near(latest, expected)).map(drop)
}
