use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};

use super::seen::Seen;
use super::two_outputs::{SIZES, TITLE, TwoOutputs, open_two_outputs, output_area};
use super::{Covering, await_seen, covering_of, covers, restored_seen};
use crate::output_hotplug_support::records::output;

const RETURNED_IDENTIFIER: u64 = 3;

type Returned = ([Covering; 2], Seen);

fn remaining_area(removed: usize) -> Option<Rectangle> {
    let kept = output_area(1 - removed)?;
    Some(Rectangle { x: 0, ..kept })
}

fn leave_after_return(
    desktop: &mut TwoOutputs,
    removed: usize,
    restored: Seen,
) -> Option<Returned> {
    let remaining = remaining_area(removed)?;
    let identifier = u64::try_from(removed).ok()? + 1;
    let on_second = desktop.covering_after_asking_for(1)?.0;
    desktop
        .running
        .disconnect_output(OutputIdentifier::new(identifier))
        .ok()?;
    let moved = await_seen(|| desktop.observe(), |seen| covers(seen, remaining)).1;
    let record = OutputRecord {
        name: format!("TEST-{identifier}"),
        ..output(RETURNED_IDENTIFIER, *SIZES.get(removed)?)
    };
    desktop.running.connect_output(record).ok()?;
    desktop.observe();
    desktop.client.request_unfullscreen(&desktop.window).ok()?;
    let after = await_seen(|| desktop.observe(), |seen| *seen == restored);
    Some(([on_second, moved], after))
}

fn expected(removed: usize, restored: Seen) -> Option<Returned> {
    let covered = [
        covering_of(output_area(1)?),
        covering_of(remaining_area(removed)?),
    ];
    Some((covered, restored))
}

fn maximized_on_first(removed: usize, restored: Seen) -> Option<(Returned, Returned)> {
    let mut desktop = open_two_outputs()?;
    let maximized = restored_seen(output_area(0)?, true);
    desktop.client.request_maximize(&desktop.window).ok()?;
    await_seen(|| desktop.observe(), |seen| *seen == maximized);
    let returned = leave_after_return(&mut desktop, removed, restored)?;
    Some((returned, expected(removed, restored)?))
}

pub fn maximized_left_after_the_output_returned() -> Option<(Returned, Returned)> {
    maximized_on_first(1, restored_seen(output_area(0)?, true))
}

pub fn maximized_left_after_the_earlier_output_returned() -> Option<(Returned, Returned)> {
    let back_on_the_right = Rectangle {
        x: output_area(1)?.width,
        ..output_area(0)?
    };
    maximized_on_first(0, restored_seen(back_on_the_right, true))
}

pub fn floating_left_after_the_output_returned() -> Option<(bool, Returned, Returned)> {
    let mut desktop = open_two_outputs()?;
    let floating = desktop.running.window_frame(TITLE).ok()??;
    let on_first_output = floating.x + floating.width <= output_area(0)?.width;
    let restored = restored_seen(floating, false);
    let returned = leave_after_return(&mut desktop, 1, restored)?;
    Some((on_first_output, returned, expected(1, restored)?))
}
