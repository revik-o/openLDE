use openlde_input::SessionShortcut;

const FIRST_SWITCH_KEYSYM: u32 = 0x1008_FE01;
const LAST_SWITCH_KEYSYM: u32 = 0x1008_FE0C;
const KEYSYM_BEFORE_SWITCH: u32 = 0x1008_FE00;
const KEYSYM_AFTER_SWITCH: u32 = 0x1008_FE0D;
const LETTER_A_KEYSYM: u32 = 0x61;
const F1_KEYSYM: u32 = 0xFFBE;

#[test]
fn virtual_terminal_keysyms_switch_terminals() {
    assert_eq!(
        SessionShortcut::from_keysym(FIRST_SWITCH_KEYSYM),
        Some(SessionShortcut::SwitchToVirtualTerminal(1)),
        "XF86Switch_VT_1 must switch to virtual terminal 1"
    );
    assert_eq!(
        SessionShortcut::from_keysym(LAST_SWITCH_KEYSYM),
        Some(SessionShortcut::SwitchToVirtualTerminal(12)),
        "XF86Switch_VT_12 must switch to virtual terminal 12"
    );
    let unrelated = [
        KEYSYM_BEFORE_SWITCH,
        KEYSYM_AFTER_SWITCH,
        LETTER_A_KEYSYM,
        F1_KEYSYM,
        0,
    ];
    let mapped = unrelated
        .into_iter()
        .filter(|keysym| SessionShortcut::from_keysym(*keysym).is_some())
        .collect::<Vec<_>>();
    assert_eq!(
        mapped,
        Vec::<u32>::new(),
        "keysyms outside XF86Switch_VT_1..12 must not map to a shortcut"
    );
}
