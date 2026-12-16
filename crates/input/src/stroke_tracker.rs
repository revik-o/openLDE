use bon::Builder;

use crate::direction::Direction;
use crate::pointer_motion::PointerMotion;
use crate::stroke::Stroke;

const MINIMUM_STROKE_DISTANCE: f64 = 30.0;

#[derive(Builder, Debug, Default)]
pub(crate) struct StrokeTracker {
    stroke: Option<Stroke>,
    last_counted: Option<Direction>,
    #[builder(default)]
    travelled: f64,
}

impl StrokeTracker {
    pub(crate) fn follow(&mut self, motion: PointerMotion) -> Option<f64> {
        let (delta_x, delta_y) = (motion.delta_x(), motion.delta_y());
        if !(delta_x.is_finite() && delta_y.is_finite()) {
            return None;
        }
        let direction = Direction::dominant(delta_x, delta_y)?;
        self.travelled += delta_x.hypot(delta_y);
        let before = self
            .stroke
            .filter(|stroke| stroke.direction() == direction)
            .map_or(0.0, |stroke| stroke.distance());
        let distance = before + direction.extent(delta_x, delta_y);
        self.stroke = Some(Stroke::new(direction, distance));
        if before < MINIMUM_STROKE_DISTANCE && distance >= MINIMUM_STROKE_DISTANCE {
            self.count(direction)
        } else {
            None
        }
    }

    fn count(&mut self, direction: Direction) -> Option<f64> {
        let reversed = self
            .last_counted
            .is_some_and(|last| last.opposes(direction));
        self.last_counted = Some(direction);
        reversed.then_some(self.travelled)
    }
}
