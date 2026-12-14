use bon::Builder;

use crate::cursor_badge::CursorBadge;

#[derive(Builder, Clone, Copy, Debug)]
pub struct CursorImage {
    pub(crate) size: (u32, u32),
    pub(crate) hotspot: (i32, i32),
    pub(crate) badge: Option<CursorBadge>,
}
