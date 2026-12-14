use bon::Builder;

#[derive(Builder, Clone, Copy, Debug)]
pub struct CursorBadge {
    pub(crate) size: (u32, u32),
    pub(crate) position: (i32, i32),
}
