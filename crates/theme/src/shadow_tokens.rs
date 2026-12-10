use crate::shadow::ShadowSpread;
use crate::{ColourScheme, Shadow};

type FocusedAndUnfocused = (Shadow, Shadow);

const LIGHT: FocusedAndUnfocused = (
    Shadow::new(
        (0, 16),
        ShadowSpread {
            blur_radius: 48,
            opacity: 0.45,
        },
    ),
    Shadow::new(
        (0, 6),
        ShadowSpread {
            blur_radius: 24,
            opacity: 0.22,
        },
    ),
);
const DARK: FocusedAndUnfocused = (
    Shadow::new(
        (0, 16),
        ShadowSpread {
            blur_radius: 48,
            opacity: 0.60,
        },
    ),
    Shadow::new(
        (0, 6),
        ShadowSpread {
            blur_radius: 24,
            opacity: 0.35,
        },
    ),
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShadowTokens {
    scheme: ColourScheme,
}

impl ShadowTokens {
    pub const fn for_scheme(scheme: ColourScheme) -> Self {
        Self { scheme }
    }

    pub const fn focused(&self) -> Shadow {
        self.pair().0
    }

    pub const fn unfocused(&self) -> Shadow {
        self.pair().1
    }

    const fn pair(self) -> FocusedAndUnfocused {
        match self.scheme {
            ColourScheme::Light => LIGHT,
            ColourScheme::Dark => DARK,
        }
    }
}
