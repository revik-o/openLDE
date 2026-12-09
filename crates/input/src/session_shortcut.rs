use crate::ShortcutModifiers;

const FIRST_SWITCH_KEYSYM: u32 = 0x1008_FE01;
const VIRTUAL_TERMINAL_COUNT: u32 = 12;
const RETURN_KEYSYM: u32 = 0xFF0D;
const ESCAPE_KEYSYM: u32 = 0xFF1B;
const LOWER_Q_KEYSYM: u32 = 0x71;
const UPPER_Q_KEYSYM: u32 = 0x51;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionShortcut {
    SwitchToVirtualTerminal(u8),
    OpenTerminal,
    CloseWindow,
    QuitSession,
}

impl SessionShortcut {
    pub fn from_keysym(keysym: u32) -> Option<SessionShortcut> {
        keysym
            .checked_sub(FIRST_SWITCH_KEYSYM)
            .filter(|offset| *offset < VIRTUAL_TERMINAL_COUNT)
            .and_then(|offset| u8::try_from(offset.saturating_add(1)).ok())
            .map(SessionShortcut::SwitchToVirtualTerminal)
    }

    pub fn from_chord(keysym: u32, modifiers: ShortcutModifiers) -> Option<SessionShortcut> {
        let logo = ShortcutModifiers::builder().logo(true).build();
        let logo_and_shift = ShortcutModifiers::builder().logo(true).shift(true).build();
        match keysym {
            RETURN_KEYSYM if modifiers == logo => Some(SessionShortcut::OpenTerminal),
            LOWER_Q_KEYSYM | UPPER_Q_KEYSYM if modifiers == logo => {
                Some(SessionShortcut::CloseWindow)
            }
            ESCAPE_KEYSYM if modifiers == logo_and_shift => Some(SessionShortcut::QuitSession),
            _ => SessionShortcut::from_keysym(keysym),
        }
    }
}
