use crate::ColourToken;
use crate::colour_palette::ColourPalette;

pub(crate) const fn palette_of(token: ColourToken) -> ColourPalette {
    match token {
        ColourToken::TextPrimary | ColourToken::IconStrong => {
            ColourPalette::new([52, 64, 84, 255], [232, 236, 243, 255])
        }
        ColourToken::TextOnAccent | ColourToken::IconOnAccent | ColourToken::ControlKnob => {
            ColourPalette::new([255, 255, 255, 255], [255, 255, 255, 255])
        }
        ColourToken::SurfaceDock => ColourPalette::new([237, 240, 245, 255], [30, 35, 43, 255]),
        ColourToken::SurfacePopover => ColourPalette::new([246, 248, 251, 199], [26, 30, 37, 199]),
        ColourToken::SurfaceRaised => ColourPalette::new([255, 255, 255, 153], [255, 255, 255, 15]),
        ColourToken::SurfaceHover => ColourPalette::new([27, 36, 48, 18], [255, 255, 255, 23]),
        ColourToken::SurfaceSelected => ColourPalette::new([31, 134, 209, 41], [61, 165, 235, 66]),
        ColourToken::SurfaceInput => ColourPalette::new([255, 255, 255, 235], [255, 255, 255, 20]),
        ColourToken::SurfaceWindow => ColourPalette::new([255, 255, 255, 255], [38, 43, 52, 255]),
        ColourToken::SurfaceTitlebar => ColourPalette::new([238, 241, 245, 255], [29, 33, 41, 255]),
        ColourToken::SurfaceScrim => ColourPalette::new([11, 15, 22, 97], [0, 0, 0, 140]),
        ColourToken::TextSecondary => ColourPalette::new([98, 110, 128, 255], [163, 173, 189, 255]),
        ColourToken::TextTertiary => ColourPalette::new([139, 149, 165, 255], [123, 133, 150, 255]),
        ColourToken::TextAccent => ColourPalette::new([31, 124, 192, 255], [93, 182, 242, 255]),
        ColourToken::IconDefault => ColourPalette::new([102, 113, 133, 255], [180, 189, 204, 255]),
        ColourToken::IconAccent => ColourPalette::new([31, 134, 209, 255], [93, 182, 242, 255]),
        ColourToken::BorderDivider => ColourPalette::new([206, 213, 223, 255], [255, 255, 255, 31]),
        ColourToken::BorderPopover => ColourPalette::new([255, 255, 255, 178], [255, 255, 255, 26]),
        ColourToken::AccentPrimary => ColourPalette::new([31, 134, 209, 255], [61, 165, 235, 255]),
        ColourToken::AccentPrimaryHover => {
            ColourPalette::new([26, 116, 184, 255], [93, 182, 242, 255])
        }
        ColourToken::ControlTrack => ColourPalette::new([27, 36, 48, 36], [255, 255, 255, 46]),
        ColourToken::StatusSuccess => ColourPalette::new([46, 158, 91, 255], [76, 192, 131, 255]),
        ColourToken::StatusDanger => ColourPalette::new([217, 59, 59, 255], [255, 107, 107, 255]),
        ColourToken::StatusWarning => ColourPalette::new([217, 138, 31, 255], [242, 176, 75, 255]),
        ColourToken::DockIconLine => ColourPalette::new([70, 81, 101, 255], [195, 203, 216, 255]),
        ColourToken::DockIndicator => ColourPalette::new([87, 101, 123, 255], [139, 149, 165, 255]),
        ColourToken::DockTile => ColourPalette::new([255, 255, 255, 255], [30, 35, 43, 255]),
    }
}
