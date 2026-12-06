use bon::Builder;

#[derive(Builder, Clone, Debug, Eq, Hash, PartialEq)]
pub struct IconRequest {
    #[builder(into)]
    pub(crate) name: String,
    pub(crate) size: u32,
    pub(crate) scale: u32,
}
