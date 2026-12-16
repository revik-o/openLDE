use std::time::Instant;

use openlde_input::{SessionShortcut, ShortcutModifiers};
use smithay::backend::input::KeyState;
use smithay::input::keyboard::{FilterResult, Keycode, KeysymHandle, ModifiersState};
use smithay::reexports::calloop::LoopSignal;
use tracing::warn;

use crate::compositor_state::HeadlessState;

pub(crate) type TerminalLauncher = Box<dyn Fn() + Send>;
pub(crate) type FrameObserver = Box<dyn Fn(Instant) + Send>;

pub(crate) fn chord(keysym: &KeysymHandle, modifiers: ModifiersState) -> Option<SessionShortcut> {
    let held = ShortcutModifiers::builder()
        .logo(modifiers.logo)
        .shift(modifiers.shift)
        .control(modifiers.ctrl)
        .alternate(modifiers.alt)
        .build();
    SessionShortcut::from_chord(keysym.modified_sym().raw(), held).or_else(|| {
        keysym
            .raw_latin_sym_or_raw_current_sym()
            .and_then(|latin| SessionShortcut::from_chord(latin.raw(), held))
    })
}

impl HeadlessState {
    pub(crate) fn intercept_shortcut(
        &mut self,
        (keycode, state): (Keycode, KeyState),
        shortcut: Option<SessionShortcut>,
    ) -> FilterResult<Option<SessionShortcut>> {
        if state == KeyState::Released {
            return if self.swallowed_keys.remove(&keycode) {
                FilterResult::Intercept(None)
            } else {
                FilterResult::Forward
            };
        }
        if shortcut.is_some() {
            self.swallowed_keys.insert(keycode);
            FilterResult::Intercept(shortcut)
        } else {
            self.swallowed_keys.remove(&keycode);
            FilterResult::Forward
        }
    }

    pub(crate) fn act_on_shortcut(&mut self, shortcut: SessionShortcut) {
        match shortcut {
            SessionShortcut::OpenTerminal => self.launch_terminal(),
            SessionShortcut::CloseWindow => self.close_window(self.windows.focused()),
            SessionShortcut::QuitSession => self.loop_signal.iter().for_each(LoopSignal::stop),
            SessionShortcut::SwitchToVirtualTerminal(_) => {}
        }
    }

    fn launch_terminal(&self) {
        if let Some(launch) = &self.open_terminal {
            launch();
        } else {
            warn!("cannot open a terminal: no terminal launcher is set");
        }
    }
}
