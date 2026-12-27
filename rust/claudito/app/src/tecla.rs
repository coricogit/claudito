//! Win+Alt+C, desde cualquier sitio.
use std::{ptr::null_mut, sync::mpsc, thread};
use windows_sys::Win32::{System::Threading::GetCurrentThreadId, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

/// Al soltarla deja de escuchar.
pub struct Tecla(u32);

impl Tecla {
    /// None si la tiene otra app.
    pub fn nueva(al_pulsar: impl Fn() + Send + 'static) -> Option<Self> {
        let (di, oye) = mpsc::channel();
        thread::spawn(move || unsafe {
            let bien = RegisterHotKey(null_mut(), 1, MOD_WIN | MOD_ALT | MOD_NOREPEAT, u32::from(b'C')) != 0;
            let mut m = MSG::default();
            PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE); // que el hilo tenga ya su cola
            let _ = di.send(bien.then(|| GetCurrentThreadId()));
            while bien && GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                if m.message == WM_HOTKEY {
                    al_pulsar();
                }
            }
            if bien {
                UnregisterHotKey(null_mut(), 1);
            }
        });
        oye.recv().ok().flatten().map(Self)
    }
}

impl Drop for Tecla {
    fn drop(&mut self) {
        unsafe { PostThreadMessageW(self.0, WM_QUIT, 0, 0) };
    }
}
