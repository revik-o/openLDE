use crate::direction::Direction;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Stroke {
    direction: Direction,
    distance: f64,
}

impl Stroke {
    pub(crate) fn new(direction: Direction, distance: f64) -> Stroke {
        Stroke {
            direction,
            distance,
        }
    }

    pub(crate) fn direction(&self) -> Direction {
        self.direction
    }

    pub(crate) fn distance(&self) -> f64 {
        self.distance
    }
}
