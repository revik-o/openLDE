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
        match self {
            MetricToken::RadiusSmall => "radius/sm",
            MetricToken::RadiusMedium => "radius/md",
            MetricToken::RadiusLarge => "radius/lg",
            MetricToken::RadiusExtraLarge => "radius/xl",
            MetricToken::RadiusFull => "radius/full",
            MetricToken::SpaceTwoExtraSmall => "space/2xs",
            MetricToken::SpaceExtraSmall => "space/xs",
            MetricToken::SpaceSmall => "space/sm",
            MetricToken::SpaceMedium => "space/md",
            MetricToken::SpaceLarge => "space/lg",
            MetricToken::SpaceExtraLarge => "space/xl",
        }
    }

    pub const fn logical_pixels(&self) -> u32 {
        match self {
            MetricToken::SpaceTwoExtraSmall => 2,
            MetricToken::SpaceExtraSmall => 4,
            MetricToken::RadiusSmall | MetricToken::SpaceSmall => 8,
            MetricToken::RadiusMedium | MetricToken::SpaceMedium => 12,
            MetricToken::RadiusLarge | MetricToken::SpaceLarge => 16,
            MetricToken::RadiusExtraLarge => 20,
            MetricToken::SpaceExtraLarge => 24,
            MetricToken::RadiusFull => 999,
        }
    }
}
