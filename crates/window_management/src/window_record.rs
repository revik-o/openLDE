use bon::Builder;

use crate::{WindowIdentifier, WindowState};

#[derive(Builder, Debug)]
pub struct WindowRecord {
    pub identifier: WindowIdentifier,
    #[builder(into)]
    pub title: String,
    #[builder(into)]
    pub application_identifier: String,
    #[builder(default)]
    pub state: WindowState,
}
