use bon::Builder;

#[derive(Builder, Clone, Copy, Debug, Eq, PartialEq)]
pub struct TouchpadDescription {
    pub name: &'static str,
    pub width_millimetres: i32,
    pub height_millimetres: i32,
    pub units_per_millimetre: i32,
    pub slot_count: u8,
}

impl TouchpadDescription {
    pub fn maximum_x(&self) -> i32 {
        self.width_millimetres * self.units_per_millimetre
    }

    pub fn maximum_y(&self) -> i32 {
        self.height_millimetres * self.units_per_millimetre
    }
}
