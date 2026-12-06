use openlde_end_to_end_testing::TestWindow;

pub enum Selection {
    Clipboard,
    Primary,
}

impl Selection {
    pub fn set(&self, window: &TestWindow, (mime_type, bytes): (&str, &[u8])) {
        match self {
            Self::Clipboard => window.set_selection(mime_type, bytes),
            Self::Primary => window.set_primary_selection(mime_type, bytes),
        }
    }

    pub fn offered(&self, window: &TestWindow) -> Vec<String> {
        match self {
            Self::Clipboard => window.offered_mime_types(),
            Self::Primary => window.offered_primary_mime_types(),
        }
    }

    pub fn receive(&self, window: &TestWindow, mime_type: &str) -> Option<Vec<u8>> {
        match self {
            Self::Clipboard => window.receive_selection(mime_type),
            Self::Primary => window.receive_primary_selection(mime_type),
        }
    }
}
