use std::collections::BTreeMap;
use std::iter::once;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::Builder as ThreadBuilder;

use bon::Builder;
use openlde_shell_interface::{
    PanicBoundary, ShellImage, TitleBarLayout, TitleBarPainter, TitleBarPart,
};
use openlde_theme::{ColourScheme, TitleBarTokens};
use openlde_window_management::WindowIdentifier;
use smithay::reexports::calloop::channel::Sender as LoopSender;

pub(crate) type PaintOrder = (WindowIdentifier, TitleBarKey);
pub(crate) type PaintedTitleBar = (WindowIdentifier, TitleBarKey, Option<ShellImage>);

#[derive(Builder, Clone, Debug, PartialEq, Eq)]
pub(crate) struct TitleBarKey {
    title: String,
    width: u32,
    scheme: ColourScheme,
    hovered: Option<TitleBarPart>,
    active: bool,
}

impl TitleBarKey {
    pub(crate) fn tokens(&self) -> TitleBarTokens {
        TitleBarTokens::for_scheme(self.scheme)
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    fn paint(&self) -> ShellImage {
        let layout = TitleBarLayout::builder()
            .window_width(self.width)
            .tokens(self.tokens())
            .maybe_hovered(self.hovered)
            .active(self.active)
            .build();
        TitleBarPainter::paint_with_title(&layout, &self.title)
    }
}

pub(crate) fn start_painting(results: LoopSender<PaintedTitleBar>) -> Option<Sender<PaintOrder>> {
    let (orders, received) = channel();
    ThreadBuilder::new()
        .name("openlde-title-bars".into())
        .spawn(move || paint_orders(&received, &results))
        .ok()?;
    Some(orders)
}

fn paint_orders(received: &Receiver<PaintOrder>, results: &LoopSender<PaintedTitleBar>) {
    let mut boundary = PanicBoundary::new("title bar");
    let _ = received
        .iter()
        .map(|first| {
            once(first)
                .chain(received.try_iter())
                .collect::<BTreeMap<_, _>>()
        })
        .flat_map(BTreeMap::into_iter)
        .map(|(identifier, key)| {
            let image = boundary.run(|| Some(key.paint())).unwrap_or_reset(None);
            (identifier, key, image)
        })
        .try_for_each(|painted| results.send(painted));
}
