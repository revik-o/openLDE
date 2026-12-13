use crate::{Colour, ColourScheme};

const TITLE_BAR_HEIGHT: u32 = 28;
const BUTTON_DIAMETER: u32 = 12;
const BUTTON_SPACING: u32 = 20;
const BUTTON_GLYPH_SIZE: u32 = 6;
const BUTTON_GLYPH_STROKE: f32 = 1.0;
const CORNER_RADIUS: u32 = 5;
const TITLE_FONT_SIZE: f32 = 13.0;
const TITLE_FONT_WEIGHT: u16 = 500;

const LIGHT_BACKGROUND: Colour = Colour::from_rgba([238, 241, 245, 255]);
const LIGHT_TITLE_TEXT: Colour = Colour::from_rgba([52, 64, 84, 255]);
const LIGHT_BUTTON_GLYPH: Colour = Colour::from_rgba([102, 113, 133, 255]);
const LIGHT_INACTIVE_TITLE_TEXT: Colour = Colour::from_rgba([98, 110, 128, 255]);
const LIGHT_ACTIVE_BUTTON_GLYPH: Colour = Colour::from_rgba([52, 64, 84, 255]);
const LIGHT_BUTTON_HOVER_BACKGROUND: Colour = Colour::from_rgba([27, 36, 48, 18]);
const LIGHT_CLOSE_HOVER_BACKGROUND: Colour = Colour::from_rgba([217, 59, 59, 255]);

const DARK_BACKGROUND: Colour = Colour::from_rgba([29, 33, 41, 255]);
const DARK_TITLE_TEXT: Colour = Colour::from_rgba([232, 236, 243, 255]);
const DARK_BUTTON_GLYPH: Colour = Colour::from_rgba([180, 189, 204, 255]);
const DARK_INACTIVE_TITLE_TEXT: Colour = Colour::from_rgba([163, 173, 189, 255]);
const DARK_ACTIVE_BUTTON_GLYPH: Colour = Colour::from_rgba([232, 236, 243, 255]);
const DARK_BUTTON_HOVER_BACKGROUND: Colour = Colour::from_rgba([255, 255, 255, 23]);
const DARK_CLOSE_HOVER_BACKGROUND: Colour = Colour::from_rgba([255, 107, 107, 255]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitleBarTokens {
    scheme: ColourScheme,
}

impl TitleBarTokens {
    pub const fn for_scheme(scheme: ColourScheme) -> Self {
        Self { scheme }
    }

    pub const fn background(&self) -> Colour {
        self.choose_colour(LIGHT_BACKGROUND, DARK_BACKGROUND)
    }

    pub const fn title_text(&self) -> Colour {
        self.choose_colour(LIGHT_TITLE_TEXT, DARK_TITLE_TEXT)
    }

    pub const fn inactive_title_text(&self) -> Colour {
        self.choose_colour(LIGHT_INACTIVE_TITLE_TEXT, DARK_INACTIVE_TITLE_TEXT)
    }

    pub const fn active_button_glyph(&self) -> Colour {
        self.choose_colour(LIGHT_ACTIVE_BUTTON_GLYPH, DARK_ACTIVE_BUTTON_GLYPH)
    }

    pub const fn button_glyph(&self) -> Colour {
        self.choose_colour(LIGHT_BUTTON_GLYPH, DARK_BUTTON_GLYPH)
    }

    pub const fn button_hover_background(&self) -> Colour {
        self.choose_colour(LIGHT_BUTTON_HOVER_BACKGROUND, DARK_BUTTON_HOVER_BACKGROUND)
    }

    pub const fn close_hover_background(&self) -> Colour {
        self.choose_colour(LIGHT_CLOSE_HOVER_BACKGROUND, DARK_CLOSE_HOVER_BACKGROUND)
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

    const fn choose_colour(self, light: Colour, dark: Colour) -> Colour {
        match self.scheme {
            ColourScheme::Light => light,
            ColourScheme::Dark => dark,
        }
    }
}
