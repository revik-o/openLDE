use crate::ConnectorMode;

pub fn preferred_mode(modes: &[ConnectorMode]) -> Option<ConnectorMode> {
    modes
        .iter()
        .find(|mode| mode.preferred)
        .or_else(|| modes.iter().max_by_key(|mode| ranking(mode)))
        .copied()
}

fn ranking(mode: &ConnectorMode) -> (u64, u32) {
    (
        u64::from(mode.width) * u64::from(mode.height),
        mode.refresh_millihertz,
    )
}
