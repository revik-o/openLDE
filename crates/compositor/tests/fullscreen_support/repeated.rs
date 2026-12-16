use super::{Covering, await_configures_above, covering_of, enter_fullscreen, observe};
use crate::maximize_support::open_maximize_desktop;

type Repeated = ((usize, usize), (Covering, Covering));

pub fn repeated_request() -> Option<Repeated> {
    let mut desktop = open_maximize_desktop()?;
    let output = enter_fullscreen(&mut desktop)?;
    let before = desktop.window.maximized_configures().len();
    desktop.client.request_fullscreen(&desktop.window).ok()?;
    let after = await_configures_above(before, || {
        observe(&mut desktop);
        desktop.window.maximized_configures().len()
    })?;
    let covering = observe(&mut desktop).1;
    Some(((before, after), (covering, covering_of(output))))
}
