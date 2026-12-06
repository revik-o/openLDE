#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecorationPreference {
    ServerSide,
    ClientSide,
    NoPreference,
    #[default]
    NotNegotiated,
}
