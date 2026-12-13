#[derive(Debug, PartialEq)]
pub enum CreationAnswer {
    Created,
    Failed,
    ProtocolError(String),
    Unanswered,
}

impl CreationAnswer {
    pub fn is_rejection(&self) -> bool {
        match self {
            Self::Failed => true,
            Self::ProtocolError(interface) => interface == "zwp_linux_buffer_params_v1",
            Self::Created | Self::Unanswered => false,
        }
    }
}
