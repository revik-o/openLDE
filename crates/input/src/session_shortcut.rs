const FIRST_SWITCH_KEYSYM: u32 = 0x1008_FE01;
const VIRTUAL_TERMINAL_COUNT: u32 = 12;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionShortcut {
    SwitchToVirtualTerminal(u8),
}

impl SessionShortcut {
    pub fn from_keysym(keysym: u32) -> Option<SessionShortcut> {
        keysym
            .checked_sub(FIRST_SWITCH_KEYSYM)
            .filter(|offset| *offset < VIRTUAL_TERMINAL_COUNT)
            .and_then(|offset| u8::try_from(offset.saturating_add(1)).ok())
            .map(SessionShortcut::SwitchToVirtualTerminal)
    }
}
