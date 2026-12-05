use bon::Builder;
use openlde_window_management::Rectangle;

#[derive(Builder, Clone, Debug, Eq, PartialEq)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct CapturedFrame {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    #[builder(default)]
    damage: Vec<Rectangle>,
}

impl CapturedFrame {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn damage(&self) -> &[Rectangle] {
        &self.damage
    }

    pub fn pixel_at(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let index = u64::from(y) * u64::from(self.width) + u64::from(x);
        let (pixels, _) = self.pixels.as_chunks::<4>();
        pixels.get(usize::try_from(index).ok()?).copied()
    }
}
