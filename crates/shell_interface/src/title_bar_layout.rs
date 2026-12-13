use bon::Builder;
use openlde_theme::TitleBarTokens;

use crate::TitleBarPart;

#[derive(Builder)]
pub struct TitleBarLayout {
    window_width: u32,
    tokens: TitleBarTokens,
    hovered: Option<TitleBarPart>,
    #[builder(default)]
    active: bool,
}

impl TitleBarLayout {
    pub(crate) fn tokens(&self) -> TitleBarTokens {
        self.tokens
    }

    pub(crate) fn hovered(&self) -> Option<TitleBarPart> {
        self.hovered
    }

    pub(crate) fn active(&self) -> bool {
        self.active
    }

    pub(crate) fn window_width(&self) -> u32 {
        self.window_width
    }

    pub fn part_at(&self, horizontal: i32, vertical: i32) -> Option<TitleBarPart> {
        if horizontal < 0
            || vertical < 0
            || i64::from(horizontal) >= i64::from(self.window_width)
            || i64::from(vertical) >= i64::from(self.tokens.height())
        {
            return None;
        }
        [
            TitleBarPart::Minimize,
            TitleBarPart::Maximize,
            TitleBarPart::Close,
        ]
        .into_iter()
        .find(|part| {
            self.button_bounds(*part)
                .is_some_and(|(left, top, width, height)| {
                    i64::from(horizontal) >= i64::from(left)
                        && i64::from(horizontal) < i64::from(left) + i64::from(width)
                        && i64::from(vertical) >= i64::from(top)
                        && i64::from(vertical) < i64::from(top) + i64::from(height)
                })
        })
        .or(Some(TitleBarPart::DragArea))
    }

    pub fn button_bounds(&self, part: TitleBarPart) -> Option<(i32, i32, u32, u32)> {
        let offset = match part {
            TitleBarPart::DragArea => return None,
            TitleBarPart::Minimize => 2,
            TitleBarPart::Maximize => 1,
            TitleBarPart::Close => 0,
        };
        let diameter = self.tokens.button_diameter();
        let left = i64::from(self.window_width)
            - i64::from(self.tokens.height() / 2)
            - i64::from(diameter / 2)
            - offset * i64::from(self.tokens.button_spacing());
        let top = (self.tokens.height() - diameter) / 2;
        Some((
            i32::try_from(left).unwrap_or(i32::MAX),
            top.cast_signed(),
            diameter,
            diameter,
        ))
    }

    pub fn title_bounds(&self) -> (i32, i32, u32, u32) {
        let width = self
            .button_bounds(TitleBarPart::Minimize)
            .and_then(|(left, _, _, _)| u32::try_from(left).ok())
            .unwrap_or(0)
            .min(self.window_width);
        (0, 0, width, self.tokens.height())
    }
}
