//! F4 as a microphone key: the keyboard sends F20 (see `perfiles/`) and this mutes
//! Windows' microphone, shows a notice and marks the tray icon.

use crate::hotkey::{Hotkey, HotkeyError};

/// The spare key the maps of `perfiles/` put on F4.
pub const KEY: u8 = 20;

/// Listening while this lives.
pub struct MicKey {
    _hotkey: Hotkey,
}

#[cfg(windows)]
pub fn start() -> Result<Option<MicKey>, HotkeyError> {
    use crate::{hotkey, mic, overlay, tray};

    let mic = mic::spawn(mic::devices, |outcome| overlay::show(outcome.text()), tray::set_mic);
    let hotkey = hotkey::register(KEY, mic.toggler())?;
    Ok(Some(MicKey { _hotkey: hotkey }))
}

/// Only Windows has it.
#[cfg(not(windows))]
pub fn start() -> Result<Option<MicKey>, HotkeyError> {
    Ok(None)
}
