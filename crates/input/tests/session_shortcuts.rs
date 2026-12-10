use openlde_input::{SessionShortcut, ShortcutModifiers};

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

const RETURN_KEYSYM: u32 = 0xFF0D;
const ESCAPE_KEYSYM: u32 = 0xFF1B;
const LOWER_Q_KEYSYM: u32 = 0x71;
const UPPER_Q_KEYSYM: u32 = 0x51;

fn nothing() -> ShortcutModifiers {
    ShortcutModifiers::builder().build()
}

fn logo() -> ShortcutModifiers {
    ShortcutModifiers::builder().logo(true).build()
}

fn shift() -> ShortcutModifiers {
    ShortcutModifiers::builder().shift(true).build()
}

fn logo_and_shift() -> ShortcutModifiers {
    ShortcutModifiers::builder().logo(true).shift(true).build()
}

fn logo_and_control() -> ShortcutModifiers {
    ShortcutModifiers::builder()
        .logo(true)
        .control(true)
        .build()
}

fn logo_shift_and_control() -> ShortcutModifiers {
    ShortcutModifiers::builder()
        .logo(true)
        .shift(true)
        .control(true)
        .build()
}

#[test]
fn super_return_opens_a_terminal() {
    assert_eq!(
        SessionShortcut::from_chord(RETURN_KEYSYM, logo()),
        Some(SessionShortcut::OpenTerminal),
        "Super+Return must open a terminal"
    );
    assert_eq!(
        SessionShortcut::from_chord(RETURN_KEYSYM, nothing()),
        None,
        "Return alone must reach the client"
    );
    assert_eq!(
        SessionShortcut::from_chord(RETURN_KEYSYM, logo_and_shift()),
        None,
        "Super+Shift+Return has an extra modifier and must not open a terminal"
    );
}

#[test]
fn super_q_closes_the_focused_window() {
    assert_eq!(
        SessionShortcut::from_chord(LOWER_Q_KEYSYM, logo()),
        Some(SessionShortcut::CloseWindow),
        "Super+Q must close the focused window"
    );
    assert_eq!(
        SessionShortcut::from_chord(LOWER_Q_KEYSYM, nothing()),
        None,
        "Q alone must reach the client"
    );
    assert_eq!(
        SessionShortcut::from_chord(LOWER_Q_KEYSYM, logo_and_control()),
        None,
        "Super+Control+Q has an extra modifier and must not close the window"
    );
}

#[test]
fn super_upper_case_q_closes_the_focused_window() {
    assert_eq!(
        SessionShortcut::from_chord(UPPER_Q_KEYSYM, logo()),
        Some(SessionShortcut::CloseWindow),
        "Super+Q with Caps Lock on must close the focused window"
    );
    assert_eq!(
        SessionShortcut::from_chord(UPPER_Q_KEYSYM, nothing()),
        None,
        "upper-case Q alone must reach the client"
    );
    assert_eq!(
        SessionShortcut::from_chord(UPPER_Q_KEYSYM, logo_and_shift()),
        None,
        "Super+Shift+Q has an extra modifier and must not close the window"
    );
}

#[test]
fn quitting_needs_the_full_chord() {
    let attempts = [
        ("Super+Escape", logo()),
        ("Shift+Escape", shift()),
        ("Super+Shift+Control+Escape", logo_shift_and_control()),
        ("Escape", nothing()),
    ];
    let quitting = attempts
        .into_iter()
        .filter(|(_, held)| SessionShortcut::from_chord(ESCAPE_KEYSYM, *held).is_some())
        .map(|(name, _)| name)
        .collect::<Vec<_>>();
    assert_eq!(
        quitting,
        Vec::<&str>::new(),
        "only Super+Shift+Escape may quit the session"
    );
    assert_eq!(
        SessionShortcut::from_chord(ESCAPE_KEYSYM, logo_and_shift()),
        Some(SessionShortcut::QuitSession),
        "Super+Shift+Escape must quit the session"
    );
}
