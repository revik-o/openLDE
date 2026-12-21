use bon::Builder;

#[derive(Builder, Debug)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct OutputDescription {
    #[builder(default)]
    pub(crate) global: u32,
    #[builder(default)]
    pub(crate) name: String,
    #[builder(default)]
    pub(crate) mode: (i32, i32, i32),
    #[builder(default)]
    pub(crate) scale: i32,
    #[builder(default)]
    pub(crate) logical_position: (i32, i32),
    #[builder(default)]
    pub(crate) logical_size: (i32, i32),
}

impl OutputDescription {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn mode(&self) -> (i32, i32, i32) {
        self.mode
    }

    pub fn scale(&self) -> i32 {
        self.scale
    }

    pub fn logical_position(&self) -> (i32, i32) {
        self.logical_position
    }

    pub fn logical_size(&self) -> (i32, i32) {
        self.logical_size
    }
}
