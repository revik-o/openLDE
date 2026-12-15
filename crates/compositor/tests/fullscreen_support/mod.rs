use std::iter::repeat_with;
use std::thread::sleep;
use std::time::{Duration, Instant};

use openlde_end_to_end_testing::OPEN_WINDOW_DEADLINE;
use openlde_window_management::Rectangle;

use crate::maximize_support::{MaximizeDesktop, bar_height, open_maximize_desktop};

pub mod held_press;
pub mod two_outputs;

const POLL_INTERVAL: Duration = Duration::from_millis(5);

pub type Covering = (bool, Option<Rectangle>, Option<(i32, i32)>);
pub type Seen = ((bool, bool), Covering);

pub fn observe(desktop: &mut MaximizeDesktop) -> Seen {
    desktop.settled();
    let flags = (
        desktop.window.configured_fullscreen(),
        desktop.window.configured_maximized(),
    );
    let covering = (
        flags.0,
        desktop.frame(),
        desktop.window.latest_configure_size(),
    );
    (flags, covering)
}

pub fn await_seen(mut observe: impl FnMut() -> Seen, reached: impl Fn(&Seen) -> bool) -> Seen {
    let deadline = Instant::now() + OPEN_WINDOW_DEADLINE;
    repeat_with(|| {
        sleep(POLL_INTERVAL);
        observe()
    })
    .find(|seen| reached(seen) || Instant::now() >= deadline)
    .unwrap_or_default()
}

pub fn covering_of(area: Rectangle) -> Covering {
    (true, Some(area), Some((area.width, area.height)))
}

pub fn covers(seen: &Seen, area: Rectangle) -> bool {
    seen.1 == covering_of(area)
}

pub fn enter_fullscreen(desktop: &mut MaximizeDesktop) -> Option<Rectangle> {
    let output = desktop.usable_area()?;
    desktop.client.request_fullscreen(&desktop.window).ok()?;
    await_seen(|| observe(desktop), |seen| covers(seen, output));
    Some(output)
}

fn restored_seen(frame: Rectangle, maximized: bool) -> Seen {
    let content = (frame.width, frame.height - bar_height());
    ((false, maximized), (false, Some(frame), Some(content)))
}

pub fn left_fullscreen(maximize_first: bool) -> Option<([Seen; 2], [Seen; 2])> {
    let mut desktop = open_maximize_desktop()?;
    let floating = desktop.frame()?;
    let output = desktop.usable_area()?;
    let earlier = if maximize_first {
        desktop.maximize_by_request()?
    } else {
        floating
    };
    desktop.client.request_fullscreen(&desktop.window).ok()?;
    let during = await_seen(|| observe(&mut desktop), |seen| covers(seen, output));
    desktop.client.request_unfullscreen(&desktop.window).ok()?;
    let awaited = restored_seen(earlier, maximize_first);
    let after = await_seen(|| observe(&mut desktop), |seen| *seen == awaited);
    let covered = ((true, false), covering_of(output));
    Some(([((during.0.0, false), during.1), after], [covered, awaited]))
}
