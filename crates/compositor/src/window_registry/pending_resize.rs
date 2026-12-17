use std::collections::VecDeque;

use bon::Builder;
use openlde_window_management::{Rectangle, Size};
use smithay::reexports::wayland_protocols::xdg::shell::server::xdg_toplevel::State;
use smithay::utils::Serial;
use smithay::wayland::shell::xdg::ToplevelSurface;

use super::resize_limits::{limited, room};
use crate::frame_bounds::union;
use crate::resize_edges::ResizeEdges;

type Anchor = (Rectangle, ResizeEdges);
type Configured = (Anchor, Size);

#[derive(Clone, Copy, Default)]
enum KeptInside {
    #[default]
    Desktop,
    DesktopAndAskedFrame,
}

impl KeptInside {
    fn area(self, desktop: Rectangle, asked: Rectangle) -> Rectangle {
        match self {
            Self::Desktop => desktop,
            Self::DesktopAndAskedFrame => union(desktop, asked),
        }
    }
}

#[derive(Builder)]
pub(super) struct PendingResize {
    edges: ResizeEdges,
    asked: Size,
    room: Size,
    frame: Rectangle,
    sent: Size,
    #[builder(default)]
    awaiting_commit: bool,
    #[builder(default)]
    released: bool,
    #[builder(default)]
    resizing: bool,
    #[builder(skip)]
    kept_inside: KeptInside,
    #[builder(default)]
    unanswered: VecDeque<(Serial, Configured)>,
    acknowledged: Option<Serial>,
    answered: Option<Configured>,
}

impl PendingResize {
    pub(super) fn start_drag(&mut self) -> Size {
        self.released = false;
        self.sent
    }

    pub(super) fn shift(&mut self, shift: (Rectangle, Rectangle)) {
        let shifted = |((frame, edges), size): Configured| ((frame.translated(shift), edges), size);
        self.kept_inside = KeptInside::DesktopAndAskedFrame;
        self.frame = self.frame.translated(shift);
        self.unanswered
            .iter_mut()
            .for_each(|(_, configured)| *configured = shifted(*configured));
        self.answered = self.answered.map(shifted);
    }

    pub(super) fn keep_inside_desktop(&mut self) {
        self.kept_inside = KeptInside::Desktop;
    }

    pub(super) fn aim(&mut self, (edges, asked): (ResizeEdges, Size), bounds: Rectangle) {
        self.edges = edges;
        self.asked = asked;
        self.room = room(self.sent, self.frame, (edges, bounds));
    }

    pub(super) fn configure_wanted(&mut self, toplevel: &ToplevelSurface) {
        if self.released || self.awaiting_commit {
            return;
        }
        let size = self.allowed(toplevel);
        if size != self.sent {
            set_size(toplevel, size, true);
            let serial = toplevel.send_pending_configure();
            self.record_sent(size, serial);
            self.awaiting_commit = true;
            self.resizing = true;
        }
    }

    pub(super) fn release(&mut self, toplevel: &ToplevelSurface) {
        let size = self.allowed(toplevel);
        self.released = true;
        let changed = size != self.sent;
        if changed || self.resizing {
            set_size(toplevel, size, false);
            let serial = toplevel.send_configure();
            if changed {
                self.record_sent(size, Some(serial));
            } else {
                self.record_repeated(serial);
            }
        }
        self.resizing = false;
    }

    pub(super) fn fit(
        &mut self,
        toplevel: &ToplevelSurface,
        (frame, bounds): (Rectangle, Rectangle),
    ) {
        let ((_, answered_edges), answered) = self.answered_configure();
        let excess = Size::new(
            axis_excess(frame.width, bounds.width, answered_edges.horizontal),
            axis_excess(frame.height, bounds.height, answered_edges.vertical),
        );
        if excess == Size::default() {
            return;
        }
        let fitted = Size::new(
            fitted_length(self.sent.width, answered.width, excess.width),
            fitted_length(self.sent.height, answered.height, excess.height),
        );
        let size = limited(
            toplevel.wl_surface(),
            (ResizeEdges::BOTH, fitted),
            (self.sent, fitted),
        );
        if size != self.sent {
            self.room = Size::new(
                capped(self.room.width, (excess.width, size.width)),
                capped(self.room.height, (excess.height, size.height)),
            );
            set_size(toplevel, size, self.resizing);
            let serial = toplevel.send_pending_configure();
            self.record_sent(size, serial);
        }
    }

    pub(super) fn has_unanswered(&self) -> bool {
        !self.unanswered.is_empty()
    }

    pub(super) fn is_over(&self) -> bool {
        self.released && !self.has_unanswered()
    }

    pub(super) fn acknowledge(&mut self, serial: Serial) {
        self.acknowledged = Some(serial);
    }

    pub(super) fn answer_within(
        &mut self,
        desktop: Option<Rectangle>,
    ) -> Option<(Anchor, Option<Rectangle>)> {
        let (anchor, _) = self.answer()?;
        let (asked, _) = anchor;
        let allowed = desktop.map(|desktop| self.kept_inside.area(desktop, asked));
        Some((anchor, allowed))
    }

    fn answered_configure(&self) -> Configured {
        self.answered
            .or_else(|| self.unanswered.front().map(|&(_, configured)| configured))
            .unwrap_or(((self.frame, self.edges), self.sent))
    }

    fn answer(&mut self) -> Option<Configured> {
        if let Some(acknowledged) = self.acknowledged.take() {
            let count = self
                .unanswered
                .iter()
                .take_while(|(serial, _)| *serial <= acknowledged)
                .count();
            let latest = self.unanswered.drain(..count).next_back();
            self.answered = latest.map(|(_, configured)| configured).or(self.answered);
        }
        let oldest = self.unanswered.front().map(|&(_, configured)| configured);
        self.answered.or(oldest)
    }

    pub(super) fn follow_answer(&mut self, toplevel: &ToplevelSurface) {
        self.awaiting_commit = false;
        self.configure_wanted(toplevel);
    }

    fn allowed(&self, toplevel: &ToplevelSurface) -> Size {
        limited(
            toplevel.wl_surface(),
            (self.edges, self.asked),
            (self.sent, self.room),
        )
    }

    fn record_repeated(&mut self, serial: Serial) {
        let configured = self
            .unanswered
            .back()
            .map(|&(_, configured)| configured)
            .or(self.answered)
            .unwrap_or(((self.frame, self.edges), self.sent));
        self.unanswered.push_back((serial, configured));
    }

    fn record_sent(&mut self, size: Size, serial: Option<Serial>) {
        let width = self
            .frame
            .width
            .saturating_add(size.width.saturating_sub(self.sent.width));
        let height = self
            .frame
            .height
            .saturating_add(size.height.saturating_sub(self.sent.height));
        self.frame = anchored_frame(self.frame, Size::new(width, height), self.edges);
        self.sent = size;
        let configured = ((self.frame, self.edges), size);
        self.unanswered
            .extend(serial.map(|serial| (serial, configured)));
    }
}

fn axis_excess(frame: i32, bounds: i32, direction: i32) -> i32 {
    if direction == 0 {
        0
    } else {
        frame.saturating_sub(bounds).max(0)
    }
}

fn fitted_length(sent: i32, answered: i32, excess: i32) -> i32 {
    if excess > 0 {
        answered.saturating_sub(excess)
    } else {
        sent
    }
}

fn capped(room: i32, (excess, fitted): (i32, i32)) -> i32 {
    if excess > 0 { room.min(fitted) } else { room }
}

pub(super) fn anchored_frame(anchor: Rectangle, size: Size, edges: ResizeEdges) -> Rectangle {
    Rectangle {
        x: anchored((anchor.x, anchor.width), size.width, edges.horizontal),
        y: anchored((anchor.y, anchor.height), size.height, edges.vertical),
        width: size.width,
        height: size.height,
    }
}

fn anchored((start, length): (i32, i32), new_length: i32, direction: i32) -> i32 {
    if direction < 0 {
        start.saturating_add(length).saturating_sub(new_length)
    } else {
        start
    }
}

fn set_size(toplevel: &ToplevelSurface, size: Size, resizing: bool) {
    toplevel.with_pending_state(|pending| {
        pending.size = Some((size.width, size.height).into());
        if resizing {
            pending.states.set(State::Resizing);
        } else {
            pending.states.unset(State::Resizing);
        }
    });
}
