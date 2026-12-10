use std::cell::RefCell;
use std::collections::BTreeMap;

use bon::Builder;
use openlde_shell_interface::{BoundaryOutcome, PaintedImage, PanicBoundary, ShadowNinePatch};
use openlde_theme::{ColourScheme, Shadow, ShadowTokens, TitleBarTokens};
use smithay::backend::renderer::element::memory::MemoryRenderBuffer;
use smithay::utils::{Logical, Physical, Point, Size};

use crate::memory_image::rgba_buffer;

#[derive(Builder, Clone)]
pub(crate) struct ShadowTexture {
    pub(crate) buffer: MemoryRenderBuffer,
    pub(crate) side: i32,
    pub(crate) inset: i32,
    pub(crate) margin: i32,
    pub(crate) offset: Point<i32, Physical>,
}

type TextureKey = (u64, bool);

#[derive(Default)]
pub(crate) struct ShadowTextures {
    painted: RefCell<BTreeMap<TextureKey, Option<ShadowTexture>>>,
}

impl ShadowTextures {
    pub(crate) fn texture(&self, scale: f64, focused: bool) -> Option<ShadowTexture> {
        self.painted
            .borrow_mut()
            .entry((scale.to_bits(), focused))
            .or_insert_with(|| paint(scale, focused))
            .clone()
    }
}

fn paint(scale: f64, focused: bool) -> Option<ShadowTexture> {
    let tokens = ShadowTokens::for_scheme(ColourScheme::DEFAULT);
    let shadow = if focused {
        tokens.focused()
    } else {
        tokens.unfocused()
    };
    let patch = ShadowNinePatch::builder()
        .shadow(shadow)
        .corner_radius(TitleBarTokens::for_scheme(ColourScheme::DEFAULT).corner_radius())
        .scale(scale)
        .build();
    match PanicBoundary::new("window shadow").run(move || patch.paint()) {
        BoundaryOutcome::Completed(painted) => Some(upload(&painted, shadow, scale)),
        BoundaryOutcome::Reset => None,
    }
}

fn upload(painted: &PaintedImage, shadow: Shadow, scale: f64) -> ShadowTexture {
    let image = painted.image();
    let side = image.width().cast_signed();
    let (inset, ..) = painted.insets();
    let blur = shadow.blur_radius().cast_signed();
    let margin = Size::<i32, Logical>::from((blur, blur))
        .to_f64()
        .to_physical(scale)
        .to_i32_round::<i32>();
    let offset = Point::<i32, Logical>::from(shadow.offset())
        .to_f64()
        .to_physical(scale)
        .to_i32_round();
    ShadowTexture::builder()
        .buffer(rgba_buffer(image.rgba(), (side, side), 1))
        .side(side)
        .inset(inset.cast_signed())
        .margin(margin.w)
        .offset(offset)
        .build()
}
