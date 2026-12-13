use bon::Builder;

#[derive(Builder, Clone, Copy)]
pub struct BufferRequest {
    pub format: u32,
    pub modifier: u64,
    pub width: i32,
    pub height: i32,
    pub stride: u32,
    pub file_length: u64,
}
