use bon::Builder;

#[derive(Builder, Clone, Debug, Eq, Hash, PartialEq)]
pub struct IconRequest {
    #[builder(into)]
    name: String,
    size: u32,
    scale: u32,
}
