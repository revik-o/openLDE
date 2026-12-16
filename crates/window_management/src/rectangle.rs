use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rectangle {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rectangle {
    #[must_use]
    pub fn translated(self, (origin, target): (Self, Self)) -> Self {
        Self {
            x: self.x.saturating_add(target.x.saturating_sub(origin.x)),
            y: self.y.saturating_add(target.y.saturating_sub(origin.y)),
            ..self
        }
    }

    pub(crate) fn origin(&self) -> (i32, i32) {
        (self.x, self.y)
    }

    pub(crate) fn contains(self, horizontal: f64, vertical: f64) -> bool {
        let left = f64::from(self.x);
        let top = f64::from(self.y);
        (left..left + f64::from(self.width)).contains(&horizontal)
            && (top..top + f64::from(self.height)).contains(&vertical)
    }
}
