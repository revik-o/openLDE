use std::cmp::Reverse;

use crate::ConnectorMode;

pub fn modes_in_order(modes: &[ConnectorMode]) -> Vec<ConnectorMode> {
    if modes.is_empty() {
        return vec![
            ConnectorMode::builder()
                .width(1280)
                .height(720)
                .refresh_millihertz(60_000)
                .preferred(false)
                .build(),
        ];
    }
    let mut ordered = modes.to_vec();
    ordered.sort_by_key(|mode| Reverse(ranking(mode)));
    ordered
}

fn ranking(mode: &ConnectorMode) -> (u64, u32, bool) {
    (
        u64::from(mode.width) * u64::from(mode.height),
        mode.refresh_millihertz,
        mode.preferred,
    )
}
