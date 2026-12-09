use std::iter::once;

use openlde_window_management::{Rectangle, WindowIdentifier};

use crate::popup_placement::{PlacedSurface, popup_placements};

pub(crate) enum WindowLayer {
    Surface(PlacedSurface, Option<Rectangle>),
    TitleBar(WindowIdentifier, Rectangle),
}

impl WindowLayer {
    pub(crate) fn window(
        (surface, origin): PlacedSurface,
        content: Option<Rectangle>,
    ) -> impl Iterator<Item = Self> {
        let mut popups = popup_placements(&surface, origin);
        popups.reverse();
        popups
            .into_iter()
            .map(|popup| Self::Surface(popup, None))
            .chain(once(Self::Surface((surface, origin), content)))
    }

    pub(crate) fn surface(self) -> Option<PlacedSurface> {
        match self {
            Self::Surface(placed, _) => Some(placed),
            Self::TitleBar(..) => None,
        }
    }
}
