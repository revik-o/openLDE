use crate::{Colour, ColourScheme, ColourToken};

const TITLE_BAR_HEIGHT: u32 = 40;
const BUTTON_DIAMETER: u32 = 24;
const BUTTON_SPACING: u32 = 28;
const BUTTON_GLYPH_SIZE: u32 = 10;
const BUTTON_GLYPH_STROKE: f32 = 1.5;
const CORNER_RADIUS: u32 = 12;
const TITLE_FONT_SIZE: f32 = 13.0;
const TITLE_FONT_WEIGHT: u16 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleBarTokens {
    scheme: ColourScheme,
}

impl TitleBarTokens {
    pub const fn for_scheme(scheme: ColourScheme) -> Self {
        Self { scheme }
    }

    pub const fn background(&self) -> Colour {
        ColourToken::SurfaceTitlebar.colour(self.scheme)
    }

    pub const fn title_text(&self) -> Colour {
        ColourToken::TextPrimary.colour(self.scheme)
    }

    pub const fn button_glyph(&self) -> Colour {
        ColourToken::IconDefault.colour(self.scheme)
    }

    pub const fn button_hover_background(&self) -> Colour {
        ColourToken::SurfaceHover.colour(self.scheme)
    }

    pub const fn close_hover_background(&self) -> Colour {
        ColourToken::StatusDanger.colour(self.scheme)
    }

    pub const fn height(&self) -> u32 {
        TITLE_BAR_HEIGHT
    }

    pub const fn button_diameter(&self) -> u32 {
        BUTTON_DIAMETER
    }

    pub const fn button_glyph_size(&self) -> u32 {
        BUTTON_GLYPH_SIZE
    }

    pub const fn button_glyph_stroke(&self) -> f32 {
        BUTTON_GLYPH_STROKE
    }

    pub const fn button_spacing(&self) -> u32 {
        BUTTON_SPACING
    }

    pub const fn corner_radius(&self) -> u32 {
        CORNER_RADIUS
    }

    pub const fn title_font_size(&self) -> f32 {
        TITLE_FONT_SIZE
    }

    pub const fn title_font_weight(&self) -> u16 {
        TITLE_FONT_WEIGHT
    }
}
