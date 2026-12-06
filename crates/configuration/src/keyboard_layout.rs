use bon::Builder;

#[derive(Builder, Clone, Debug, PartialEq, Eq)]
pub struct KeyboardLayout {
    #[builder(into)]
    pub layout: String,
    #[builder(default, into)]
    pub variant: String,
    #[builder(default, into)]
    pub options: String,
}

impl Default for KeyboardLayout {
    fn default() -> Self {
        Self::builder().layout("us").build()
    }
}
