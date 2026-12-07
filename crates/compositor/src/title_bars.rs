use std::collections::BTreeMap;
use std::iter::once;
use std::sync::mpsc::Sender;

use bon::Builder;
use openlde_shell_interface::ShellImage;
use openlde_window_management::{Rectangle, WindowIdentifier};
use smithay::backend::renderer::element::Kind;
use smithay::backend::renderer::element::memory::MemoryRenderBuffer;
use smithay::backend::renderer::element::solid::{SolidColorBuffer, SolidColorRenderElement};
use smithay::backend::renderer::{Color32F, ImportAll, ImportMem, Renderer};
use smithay::reexports::calloop::channel::Sender as LoopSender;
use smithay::utils::{Logical, Point};

use crate::memory_image::{memory_element, rgba_buffer};
use crate::scene_element::SceneElement;
use crate::title_bar_worker::{PaintOrder, PaintedTitleBar, TitleBarKey, start_painting};

pub(crate) struct PaintedBar {
    key: TitleBarKey,
    buffer: Option<MemoryRenderBuffer>,
}

#[derive(Builder)]
pub(crate) struct TitleBars {
    orders: Option<Sender<PaintOrder>>,
    #[builder(default)]
    requested: BTreeMap<WindowIdentifier, TitleBarKey>,
    #[builder(default)]
    painted: BTreeMap<WindowIdentifier, PaintedBar>,
    #[builder(default)]
    plain: BTreeMap<WindowIdentifier, SolidColorBuffer>,
}

impl TitleBars {
    pub(crate) fn start(results: LoopSender<PaintedTitleBar>) -> Self {
        Self::builder()
            .maybe_orders(start_painting(results))
            .build()
    }

    pub(crate) fn request(&mut self, wanted: BTreeMap<WindowIdentifier, TitleBarKey>) {
        let delivered = wanted
            .iter()
            .filter(|(identifier, key)| self.requested.get(identifier) != Some(key))
            .all(|(identifier, key)| {
                self.orders
                    .as_ref()
                    .is_some_and(|orders| orders.send((*identifier, key.clone())).is_ok())
            });
        if !delivered {
            self.orders = None;
        }
        self.painted
            .retain(|identifier, _| wanted.contains_key(identifier));
        self.plain
            .retain(|identifier, _| wanted.contains_key(identifier));
        wanted.iter().for_each(|(identifier, key)| {
            let colour = plain_colour(key);
            let size = (
                key.width().cast_signed(),
                key.tokens().height().cast_signed(),
            );
            self.plain
                .entry(*identifier)
                .or_insert_with(|| SolidColorBuffer::new(size, colour))
                .update(size, colour);
        });
        self.requested = wanted;
    }

    pub(crate) fn receive(&mut self, (identifier, key, image): PaintedTitleBar) {
        if self.requested.contains_key(&identifier) {
            let buffer = image.as_ref().map(upload);
            self.painted.insert(identifier, PaintedBar { key, buffer });
        }
    }

    pub(crate) fn settled(&self) -> bool {
        self.orders.is_none()
            || self.requested.iter().all(|(identifier, key)| {
                self.painted
                    .get(identifier)
                    .is_some_and(|painted| &painted.key == key)
            })
    }

    pub(crate) fn element<Backend>(
        &self,
        renderer: &mut Backend,
        (identifier, bar, scale): (WindowIdentifier, Rectangle, f64),
    ) -> Option<SceneElement<Backend>>
    where
        Backend: Renderer + ImportAll + ImportMem,
        Backend::TextureId: Send + Clone + 'static,
    {
        let location = Point::<i32, Logical>::from((bar.x, bar.y))
            .to_f64()
            .to_physical(scale);
        let painted = self
            .painted
            .get(&identifier)
            .and_then(|painted| painted.buffer.as_ref())
            .and_then(|buffer| memory_element(renderer, location, buffer));
        let plain = || {
            let buffer = self.plain.get(&identifier)?;
            let location = location.to_i32_round();
            let element = SolidColorRenderElement::from_buffer(
                buffer,
                location,
                scale,
                1.0,
                Kind::Unspecified,
            );
            Some(SceneElement::from(element))
        };
        painted.map(SceneElement::from).or_else(plain)
    }
}

fn plain_colour(key: &TitleBarKey) -> Color32F {
    let colour = key.tokens().background();
    Color32F::from(
        [colour.red(), colour.green(), colour.blue(), colour.alpha()]
            .map(|channel| f32::from(channel) / f32::from(u8::MAX)),
    )
}

fn upload(image: &ShellImage) -> MemoryRenderBuffer {
    let premultiplied: Vec<u8> = image
        .rgba()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[red, green, blue, alpha]| {
            [red, green, blue]
                .map(|channel| scaled(channel, alpha))
                .into_iter()
                .chain(once(alpha))
        })
        .collect();
    let size = (image.width().cast_signed(), image.height().cast_signed());
    rgba_buffer(&premultiplied, size, 1)
}

fn scaled(channel: u8, alpha: u8) -> u8 {
    let product = u16::from(channel) * u16::from(alpha) / u16::from(u8::MAX);
    u8::try_from(product).unwrap_or(u8::MAX)
}
