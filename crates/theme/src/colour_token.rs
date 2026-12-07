use crate::{Colour, ColourScheme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourToken {
    SurfaceDock,
    SurfacePopover,
    SurfaceRaised,
    SurfaceHover,
    SurfaceSelected,
    SurfaceInput,
    SurfaceWindow,
    TextPrimary,
    TextSecondary,
    TextTertiary,
    TextOnAccent,
    TextAccent,
    IconDefault,
    IconStrong,
    IconOnAccent,
    IconAccent,
    BorderDivider,
    BorderPopover,
    AccentPrimary,
    AccentPrimaryHover,
    ControlTrack,
    ControlKnob,
    StatusSuccess,
    StatusDanger,
    StatusWarning,
    DockIconLine,
    DockIndicator,
    DockTile,
    SurfaceTitlebar,
    SurfaceScrim,
}

impl ColourToken {
    pub const ALL: [ColourToken; 30] = [
        ColourToken::SurfaceDock,
        ColourToken::SurfacePopover,
        ColourToken::SurfaceRaised,
        ColourToken::SurfaceHover,
        ColourToken::SurfaceSelected,
        ColourToken::SurfaceInput,
        ColourToken::SurfaceWindow,
        ColourToken::TextPrimary,
        ColourToken::TextSecondary,
        ColourToken::TextTertiary,
        ColourToken::TextOnAccent,
        ColourToken::TextAccent,
        ColourToken::IconDefault,
        ColourToken::IconStrong,
        ColourToken::IconOnAccent,
        ColourToken::IconAccent,
        ColourToken::BorderDivider,
        ColourToken::BorderPopover,
        ColourToken::AccentPrimary,
        ColourToken::AccentPrimaryHover,
        ColourToken::ControlTrack,
        ColourToken::ControlKnob,
        ColourToken::StatusSuccess,
        ColourToken::StatusDanger,
        ColourToken::StatusWarning,
        ColourToken::DockIconLine,
        ColourToken::DockIndicator,
        ColourToken::DockTile,
        ColourToken::SurfaceTitlebar,
        ColourToken::SurfaceScrim,
    ];

    pub const fn design_name(&self) -> &'static str {
        ""
    }

    pub const fn colour(&self, scheme: ColourScheme) -> Colour {
        let _ = scheme;
        Colour::from_rgba([0, 0, 0, 0])
    }
}
