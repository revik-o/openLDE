use std::collections::HashMap;
use std::env::var;
use std::fs::read;

use bon::Builder;
use smithay::input::pointer::CursorIcon;
use xcursor::CursorTheme;
use xcursor::parser::{Image, parse_xcursor};

use crate::cursor_icons::ALL_ICONS;
use crate::cursor_sprite::CursorSprite;
use crate::fallback_cursor::fallback_image;
use crate::rounded_length::rounded;

const THEME_VARIABLE: &str = "XCURSOR_THEME";
const SIZE_VARIABLE: &str = "XCURSOR_SIZE";
const DEFAULT_THEME: &str = "default";
const DEFAULT_SIZE: u32 = 24;
const SCALES: [i32; 4] = [1, 2, 3, 4];

type Sprites = HashMap<(CursorIcon, i32), CursorSprite>;

#[derive(Builder)]
pub(crate) struct CursorImages {
    sprites: Sprites,
    arrows: Vec<CursorSprite>,
    base_edge: i32,
}

impl CursorImages {
    pub(crate) fn load() -> Self {
        let theme_name = var(THEME_VARIABLE).unwrap_or_else(|_| DEFAULT_THEME.to_owned());
        let size = var(SIZE_VARIABLE)
            .ok()
            .and_then(|text| text.parse().ok())
            .unwrap_or(DEFAULT_SIZE);
        let theme = CursorTheme::load(&theme_name);
        let themed: HashMap<CursorIcon, Vec<Image>> = ALL_ICONS
            .into_iter()
            .filter_map(|icon| themed_images(&theme, icon).map(|images| (icon, images)))
            .collect();
        let fallback = [fallback_image()];
        let arrow_images = themed
            .get(&CursorIcon::Default)
            .map_or(fallback.as_slice(), Vec::as_slice);
        Self::builder()
            .sprites(scaled_sprites(&themed, (&fallback, size)))
            .arrows(arrow_sprites(arrow_images))
            .base_edge(i32::try_from(size).unwrap_or(i32::MAX))
            .build()
    }

    pub(crate) fn enlarged_arrow(
        &self,
        (factor, output_scale): (f64, f64),
    ) -> Option<(&CursorSprite, i32)> {
        let edge = rounded(f64::from(self.base_edge) * factor);
        let wanted = f64::from(edge) * output_scale;
        let sprite = self
            .arrows
            .iter()
            .find(|arrow| f64::from(arrow.nominal_size()) >= wanted)
            .or_else(|| self.arrows.last())?;
        (edge > self.base_edge).then_some((sprite, edge))
    }

    pub(crate) fn sprite(&self, icon: CursorIcon, output_scale: f64) -> Option<&CursorSprite> {
        let scale = SCALES
            .into_iter()
            .find(|candidate| f64::from(*candidate) >= output_scale)
            .or_else(|| SCALES.last().copied())
            .unwrap_or(1);
        self.sprites.get(&(icon, scale))
    }
}

fn scaled_sprites(
    themed: &HashMap<CursorIcon, Vec<Image>>,
    (fallback, size): (&[Image], u32),
) -> Sprites {
    ALL_ICONS
        .into_iter()
        .flat_map(|icon| SCALES.map(|scale| (icon, scale)))
        .filter_map(|(icon, scale)| {
            let images = themed
                .get(&icon)
                .or_else(|| themed.get(&CursorIcon::Default));
            let candidates = images.map_or(fallback, Vec::as_slice);
            nearest(candidates, size * u32::try_from(scale).unwrap_or(1))
                .and_then(|image| CursorSprite::from_image(image, buffer_scale(image, size)))
                .map(|sprite| ((icon, scale), sprite))
        })
        .collect()
}

fn arrow_sprites(images: &[Image]) -> Vec<CursorSprite> {
    let mut sprites: Vec<CursorSprite> = images
        .iter()
        .filter_map(|image| CursorSprite::from_image(image, 1))
        .collect();
    sprites.sort_by_key(CursorSprite::nominal_size);
    sprites
}

fn themed_images(theme: &CursorTheme, icon: CursorIcon) -> Option<Vec<Image>> {
    [icon.name()]
        .into_iter()
        .chain(icon.alt_names().iter().copied())
        .find_map(|name| theme.load_icon(name))
        .and_then(|path| read(path).ok())
        .and_then(|bytes| parse_xcursor(&bytes))
        .filter(|images| !images.is_empty())
}

fn buffer_scale(image: &Image, size: u32) -> i32 {
    let nominal = size.max(1);
    let scale = (image.size + nominal / 2) / nominal;
    i32::try_from(scale).unwrap_or(1).max(1)
}

fn nearest(images: &[Image], size: u32) -> Option<&Image> {
    images.iter().min_by_key(|image| image.size.abs_diff(size))
}
