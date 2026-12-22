//! Muting Windows' default capture devices (Core Audio). It only reads and writes the
//! endpoint's mute switch: no audio stream is opened and nothing is recorded.
//!
//! The logic works on any `Capture`, so it is tested without Windows or a microphone.

use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::time::Duration;

use crate::i18n::t;

/// How often the state is read again, to notice changes made by other programs.
const POLL: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MicState {
    Active,
    Muted,
    /// The two default devices differ (another program changed one of them).
    Partial,
    NoMic,
    Unknown,
}

impl MicState {
    pub fn text(self) -> &'static str {
        match self {
            MicState::Active => t("Microphone on", "Microfono attivo"),
            MicState::Muted => t("Microphone muted", "Microfono disattivato"),
            MicState::Partial => t("Only one microphone is muted", "Un solo microfono è disattivato"),
            MicState::NoMic => t("No microphone found", "Nessun microfono trovato"),
            MicState::Unknown => t("Could not read the microphone", "Impossibile leggere il microfono"),
        }
    }
}

/// The result of pressing the key.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Read back after the change, never assumed.
    pub state: MicState,
    pub failed: bool,
}

impl Outcome {
    pub fn text(&self) -> String {
        if !self.failed || self.state == MicState::NoMic {
            return self.state.text().into();
        }
        let failed = t("Could not change the microphone", "Impossibile cambiare il microfono");
        format!("{failed}\n{}", self.state.text())
    }
}

/// One capture device.
pub trait Capture {
    fn muted(&self) -> Result<bool, String>;
    fn set_muted(&self, muted: bool) -> Result<(), String>;
}

/// The default capture devices, without repeats; empty when there is no microphone.
pub type Devices<C> = Result<Vec<C>, String>;

pub fn read<C: Capture>(devices: &Devices<C>) -> MicState {
    let Ok(devices) = devices else { return MicState::Unknown };
    let Ok(muted) = devices.iter().map(Capture::muted).collect::<Result<Vec<_>, _>>() else {
        return MicState::Unknown;
    };
    match muted.iter().filter(|m| **m).count() {
        _ if muted.is_empty() => MicState::NoMic,
        0 => MicState::Active,
        n if n == muted.len() => MicState::Muted,
        _ => MicState::Partial,
    }
}

/// Unmute when every device is muted, otherwise mute them all, so they end up alike.
pub fn toggle<C: Capture>(devices: &Devices<C>) -> Outcome {
    let before = read(devices);
    let list = match devices {
        Ok(list) if !matches!(before, MicState::NoMic | MicState::Unknown) => list,
        _ => return Outcome { state: before, failed: true },
    };
    let mute = before != MicState::Muted;
    // Try every device even if one fails.
    let errors = list.iter().filter(|d| d.set_muted(mute).is_err()).count();
    let state = read(devices);
    let wanted = if mute { MicState::Muted } else { MicState::Active };
    Outcome { state, failed: errors > 0 || state != wanted }
}

/// The thread that owns the audio devices.
pub struct Mic {
    presses: Sender<()>,
}

impl Mic {
    /// A handle that asks the thread to toggle.
    pub fn toggler(&self) -> impl Fn() + Send + 'static {
        let presses = self.presses.clone();
        move || {
            let _ = presses.send(());
        }
    }
}

/// `devices` is asked again every time, so a change of default device is followed.
/// `on_toggle` reports each press, `on_change` every new state, whoever caused it.
/// The thread ends when the `Mic` and its togglers are dropped.
pub fn spawn<C: Capture>(
    devices: impl Fn() -> Devices<C> + Send + 'static,
    on_toggle: impl Fn(Outcome) + Send + 'static,
    on_change: impl Fn(Option<MicState>) + Send + 'static,
) -> Mic {
    let (presses, rx) = channel();
    std::thread::spawn(move || {
        let mut last = None;
        let mut next = Err(RecvTimeoutError::Timeout);
        loop {
            let state = match next {
                Ok(()) => {
                    let outcome = toggle(&devices());
                    let state = outcome.state;
                    on_toggle(outcome);
                    state
                }
                Err(RecvTimeoutError::Timeout) => read(&devices()),
                Err(RecvTimeoutError::Disconnected) => break,
            };
            if last != Some(state) {
                last = Some(state);
                on_change(last);
            }
            next = rx.recv_timeout(POLL);
        }
        on_change(None);
    });
    Mic { presses }
}

/// A red dot with a white rim in the bottom-right corner of an RGBA icon.
pub fn badge(rgba: &mut [u8], width: u32, height: u32) {
    let radius = width.min(height) as f32 * 0.28;
    let (cx, cy) = (width as f32 - radius, height as f32 - radius);
    for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((i as u32 % width) as f32 + 0.5, (i as u32 / width) as f32 + 0.5);
        let distance = (x - cx).hypot(y - cy);
        if distance <= radius * 0.75 {
            pixel.copy_from_slice(&[220, 50, 50, 255]);
        } else if distance <= radius {
            pixel.copy_from_slice(&[255, 255, 255, 255]);
        }
    }
}

#[cfg(windows)]
pub use win::devices;

#[cfg(windows)]
mod win {
    use windows::core::HRESULT;
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{eCapture, eCommunications, eConsole, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    /// `HRESULT_FROM_WIN32(ERROR_NOT_FOUND)`: there is no device for that role.
    const NOT_FOUND: HRESULT = HRESULT(0x8007_0490_u32 as i32);

    pub struct Device(IAudioEndpointVolume);

    impl super::Capture for Device {
        fn muted(&self) -> Result<bool, String> {
            // SAFETY: a live COM interface, used on the thread that created it.
            unsafe { self.0.GetMute() }.map(|m| m.as_bool()).map_err(|e| e.to_string())
        }

        fn set_muted(&self, muted: bool) -> Result<(), String> {
            // SAFETY: as above; a null event context is allowed.
            unsafe { self.0.SetMute(muted, std::ptr::null()) }.map_err(|e| e.to_string())
        }
    }

    /// The default capture device and the default communications one, once if they are the same.
    pub fn devices() -> super::Devices<Device> {
        let error = |e: windows::core::Error| e.to_string();
        // SAFETY: plain COM calls on this thread. Initializing it again is harmless.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(error)?;
            let (mut ids, mut devices) = (Vec::new(), Vec::new());
            for role in [eConsole, eCommunications] {
                let device = match enumerator.GetDefaultAudioEndpoint(eCapture, role) {
                    Ok(d) => d,
                    Err(e) if e.code() == NOT_FOUND => continue,
                    Err(e) => return Err(error(e)),
                };
                let raw = device.GetId().map_err(error)?;
                let id = raw.to_string().map_err(|e| e.to_string());
                CoTaskMemFree(Some(raw.0.cast_const().cast()));
                let id = id?;
                if !ids.contains(&id) {
                    ids.push(id);
                    devices.push(Device(device.Activate(CLSCTX_ALL, None).map_err(error)?));
                }
            }
            Ok(devices)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::{Arc, Mutex};

    struct Fake {
        muted: Cell<bool>,
        /// Accepts the call but keeps its state, or refuses it.
        stuck: bool,
        refuses: bool,
    }

    fn fake(muted: bool) -> Fake {
        Fake { muted: Cell::new(muted), stuck: false, refuses: false }
    }

    impl Capture for Fake {
        fn muted(&self) -> Result<bool, String> {
            Ok(self.muted.get())
        }

        fn set_muted(&self, muted: bool) -> Result<(), String> {
            if self.refuses {
                return Err("refused".into());
            }
            if !self.stuck {
                self.muted.set(muted);
            }
            Ok(())
        }
    }

    #[test]
    fn toggles_every_device_together() {
        let devices = Ok(vec![fake(false), fake(false)]);
        assert_eq!(toggle(&devices), Outcome { state: MicState::Muted, failed: false });
        assert_eq!(toggle(&devices), Outcome { state: MicState::Active, failed: false });
    }

    #[test]
    fn differing_devices_are_muted_first() {
        let devices = Ok(vec![fake(true), fake(false)]);
        assert_eq!(read(&devices), MicState::Partial);
        assert_eq!(toggle(&devices), Outcome { state: MicState::Muted, failed: false });
    }

    #[test]
    fn reports_what_was_read_back() {
        for broken in [Fake { stuck: true, ..fake(false) }, Fake { refuses: true, ..fake(false) }] {
            let devices = Ok(vec![fake(false), broken]);
            assert_eq!(toggle(&devices), Outcome { state: MicState::Partial, failed: true });
        }
    }

    #[test]
    fn no_microphone_or_no_access() {
        let none: Devices<Fake> = Ok(Vec::new());
        assert_eq!(toggle(&none), Outcome { state: MicState::NoMic, failed: true });
        let broken: Devices<Fake> = Err("boom".into());
        assert_eq!(toggle(&broken), Outcome { state: MicState::Unknown, failed: true });
    }

    #[test]
    fn follows_changes_made_elsewhere() {
        struct Shared(Arc<Mutex<bool>>);
        impl Capture for Shared {
            fn muted(&self) -> Result<bool, String> {
                Ok(*self.0.lock().unwrap())
            }
            fn set_muted(&self, muted: bool) -> Result<(), String> {
                *self.0.lock().unwrap() = muted;
                Ok(())
            }
        }
        let muted = Arc::new(Mutex::new(false));
        let device = muted.clone();
        let (tx, rx) = channel();
        let mic = spawn(
            move || Ok(vec![Shared(device.clone())]),
            |_| {},
            move |s| {
                let _ = tx.send(s);
            },
        );
        let next = || rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(next(), Some(MicState::Active));
        *muted.lock().unwrap() = true;
        assert_eq!(next(), Some(MicState::Muted));
        mic.toggler()();
        assert_eq!(next(), Some(MicState::Active));
        drop(mic);
        assert_eq!(next(), None);
    }

    /// Only reads: it must not change the microphone of whoever runs the tests.
    #[cfg(windows)]
    #[test]
    fn reads_the_real_devices() {
        println!("{:?}", read(&devices()));
    }

    #[test]
    fn badge_only_touches_the_corner() {
        let mut icon = vec![0u8; 64 * 64 * 4];
        badge(&mut icon, 64, 64);
        let pixel = |x: usize, y: usize| &icon[(y * 64 + x) * 4..][..4];
        assert_eq!(pixel(0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(46, 46), [220, 50, 50, 255]);
    }
}
