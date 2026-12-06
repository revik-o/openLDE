use bon::Builder;

use crate::DecorationMode;

#[derive(Debug, Clone, Builder)]
#[builder(builder_type(vis = "pub(crate)"), start_fn(vis = "pub(crate)"))]
pub struct ToplevelSnapshot {
    title: String,
    application_identifier: String,
    is_mapped: bool,
    size: (i32, i32),
    decoration_mode: DecorationMode,
}

impl ToplevelSnapshot {
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn application_identifier(&self) -> &str {
        &self.application_identifier
    }

    pub fn is_mapped(&self) -> bool {
        self.is_mapped
    }

    pub fn size(&self) -> (i32, i32) {
        self.size
    }

    pub fn decoration_mode(&self) -> DecorationMode {
        self.decoration_mode
    }
}
