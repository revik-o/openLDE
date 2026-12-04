use bon::Builder;

use crate::BackendChoice;

#[derive(Builder, Clone, Debug, Default, Eq, PartialEq)]
pub struct SessionOptions {
    #[builder(default)]
    backend: BackendChoice,
    #[builder(into)]
    socket_name: Option<String>,
    #[builder(default)]
    safe_mode: bool,
}

impl SessionOptions {
    pub fn backend(&self) -> BackendChoice {
        self.backend
    }

    pub fn socket_name(&self) -> Option<&str> {
        self.socket_name.as_deref()
    }

    pub fn safe_mode(&self) -> bool {
        self.safe_mode
    }
}
