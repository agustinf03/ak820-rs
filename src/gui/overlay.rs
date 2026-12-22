//! A short notice near the bottom of the screen. It never takes the focus: it cannot be
//! activated and clicks go through it. (Exclusive full-screen games draw over it.)

#[cfg(windows)]
pub use win::show;

#[cfg(windows)]
mod win {
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::{Mutex, OnceLock};

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// How long the notice stays, in ms.
    const DURATION: u32 = 1600;
    const TIMER: usize = 1;

    static TEXT: Mutex<String> = Mutex::new(String::new());

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Show `text`, replacing whatever is shown.
    pub fn show(text: String) {
        static THREAD: OnceLock<Option<(Mutex<Sender<String>>, u32)>> = OnceLock::new();
        let thread = THREAD.get_or_init(|| {
            let (tx, rx) = channel();
            let (ready_tx, ready_rx) = channel();
            std::thread::spawn(move || run(rx, ready_tx));
            Some((Mutex::new(tx), ready_rx.recv().ok()?))
        });
        let Some((tx, id)) = thread else { return };
        if tx.lock().is_ok_and(|tx| tx.send(text).is_ok()) {
            // SAFETY: posting to a thread of ours.
            unsafe { PostThreadMessageW(*id, WM_APP, 0, 0) };
        }
    }

    /// The window and its message loop.
    fn run(texts: Receiver<String>, ready: Sender<u32>) {
        let class = wide("ak820-notice");
        // SAFETY: plain Win32 calls; the strings outlive them and the window stays on this thread.
        unsafe {
            let wc = WNDCLASSW { lpfnWndProc: Some(window_proc), lpszClassName: class.as_ptr(), ..std::mem::zeroed() };
            RegisterClassW(&wc);
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }
            SetLayeredWindowAttributes(hwnd, 0, 235, LWA_ALPHA);
            let _ = ready.send(GetCurrentThreadId());
            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.hwnd.is_null() && msg.message == WM_APP {
                    if let Some(text) = texts.try_iter().last() {
                        place(hwnd, text);
                    }
                    continue;
                }
                DispatchMessageW(&msg);
            }
        }
    }

    /// Size for the display's scale, center above the taskbar and show without activating.
    unsafe fn place(hwnd: HWND, text: String) {
        if let Ok(mut t) = TEXT.lock() {
            *t = text;
        }
        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let (width, height) = (360 * dpi / 96, 80 * dpi / 96);
        let mut area: RECT = std::mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut area as *mut RECT).cast(), 0);
        let x = area.left + (area.right - area.left - width) / 2;
        let y = area.bottom - height - 60 * dpi / 96;
        SetWindowPos(hwnd, HWND_TOPMOST, x, y, width, height, SWP_NOACTIVATE);
        ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        InvalidateRect(hwnd, std::ptr::null(), 1);
        SetTimer(hwnd, TIMER, DURATION, None);
    }

    unsafe fn paint(hwnd: HWND) {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let dc = BeginPaint(hwnd, &mut ps);
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut client);
        let background = CreateSolidBrush(0x0028_1e1e); // 0x00BBGGRR
        FillRect(dc, &client, background);
        DeleteObject(background);

        let dpi = GetDpiForWindow(hwnd).max(96) as i32;
        let face = wide("Segoe UI");
        let font = CreateFontW(
            -18 * dpi / 96,
            0,
            0,
            0,
            FW_SEMIBOLD as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            face.as_ptr(),
        );
        let old = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, 0x00f3_ecec);
        let text = TEXT.lock().map(|t| wide(&t)).unwrap_or_else(|_| wide(""));
        let length = text.len() as i32 - 1;
        // Measure first: DrawText only centers vertically a single line.
        let mut size = client;
        DrawTextW(dc, text.as_ptr(), length, &mut size, DT_CENTER | DT_WORDBREAK | DT_CALCRECT);
        let mut at = client;
        at.top = (client.bottom - (size.bottom - size.top)) / 2;
        DrawTextW(dc, text.as_ptr(), length, &mut at, DT_CENTER | DT_WORDBREAK);
        SelectObject(dc, old);
        DeleteObject(font);
        EndPaint(hwnd, &ps);
    }

    unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        match msg {
            WM_PAINT => {
                paint(hwnd);
                0
            }
            WM_TIMER => {
                KillTimer(hwnd, TIMER);
                ShowWindow(hwnd, SW_HIDE);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}
