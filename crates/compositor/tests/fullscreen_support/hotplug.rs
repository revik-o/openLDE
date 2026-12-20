use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

use crate::fullscreen_support::seen::Seen;
use crate::fullscreen_support::two_outputs::{TITLE, TwoOutputs, open_records, open_two_outputs};
use crate::fullscreen_support::{Covering, await_seen, covering_of, covers, restored_seen};
use crate::output_hotplug_support::records::output;
use crate::output_hotplug_support::window_driver::drag_to;

const FIRST: (u32, u32) = (1280, 800);
const SECOND: (u32, u32) = (1024, 768);
const THIRD: (u32, u32) = (1440, 900);
const SCREENS: [(u32, u32); 3] = [FIRST, SECOND, THIRD];
const OFFSET_IN_FIRST: (i32, i32) = (300, 150);
const GROWN: (u32, u32) = (1920, 1080);
const SHRUNK: (u32, u32) = (600, 500);

type Scenario<Outcome> = Option<(Outcome, Outcome)>;
type Returned = (Covering, Covering, Seen);

fn area(left: u32, (width, height): (u32, u32)) -> Rectangle {
    Rectangle::builder()
        .x(left.cast_signed())
        .y(0)
        .width(width.cast_signed())
        .height(height.cast_signed())
        .build()
}

fn open_three_outputs() -> Option<TwoOutputs> {
    let records = (1..)
        .zip(SCREENS)
        .map(|(number, size)| output(number, size))
        .collect();
    open_records(records, [FIRST, SECOND])
}

fn unplug(desktop: &TwoOutputs, number: u64) -> Option<()> {
    desktop
        .running
        .disconnect_output(OutputIdentifier::new(number))
        .ok()
}

fn replug(desktop: &TwoOutputs, (number, size): (u64, (u32, u32))) -> Option<()> {
    let record = OutputRecord {
        name: format!("TEST-{number}"),
        ..output(number + 3, size)
    };
    desktop.running.connect_output(record).ok()
}

fn covering_once(desktop: &mut TwoOutputs, wanted: Rectangle) -> Covering {
    await_seen(|| desktop.observe(), |seen| covers(seen, wanted)).1
}

fn ask_for(desktop: &mut TwoOutputs, number: u64, wanted: Rectangle) -> Option<Covering> {
    let name = format!("TEST-{number}");
    desktop
        .client
        .request_fullscreen_on(&desktop.window, &name)
        .ok()?;
    Some(covering_once(desktop, wanted))
}

fn maximize_on_first(desktop: &mut TwoOutputs) -> Option<()> {
    let maximized = restored_seen(area(0, FIRST), true);
    desktop.client.request_maximize(&desktop.window).ok()?;
    let seen = await_seen(|| desktop.observe(), |seen| *seen == maximized);
    (seen == maximized).then_some(())
}

fn leave(desktop: &mut TwoOutputs, restored: Seen) -> Option<Seen> {
    desktop.client.request_unfullscreen(&desktop.window).ok()?;
    Some(await_seen(|| desktop.observe(), |seen| *seen == restored))
}

fn both_returned(unplugged: [u64; 2]) -> Scenario<Returned> {
    let mut desktop = open_three_outputs()?;
    maximize_on_first(&mut desktop)?;
    ask_for(&mut desktop, 2, area(FIRST.0, SECOND))?;
    unplugged
        .into_iter()
        .try_for_each(|number| unplug(&desktop, number))?;
    let away = covering_once(&mut desktop, area(0, THIRD));
    replug(&desktop, (1, FIRST))?;
    replug(&desktop, (2, SECOND))?;
    let second_returned = area(THIRD.0 + FIRST.0, SECOND);
    let back = covering_once(&mut desktop, second_returned);
    let restored = restored_seen(area(THIRD.0, FIRST), true);
    let after = leave(&mut desktop, restored)?;
    let expected = (
        covering_of(area(0, THIRD)),
        covering_of(second_returned),
        restored,
    );
    Some(((away, back, after), expected))
}

pub fn maximized_left_after_both_outputs_returned() -> Scenario<[Returned; 2]> {
    let (second_first, expected_second_first) = both_returned([2, 1])?;
    let (first_first, expected_first_first) = both_returned([1, 2])?;
    Some((
        [second_first, first_first],
        [expected_second_first, expected_first_first],
    ))
}

fn fullscreen_on_second_after_unplugging_first(desktop: &mut TwoOutputs) -> Option<()> {
    maximize_on_first(desktop)?;
    ask_for(desktop, 2, area(FIRST.0, SECOND))?;
    unplug(desktop, 1)?;
    covering_once(desktop, area(0, SECOND));
    Some(())
}

pub fn maximized_left_after_a_later_request() -> Scenario<Returned> {
    let mut desktop = open_three_outputs()?;
    fullscreen_on_second_after_unplugging_first(&mut desktop)?;
    let third = area(SECOND.0, THIRD);
    let asked = ask_for(&mut desktop, 3, third)?;
    replug(&desktop, (1, FIRST))?;
    let returned = covering_once(&mut desktop, third);
    let restored = restored_seen(area(SECOND.0 + THIRD.0, FIRST), true);
    let after = leave(&mut desktop, restored)?;
    let expected = (covering_of(third), covering_of(third), restored);
    Some(((asked, returned, after), expected))
}

pub fn maximized_again_when_the_output_returns_after_leaving() -> Scenario<(Seen, Seen)> {
    let mut desktop = open_two_outputs()?;
    fullscreen_on_second_after_unplugging_first(&mut desktop)?;
    let on_remaining = restored_seen(area(0, SECOND), true);
    let left = leave(&mut desktop, on_remaining)?;
    replug(&desktop, (1, FIRST))?;
    let returned = restored_seen(area(SECOND.0, FIRST), true);
    let back = await_seen(|| desktop.observe(), |seen| *seen == returned);
    Some(((left, back), (on_remaining, returned)))
}

pub fn floating_again_when_the_output_returns_after_leaving() -> Scenario<Seen> {
    let mut desktop = open_two_outputs()?;
    let floating = drag_to(
        &desktop.running,
        (&mut desktop.client, &desktop.window),
        (TITLE, OFFSET_IN_FIRST),
    )?;
    ((floating.x, floating.y) == OFFSET_IN_FIRST).then_some(())?;
    ask_for(&mut desktop, 2, area(FIRST.0, SECOND))?;
    unplug(&desktop, 1)?;
    covering_once(&mut desktop, area(0, SECOND));
    desktop.client.request_unfullscreen(&desktop.window).ok()?;
    await_seen(|| desktop.observe(), |seen| !seen.0.0);
    replug(&desktop, (1, FIRST))?;
    let returned = Rectangle {
        x: floating.x + SECOND.0.cast_signed(),
        ..floating
    };
    let expected = restored_seen(returned, false);
    let seen = await_seen(|| desktop.observe(), |seen| *seen == expected);
    Some((seen, expected))
}

pub fn maximized_again_when_the_only_output_returns_after_leaving() -> Scenario<Seen> {
    let mut desktop = open_records(vec![output(1, FIRST)], [FIRST, FIRST])?;
    maximize_on_first(&mut desktop)?;
    ask_for(&mut desktop, 1, area(0, FIRST))?;
    unplug(&desktop, 1)?;
    desktop.client.request_unfullscreen(&desktop.window).ok()?;
    await_seen(|| desktop.observe(), |seen| !seen.0.0);
    replug(&desktop, (1, SECOND))?;
    let expected = restored_seen(area(0, SECOND), true);
    let seen = await_seen(|| desktop.observe(), |seen| *seen == expected);
    Some((seen, expected))
}

fn covering_after_first_resized(
    desktop: &mut TwoOutputs,
    (width, height): (u32, u32),
    wanted: Rectangle,
) -> Option<Covering> {
    desktop.running.resize_host(width, height).ok()?;
    Some(covering_once(desktop, wanted))
}

fn resized_under_fullscreen(
    index: usize,
    size: (u32, u32),
    wanted: Rectangle,
) -> Scenario<(Covering, Covering)> {
    let mut desktop = open_two_outputs()?;
    let (before, expected_before) = desktop.covering_after_asking_for(index)?;
    let after = covering_after_first_resized(&mut desktop, size, wanted)?;
    Some(((before, after), (expected_before, covering_of(wanted))))
}

pub fn covering_after_a_neighbour_grew() -> Scenario<(Covering, Covering)> {
    resized_under_fullscreen(1, GROWN, area(GROWN.0, SECOND))
}

pub fn covering_after_its_own_output_shrank() -> Scenario<(Covering, Covering)> {
    resized_under_fullscreen(0, SHRUNK, area(0, SHRUNK))
}

pub fn maximized_left_after_a_neighbour_shift() -> Scenario<Returned> {
    let mut desktop = open_two_outputs()?;
    maximize_on_first(&mut desktop)?;
    let (on_second, expected_on_second) = desktop.covering_after_asking_for(1)?;
    let moved = area(GROWN.0, SECOND);
    let shifted = covering_after_first_resized(&mut desktop, GROWN, moved)?;
    let restored = restored_seen(area(0, GROWN), true);
    let after = leave(&mut desktop, restored)?;
    let expected = (expected_on_second, covering_of(moved), restored);
    Some(((on_second, shifted, after), expected))
}
