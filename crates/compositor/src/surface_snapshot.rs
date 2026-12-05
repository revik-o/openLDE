use bon::Builder;

use crate::SurfaceIdentifier;

#[derive(Debug, Clone, Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct SurfaceSnapshot {
    identifier: SurfaceIdentifier,
    buffer_size: Option<(i32, i32)>,
    parent: Option<SurfaceIdentifier>,
    offset: (i32, i32),
}

impl SurfaceSnapshot {
    pub fn identifier(&self) -> SurfaceIdentifier {
        self.identifier
    }

    pub fn buffer_size(&self) -> Option<(i32, i32)> {
        self.buffer_size
    }

    pub fn parent(&self) -> Option<SurfaceIdentifier> {
        self.parent
    }

    pub fn offset(&self) -> (i32, i32) {
        self.offset
    }
}
