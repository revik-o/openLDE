#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricToken {
    RadiusSmall,
    RadiusMedium,
    RadiusLarge,
    RadiusExtraLarge,
    RadiusFull,
    SpaceTwoExtraSmall,
    SpaceExtraSmall,
    SpaceSmall,
    SpaceMedium,
    SpaceLarge,
    SpaceExtraLarge,
}

impl MetricToken {
    pub const ALL: [MetricToken; 11] = [
        MetricToken::RadiusSmall,
        MetricToken::RadiusMedium,
        MetricToken::RadiusLarge,
        MetricToken::RadiusExtraLarge,
        MetricToken::RadiusFull,
        MetricToken::SpaceTwoExtraSmall,
        MetricToken::SpaceExtraSmall,
        MetricToken::SpaceSmall,
        MetricToken::SpaceMedium,
        MetricToken::SpaceLarge,
        MetricToken::SpaceExtraLarge,
    ];

    pub const fn design_name(&self) -> &'static str {
        ""
    }

    pub const fn logical_pixels(&self) -> u32 {
        0
    }
}
