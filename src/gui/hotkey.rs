//! Global hotkeys on the F13–F24 keys the keyboard can send but nothing else uses.
//!
//! Windows' `RegisterHotKey`, not a keyboard hook: the app is told about that one key
//! and sees nothing else that is typed.

/// Why a key could not be registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyError {
    /// Another program has it.
    Taken,
    Other(String),
}

/// The virtual-key code of F13 to F24.
#[cfg(any(windows, test))]
fn virtual_key(number: u8) -> Option<u32> {
    (13..=24).contains(&number).then(|| 0x7C + u32::from(number - 13))
}

#[cfg(windows)]
pub use win::{register, Hotkey};

#[cfg(windows)]
mod win {
    use std::sync::mpsc;

    use windows_sys::Win32::Foundation::{GetLastError, ERROR_HOTKEY_ALREADY_REGISTERED};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GetMessageW, PostThreadMessageW, HWND_MESSAGE, MSG, WM_HOTKEY, WM_QUIT,
    };

    use super::{virtual_key, HotkeyError};

    /// A registered key; dropping it frees the key.
    pub struct Hotkey {
        thread_id: u32,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    impl Drop for Hotkey {
        fn drop(&mut self) {
            // SAFETY: posting to a thread of ours; WM_QUIT ends its message loop.
            unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
            // Wait until the key is free, in case it is registered again right away.
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }

    /// Call `on_press` each time F`number` is pressed, without modifiers. Holding it down counts once.
    pub fn register(number: u8, on_press: impl Fn() + Send + 'static) -> Result<Hotkey, HotkeyError> {
        let key = virtual_key(number).ok_or_else(|| HotkeyError::Other(format!("F{number} is not a spare key")))?;
        let (ready_tx, ready_rx) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            const ID: i32 = 1;
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            // SAFETY: plain Win32 calls; the window and the hotkey stay on this thread.
            unsafe {
                // A message-only window to receive the key: never shown.
                let null = std::ptr::null_mut;
                let window = CreateWindowExW(
                    0,
                    class.as_ptr(),
                    std::ptr::null(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    null(),
                    null(),
                    std::ptr::null(),
                );
                if window.is_null() || RegisterHotKey(window, ID, MOD_NOREPEAT, key) == 0 {
                    let _ = ready_tx.send(Err(match GetLastError() {
                        ERROR_HOTKEY_ALREADY_REGISTERED => HotkeyError::Taken,
                        code => HotkeyError::Other(std::io::Error::from_raw_os_error(code as i32).to_string()),
                    }));
                    if !window.is_null() {
                        DestroyWindow(window);
                    }
                    return;
                }
                // The window created the message queue, so WM_QUIT can be posted from now on.
                let _ = ready_tx.send(Ok(GetCurrentThreadId()));
                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    if msg.message == WM_HOTKEY {
                        on_press();
                    }
                }
                UnregisterHotKey(window, ID);
                DestroyWindow(window);
            }
        });
        match ready_rx.recv() {
            Ok(Ok(thread_id)) => Ok(Hotkey { thread_id, thread: Some(thread) }),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(HotkeyError::Other(e.to_string())),
        }
    }
}

/// Elsewhere there are no global hotkeys: nothing is ever registered.
#[cfg(not(windows))]
pub struct Hotkey;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spare_function_keys() {
        assert_eq!(virtual_key(13), Some(0x7C));
        assert_eq!(virtual_key(19), Some(0x82));
        assert_eq!(virtual_key(20), Some(0x83));
        assert_eq!(virtual_key(24), Some(0x87));
        assert_eq!(virtual_key(12), None);
        assert_eq!(virtual_key(25), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_key_can_be_held_only_once() {
        let first = register(23, || {}).expect("F23 is free on the test machine");
        assert_eq!(register(23, || {}).err(), Some(HotkeyError::Taken));
        drop(first);
        assert!(register(23, || {}).is_ok(), "dropping it frees the key");
    }
}
