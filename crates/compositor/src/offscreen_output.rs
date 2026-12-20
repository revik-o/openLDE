use std::collections::BTreeMap;

use bon::Builder;
use openlde_window_management::{OutputIdentifier, OutputRecord, Rectangle};
use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::RenderElementStates;
use smithay::backend::renderer::pixman::{PixmanMapping, PixmanRenderer};
use smithay::backend::renderer::{Bind, Color32F, ExportMem, Offscreen};
use smithay::reexports::pixman::Image;
use smithay::utils::{Physical, Rectangle as SmithayRectangle, Size, Transform};

use crate::render_list::screen_list;
use crate::scene::Scene;
use crate::screen_bounds::ScreenBounds;
use crate::{CapturedFrame, CompositorError, HeadlessOutput};

const RGBA_BYTE_ORDER: Fourcc = Fourcc::Abgr8888;
const MAXIMUM_EDGE: i32 = 16_384;

type DrawnFrame = (PixmanMapping, Vec<Rectangle>, RenderElementStates);
type DrawnScreen = (Canvas, PixmanMapping, Vec<Rectangle>, RenderElementStates);
pub(crate) type RenderedFrame = (CapturedFrame, RenderElementStates);
pub(crate) type ScreenArea = ((i32, i32), Size<i32, Physical>, f64);

#[derive(Builder)]
pub(crate) struct OffscreenOutput {
    output: Option<HeadlessOutput>,
    background_colour: [u8; 4],
    #[builder(skip)]
    canvas: Option<Canvas>,
    #[builder(skip)]
    screens: BTreeMap<OutputIdentifier, Canvas>,
}

#[derive(Builder)]
struct Canvas {
    renderer: PixmanRenderer,
    image: Image<'static, 'static>,
    damage_tracker: OutputDamageTracker,
    size: Size<i32, Physical>,
    scale: f64,
    background: Color32F,
    #[builder(default)]
    age: usize,
}

impl OffscreenOutput {
    pub(crate) fn matches(&self, record: &OutputRecord) -> bool {
        self.output.is_none_or(|output| {
            (output.width, output.height) == (record.pixel_width, record.pixel_height)
                && output.scale.total_cmp(&record.scale).is_eq()
        })
    }

    pub(crate) fn follow(&mut self, followed: HeadlessOutput) {
        if let Some(output) = &mut self.output {
            *output = followed;
        }
    }

    pub(crate) fn size(&self, advertised: Option<Rectangle>) -> (u32, u32) {
        let output = self.target(advertised);
        (output.width, output.height)
    }

    fn target(&self, advertised: Option<Rectangle>) -> HeadlessOutput {
        self.output
            .or_else(|| advertised.map(covering))
            .unwrap_or_default()
    }

    pub(crate) fn render(
        &mut self,
        scene: &Scene,
        advertised: Option<Rectangle>,
    ) -> Result<RenderedFrame, CompositorError> {
        let output = self.target(advertised);
        let size = physical_size(output)?;
        let kept = self
            .canvas
            .take()
            .filter(|canvas| canvas.fits(size, output.scale));
        let mut canvas = match kept {
            Some(canvas) => canvas,
            None => Canvas::new(size, output.scale, self.background())?,
        };
        let shown = advertised.map(|_| scene);
        let (mapping, damage, states) = canvas.draw(shown, (0, 0))?;
        let pixels = canvas.pixels(&mapping)?;
        self.canvas = Some(canvas);
        let frame = CapturedFrame::builder()
            .width(output.width)
            .height(output.height)
            .pixels(pixels)
            .damage(damage)
            .build();
        Ok((frame, states))
    }

    pub(crate) fn screen_states(
        &self,
        scene: &Scene,
        area: ScreenArea,
    ) -> Result<RenderElementStates, CompositorError> {
        self.draw_screen(scene, area)
            .map(|(_, _, _, states)| states)
    }

    pub(crate) fn render_screen(
        &mut self,
        (identifier, (origin, size, scale)): (OutputIdentifier, ScreenArea),
        scene: &Scene,
    ) -> Result<CapturedFrame, CompositorError> {
        let kept = self
            .screens
            .remove(&identifier)
            .filter(|canvas| canvas.fits(size, scale));
        let mut canvas = match kept {
            Some(canvas) => canvas,
            None => Canvas::new(size, scale, self.background())?,
        };
        let (mapping, damage, _) = canvas.draw(Some(scene), origin)?;
        let pixels = canvas.pixels(&mapping)?;
        let unsigned =
            |length: i32| u32::try_from(length).map_err(|_| CompositorError::Unavailable);
        let frame = CapturedFrame::builder()
            .width(unsigned(canvas.size.w)?)
            .height(unsigned(canvas.size.h)?)
            .pixels(pixels)
            .damage(damage)
            .build();
        self.screens.insert(identifier, canvas);
        Ok(frame)
    }

    pub(crate) fn forget_screen(&mut self, identifier: OutputIdentifier) {
        self.screens.remove(&identifier);
    }

    fn draw_screen(
        &self,
        scene: &Scene,
        (origin, size, scale): ScreenArea,
    ) -> Result<DrawnScreen, CompositorError> {
        let mut canvas = Canvas::new(size, scale, self.background())?;
        let (mapping, damage, states) = canvas.draw(Some(scene), origin)?;
        Ok((canvas, mapping, damage, states))
    }

    pub(crate) fn background(&self) -> Color32F {
        Color32F::from(
            self.background_colour
                .map(|channel| f32::from(channel) / f32::from(u8::MAX)),
        )
    }
}

impl Canvas {
    fn fits(&self, size: Size<i32, Physical>, scale: f64) -> bool {
        self.size == size && self.scale.total_cmp(&scale).is_eq()
    }

    fn new(
        size: Size<i32, Physical>,
        scale: f64,
        background: Color32F,
    ) -> Result<Self, CompositorError> {
        let mut renderer = PixmanRenderer::new().map_err(|_| CompositorError::Unavailable)?;
        let image = renderer
            .create_buffer(RGBA_BYTE_ORDER, (size.w, size.h).into())
            .map_err(|_| CompositorError::Unavailable)?;
        Ok(Self::builder()
            .renderer(renderer)
            .image(image)
            .damage_tracker(OutputDamageTracker::new(size, scale, Transform::Normal))
            .size(size)
            .scale(scale)
            .background(background)
            .build())
    }

    fn draw(
        &mut self,
        scene: Option<&Scene>,
        origin: (i32, i32),
    ) -> Result<DrawnFrame, CompositorError> {
        let elements = scene
            .map(|scene| {
                let bounds = ScreenBounds::builder()
                    .origin(origin)
                    .size(self.size)
                    .scale(self.scale)
                    .build();
                screen_list(&mut self.renderer, scene, bounds)
            })
            .unwrap_or_default();
        let mut target = self
            .renderer
            .bind(&mut self.image)
            .map_err(|_| CompositorError::Unavailable)?;
        let drawn = self
            .damage_tracker
            .render_output(
                &mut self.renderer,
                &mut target,
                self.age,
                &elements,
                self.background,
            )
            .map_err(|_| CompositorError::Unavailable)?;
        drawn
            .sync
            .wait()
            .map_err(|_| CompositorError::Unavailable)?;
        let states = drawn.states;
        let damage = drawn.damage.into_iter().flatten().map(region).collect();
        self.age = 1;
        let whole = SmithayRectangle::from_size((self.size.w, self.size.h).into());
        let mapping = self
            .renderer
            .copy_framebuffer(&target, whole, RGBA_BYTE_ORDER)
            .map_err(|_| CompositorError::Unavailable)?;
        Ok((mapping, damage, states))
    }

    fn pixels(&mut self, mapping: &PixmanMapping) -> Result<Vec<u8>, CompositorError> {
        let mapped = self
            .renderer
            .map_texture(mapping)
            .map_err(|_| CompositorError::Unavailable)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(mapped.len())
            .map_err(|_| CompositorError::Unavailable)?;
        pixels.extend_from_slice(mapped);
        Ok(pixels)
    }
}

fn covering(area: Rectangle) -> HeadlessOutput {
    HeadlessOutput::builder()
        .width(area.width.unsigned_abs())
        .height(area.height.unsigned_abs())
        .scale(1.0)
        .build()
}

fn physical_size(output: HeadlessOutput) -> Result<Size<i32, Physical>, CompositorError> {
    let signed = |length: u32| {
        i32::try_from(length)
            .ok()
            .filter(|signed_length| (1..=MAXIMUM_EDGE).contains(signed_length))
            .ok_or(CompositorError::Unavailable)
    };
    Ok(Size::from((signed(output.width)?, signed(output.height)?)))
}

fn region(damaged: &SmithayRectangle<i32, Physical>) -> Rectangle {
    Rectangle::builder()
        .x(damaged.loc.x)
        .y(damaged.loc.y)
        .width(damaged.size.w)
        .height(damaged.size.h)
        .build()
}
