#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Direction {
    Rightward,
    Leftward,
    Downward,
    Upward,
}

impl Direction {
    pub(crate) fn dominant(delta_x: f64, delta_y: f64) -> Option<Direction> {
        if delta_x.abs() >= delta_y.abs() {
            Self::along(delta_x, Direction::Rightward, Direction::Leftward)
        } else {
            Self::along(delta_y, Direction::Downward, Direction::Upward)
        }
    }

    pub(crate) fn extent(self, delta_x: f64, delta_y: f64) -> f64 {
        match self {
            Direction::Rightward | Direction::Leftward => delta_x.abs(),
            Direction::Downward | Direction::Upward => delta_y.abs(),
        }
    }

    pub(crate) fn opposes(self, other: Direction) -> bool {
        self.opposite() == other
    }

    fn opposite(self) -> Direction {
        match self {
            Direction::Rightward => Direction::Leftward,
            Direction::Leftward => Direction::Rightward,
            Direction::Downward => Direction::Upward,
            Direction::Upward => Direction::Downward,
        }
    }

    fn along(delta: f64, positive: Direction, negative: Direction) -> Option<Direction> {
        if delta > 0.0 {
            Some(positive)
        } else if delta < 0.0 {
            Some(negative)
        } else {
            None
        }
    }
}
