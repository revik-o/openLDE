use super::two_outputs::{EQUAL_SIZES, open_outputs};
use super::{Covering, await_configures_above};

type Moved = (bool, (Covering, Covering));

pub fn moved_to_the_other_output() -> Option<Moved> {
    let mut desktop = open_outputs(EQUAL_SIZES)?;
    desktop.covering_after_asking_for(0)?;
    desktop.observe();
    let before = desktop.window.maximized_configures().len();
    let covering = desktop.covering_after_asking_for(1)?;
    let after = await_configures_above(before, || {
        desktop.observe();
        desktop.window.maximized_configures().len()
    })?;
    Some((after > before, covering))
}
