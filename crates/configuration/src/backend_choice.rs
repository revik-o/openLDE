#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BackendChoice {
    #[default]
    Automatic,
    Drm,
    Nested,
    Headless,
}
