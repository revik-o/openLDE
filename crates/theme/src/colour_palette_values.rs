use crate::ColourToken;
use crate::colour_palette::ColourPalette;

const SURFACE_DOCK: ColourPalette = ColourPalette::new([237, 240, 245, 255], [30, 35, 43, 255]);
const SURFACE_POPOVER: ColourPalette = ColourPalette::new([246, 248, 251, 199], [26, 30, 37, 199]);
const SURFACE_RAISED: ColourPalette = ColourPalette::new([255, 255, 255, 153], [255, 255, 255, 15]);
const SURFACE_HOVER: ColourPalette = ColourPalette::new([27, 36, 48, 18], [255, 255, 255, 23]);
const SURFACE_SELECTED: ColourPalette = ColourPalette::new([31, 134, 209, 41], [61, 165, 235, 66]);
const SURFACE_INPUT: ColourPalette = ColourPalette::new([255, 255, 255, 235], [255, 255, 255, 20]);
const SURFACE_WINDOW: ColourPalette = ColourPalette::new([255, 255, 255, 255], [38, 43, 52, 255]);
const SURFACE_TITLEBAR: ColourPalette = ColourPalette::new([238, 241, 245, 255], [29, 33, 41, 255]);
const SURFACE_SCRIM: ColourPalette = ColourPalette::new([11, 15, 22, 97], [0, 0, 0, 140]);
const TEXT_PRIMARY: ColourPalette = ColourPalette::new([52, 64, 84, 255], [232, 236, 243, 255]);
const TEXT_SECONDARY: ColourPalette = ColourPalette::new([98, 110, 128, 255], [163, 173, 189, 255]);
const TEXT_TERTIARY: ColourPalette = ColourPalette::new([139, 149, 165, 255], [123, 133, 150, 255]);
const TEXT_ON_ACCENT: ColourPalette =
    ColourPalette::new([255, 255, 255, 255], [255, 255, 255, 255]);
const TEXT_ACCENT: ColourPalette = ColourPalette::new([31, 124, 192, 255], [93, 182, 242, 255]);
const ICON_DEFAULT: ColourPalette = ColourPalette::new([102, 113, 133, 255], [180, 189, 204, 255]);
const ICON_STRONG: ColourPalette = ColourPalette::new([52, 64, 84, 255], [232, 236, 243, 255]);
const ICON_ON_ACCENT: ColourPalette =
    ColourPalette::new([255, 255, 255, 255], [255, 255, 255, 255]);
const ICON_ACCENT: ColourPalette = ColourPalette::new([31, 134, 209, 255], [93, 182, 242, 255]);
const BORDER_DIVIDER: ColourPalette = ColourPalette::new([206, 213, 223, 255], [255, 255, 255, 31]);
const BORDER_POPOVER: ColourPalette = ColourPalette::new([255, 255, 255, 178], [255, 255, 255, 26]);
const ACCENT_PRIMARY: ColourPalette = ColourPalette::new([31, 134, 209, 255], [61, 165, 235, 255]);
const ACCENT_PRIMARY_HOVER: ColourPalette =
    ColourPalette::new([26, 116, 184, 255], [93, 182, 242, 255]);
const CONTROL_TRACK: ColourPalette = ColourPalette::new([27, 36, 48, 36], [255, 255, 255, 46]);
const CONTROL_KNOB: ColourPalette = ColourPalette::new([255, 255, 255, 255], [255, 255, 255, 255]);
const STATUS_SUCCESS: ColourPalette = ColourPalette::new([46, 158, 91, 255], [76, 192, 131, 255]);
const STATUS_DANGER: ColourPalette = ColourPalette::new([217, 59, 59, 255], [255, 107, 107, 255]);
const STATUS_WARNING: ColourPalette = ColourPalette::new([217, 138, 31, 255], [242, 176, 75, 255]);
const DOCK_ICON_LINE: ColourPalette = ColourPalette::new([70, 81, 101, 255], [195, 203, 216, 255]);
const DOCK_INDICATOR: ColourPalette = ColourPalette::new([87, 101, 123, 255], [139, 149, 165, 255]);
const DOCK_TILE: ColourPalette = ColourPalette::new([255, 255, 255, 255], [30, 35, 43, 255]);

pub(crate) const fn palette_of(token: ColourToken) -> ColourPalette {
    match token {
        ColourToken::SurfaceDock => SURFACE_DOCK,
        ColourToken::SurfacePopover => SURFACE_POPOVER,
        ColourToken::SurfaceRaised => SURFACE_RAISED,
        ColourToken::SurfaceHover => SURFACE_HOVER,
        ColourToken::SurfaceSelected => SURFACE_SELECTED,
        ColourToken::SurfaceInput => SURFACE_INPUT,
        ColourToken::SurfaceWindow => SURFACE_WINDOW,
        ColourToken::SurfaceTitlebar => SURFACE_TITLEBAR,
        ColourToken::SurfaceScrim => SURFACE_SCRIM,
        ColourToken::TextPrimary => TEXT_PRIMARY,
        ColourToken::TextSecondary => TEXT_SECONDARY,
        ColourToken::TextTertiary => TEXT_TERTIARY,
        ColourToken::TextOnAccent => TEXT_ON_ACCENT,
        ColourToken::TextAccent => TEXT_ACCENT,
        ColourToken::IconDefault => ICON_DEFAULT,
        ColourToken::IconStrong => ICON_STRONG,
        ColourToken::IconOnAccent => ICON_ON_ACCENT,
        ColourToken::IconAccent => ICON_ACCENT,
        ColourToken::BorderDivider => BORDER_DIVIDER,
        ColourToken::BorderPopover => BORDER_POPOVER,
        ColourToken::AccentPrimary => ACCENT_PRIMARY,
        ColourToken::AccentPrimaryHover => ACCENT_PRIMARY_HOVER,
        ColourToken::ControlTrack => CONTROL_TRACK,
        ColourToken::ControlKnob => CONTROL_KNOB,
        ColourToken::StatusSuccess => STATUS_SUCCESS,
        ColourToken::StatusDanger => STATUS_DANGER,
        ColourToken::StatusWarning => STATUS_WARNING,
        ColourToken::DockIconLine => DOCK_ICON_LINE,
        ColourToken::DockIndicator => DOCK_INDICATOR,
        ColourToken::DockTile => DOCK_TILE,
    }
}
