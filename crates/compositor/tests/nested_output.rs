mod buffer_support;
mod host_environment;
mod output_scale_support;
mod registry_support;

#[path = "nested_output_support/bound_output.rs"]
mod bound_output;
#[path = "nested_resize_support/harness.rs"]
mod harness;
#[path = "nested_resize_support/hosted_run.rs"]
mod hosted_run;
#[path = "nested_output_support/pointed.rs"]
mod pointed;
#[path = "nested_resize_support/selection.rs"]
mod selection;
#[path = "nested_output_support/suspended_process.rs"]
mod suspended_process;
#[path = "nested_resize_support/waiting.rs"]
mod waiting;

use std::fmt::Debug;
use std::path::Path;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use bound_output::BoundOutput;
use harness::{Scenario, run_suite, serve_nested};
use hosted_run::{HostedRun, with_hosted};
use openlde_compositor::{Compositor, HeadlessOutput, RunningCompositor};
use openlde_end_to_end_testing::{TestClient, runtime_directory};
use output_scale_support::{await_surface_state, map_window, refresh_preferred_scale};
use pointed::{expect_motion_at_the_new_scale, observe_pointer};
use tempfile::TempDir;
use waiting::wait_for;

const RESCALE: &str = "host_rescale_is_announced";
const NEAR_ZERO: &str = "host_resize_to_a_near_zero_logical_size_is_ignored";
const POINTER: &str = "pointer_motion_after_a_host_rescale_arrives_at_the_new_logical_position";
const SCENARIOS: [Scenario; 3] = [
    (RESCALE, host_rescale_is_announced),
    (
        NEAR_ZERO,
        host_resize_to_a_near_zero_logical_size_is_ignored,
    ),
    (
        POINTER,
        pointer_motion_after_a_host_rescale_arrives_at_the_new_logical_position,
    ),
];
const WAIT: Duration = Duration::from_secs(20);
const POLL_INTERVAL: Duration = Duration::from_millis(50);

type Told = [i32; 6];
type Announced = ((i32, i32), i32, (i32, i32));

fn described(error: impl Debug) -> String {
    format!("{error:?}")
}

fn announced(client: &TestClient) -> Result<Announced, String> {
    let outputs = client.outputs().map_err(described)?;
    let output = outputs.first().ok_or("no output is announced")?;
    let (width, height, _) = output.mode();
    Ok(((width, height), output.scale(), output.logical_size()))
}

fn parse_told(line: &str) -> Option<Told> {
    let numbers = line.strip_prefix("told ")?.split_whitespace();
    let values: Result<Vec<i32>, _> = numbers.map(str::parse).collect();
    Told::try_from(values.ok()?).ok()
}

fn wait_until_told(
    run: &HostedRun,
    description: &str,
    accept: impl Fn(&Told) -> bool,
) -> Result<Told, String> {
    let latest = || {
        run.frame()?;
        let lines = run.reported_lines();
        Ok(lines.iter().filter_map(|line| parse_told(line)).next_back())
    };
    wait_for((description, WAIT), latest, |told| {
        told.as_ref().is_some_and(&accept)
    })?
    .ok_or_else(|| description.to_owned())
}
fn host_rescale_is_announced() -> Result<(), String> {
    with_hosted(RESCALE, |run| {
        let before = wait_until_told(
            run,
            "the nested client must first be told scale 1",
            |&[_, _, scale, _, _, preferred]| (scale, preferred) == (1, 1),
        )?;
        let [width, height, _, logical_width, logical_height, _] = before;
        run.host().rescale_host(2.0).map_err(described)?;
        let expected = [width * 2, height * 2, 2, logical_width, logical_height, 2];
        let description = format!(
            "after the host rescales to 2 the nested client must be told {expected:?} \
             (mode and wl_output.scale on the binding made before the change, logical size, \
             preferred surface scale)"
        );
        wait_until_told(run, &description, |told| *told == expected).map(drop)
    })
}

fn expect_announced(client: &TestClient, expected: Announced, when: &str) -> Result<(), String> {
    sleep(POLL_INTERVAL);
    let told = announced(client)?;
    (told == expected).then_some(()).ok_or_else(|| {
        format!(
            "{when} the output must be announced as {expected:?} (mode, scale, logical size), \
             got {told:?}"
        )
    })
}

fn headless_with_client(
    width: u32,
    socket_name: &str,
) -> Result<(TempDir, RunningCompositor, TestClient), String> {
    let directory = runtime_directory("openlde-nested-output-").map_err(described)?;
    let output = HeadlessOutput::builder()
        .width(width)
        .height(600)
        .scale(1.0)
        .build();
    let compositor = Compositor::builder()
        .headless_output(output)
        .runtime_directory(directory.path().to_path_buf())
        .socket_name(socket_name)
        .build()
        .start_headless()
        .map_err(described)?;
    let client = TestClient::connect(compositor.socket_path()).map_err(described)?;
    Ok((directory, compositor, client))
}

fn narrow_host_keeps_its_scale() -> Result<(), String> {
    let (_directory, compositor, client) = headless_with_client(1, "narrow")?;
    let valid = ((1, 600), 2, (1, 400));
    compositor.rescale_host(1.5).ok();
    expect_announced(&client, valid, "at scale 1.5, where 1 px is 1 logical px,")?;
    compositor.rescale_host(3.0).ok();
    expect_announced(&client, valid, "at scale 3, where 1 px rounds to zero,")?;
    compositor.stop().map_err(described)
}

fn near_zero_resize_keeps_the_earlier_mode() -> Result<(), String> {
    let (_directory, compositor, client) = headless_with_client(600, "resized")?;
    compositor.rescale_host(3.0).ok();
    expect_announced(&client, ((600, 600), 3, (200, 200)), "after a rescale to 3")?;
    let resized = ((900, 600), 3, (300, 200));
    compositor.resize_host(900, 600).ok();
    expect_announced(
        &client,
        resized,
        "after a host resize to 900x600 px at scale 3",
    )?;
    compositor.resize_host(1, 900).ok();
    expect_announced(
        &client,
        resized,
        "after a resize to 1x900 px, 0 logical px wide,",
    )?;
    compositor.stop().map_err(described)
}
fn host_resize_to_a_near_zero_logical_size_is_ignored() -> Result<(), String> {
    narrow_host_keeps_its_scale()?;
    near_zero_resize_keeps_the_earlier_mode()
}
fn pointer_motion_after_a_host_rescale_arrives_at_the_new_logical_position() -> Result<(), String> {
    with_hosted(POINTER, expect_motion_at_the_new_scale)
}

fn observe_scale(socket_path: &Path) -> Result<(), String> {
    let client = TestClient::connect(socket_path).map_err(described)?;
    let mut bound = BoundOutput::connect(socket_path)?;
    let mut surface = map_window(socket_path).map_err(described)?;
    await_surface_state(&mut surface).map_err(described)?;
    let mut reported = None;
    loop {
        let preferred = refresh_preferred_scale(&mut surface).map_err(described)?;
        let (mode, scale) = bound.refresh()?;
        let (_, _, logical) = announced(&client)?;
        let preferred = preferred.unwrap_or(1);
        let told = [mode.0, mode.1, scale, logical.0, logical.1, preferred];
        if reported != Some(told) {
            reported = Some(told);
            println!("told {}", told.map(|value| value.to_string()).join(" "));
        }
        sleep(POLL_INTERVAL);
    }
}

fn hosted(scenario: &str) -> Result<(), String> {
    if scenario == POINTER {
        serve_nested(observe_pointer)
    } else {
        serve_nested(observe_scale)
    }
}

fn main() -> ExitCode {
    run_suite(include_str!("nested_output.rs"), &SCENARIOS, hosted)
}
