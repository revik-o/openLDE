use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockMetrics {
    pub height: u32,
    pub corner_radius: u32,
    pub outer_margin: u32,
}

impl DockMetrics {
    pub const DEFAULT: DockMetrics = DockMetrics {
        height: 54,
        corner_radius: 12,
        outer_margin: 10,
    };
}
