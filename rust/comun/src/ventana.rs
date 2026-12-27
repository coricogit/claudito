//! Ayudas de Windows para las ventanas.
// Un HWND es un número que Windows comprueba, no memoria nuestra: si ya no existe, la llamada falla y ya está.
#![allow(clippy::not_unsafe_ptr_arg_deref)]
use std::{ffi::c_void, path::PathBuf, sync::OnceLock};
use windows_sys::Win32::{
    Foundation::*,
    Globalization::GetUserDefaultUILanguage,
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
    System::Threading::*,
    UI::WindowsAndMessaging::*,
};

pub fn ancho(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

pub fn en_espanol() -> bool {
    static ES: OnceLock<bool> = OnceLock::new();
    *ES.get_or_init(|| unsafe { GetUserDefaultUILanguage() } & 0x3FF == 0x0A)
}

pub fn signo_decimal() -> String {
    crate::registro::texto(r"Control Panel\International", "sDecimal").unwrap_or_else(|| ".".into())
}

/// La carpeta de datos locales del usuario.
/// La sesión de Windows en la que estamos.
pub fn sesion() -> u32 {
    let mut s = 0;
    unsafe {
        windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId(windows_sys::Win32::System::Threading::GetCurrentProcessId(), &mut s);
    }
    s
}

pub fn datos_locales() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default()
}

/// ¿Están encendidos los «Efectos de animación» de Windows?
pub fn con_movimiento() -> bool {
    let mut v = 1i32;
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut v).cast(), 0) };
    v != 0
}

fn atributo(h: HWND, cual: u32, v: i32) {
    unsafe { DwmSetWindowAttribute(h, cual, (&raw const v).cast::<c_void>(), 4) };
}

pub fn barra_oscura(h: HWND, oscura: bool) {
    atributo(h, 20, oscura.into()); // DWMWA_USE_IMMERSIVE_DARK_MODE
}

/// Un panel que sale de la bandeja: esquinas redondas y borde de Windows, sin botón en la barra de tareas.
pub fn como_panel(h: HWND, borde: u32) {
    unsafe {
        let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
        SetWindowLongPtrW(h, GWL_EXSTYLE, (ex | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize));
    }
    atributo(h, 33, 2); // DWMWA_WINDOW_CORNER_PREFERENCE, redondas
    atributo(h, 34, borde as i32); // DWMWA_BORDER_COLOR
}

/// Con las esquinas rectas y sin el borde de Windows: el suyo lo dibuja la ventana.
pub fn recta(h: HWND) {
    atributo(h, 33, 1);
    atributo(h, 34, -2); // DWMWA_COLOR_NONE
}

/// El color de la barra de título y de su texto. `None`, los de Windows.
pub fn color_del_titulo(h: HWND, c: Option<(u32, u32)>) {
    let (f, t) = c.map_or((-1, -1), |(f, t)| (f as i32, t as i32));
    atributo(h, 35, f); // DWMWA_CAPTION_COLOR
    atributo(h, 36, t);
}

/// El área de trabajo y la pantalla entera donde está un punto.
pub fn pantalla_de(x: i32, y: i32) -> (RECT, RECT) {
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST), &mut m) };
    (m.rcWork, m.rcMonitor)
}

/// Con la pantalla bloqueada Windows no lo dice: entonces, lejos de todo, y no en (0, 0), que está encima de una barra de arriba.
pub fn raton() -> (i32, i32) {
    let mut p = POINT::default();
    if unsafe { GetCursorPos(&mut p) } == 0 { (-30000, -30000) } else { (p.x, p.y) }
}

/// Dónde va un panel de la bandeja: centrado en el icono, encima de una barra de abajo (o debajo de una de arriba) y
/// sin salirse del área de trabajo.
pub fn sitio_del_panel(punto: (i32, i32), ancho: i32, alto: i32, hueco: i32, area: RECT, pantalla: RECT) -> (i32, i32) {
    let x = (punto.0 - ancho / 2).min(area.right - ancho - hueco).max(area.left + hueco);
    let y = if area.top > pantalla.top { area.top + hueco } else { area.bottom - alto - hueco };
    (x, y)
}

/// El programa de una ventana, o None si es de este mismo proceso.
pub fn programa_de(h: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        if h.is_null() || pid == std::process::id() {
            return None;
        }
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if p.is_null() {
            return Some(String::new());
        }
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let bien = QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n) != 0;
        CloseHandle(p);
        Some(if bien { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() })
    }
}

/// Hace `f` cada vez que otro proceso llama a ese nombre.
pub fn escuchar(nombre: &str, f: impl Fn() + Send + 'static) {
    let e = unsafe { CreateEventW(std::ptr::null(), 0, 0, ancho(nombre).as_ptr()) } as usize;
    std::thread::spawn(move || {
        while unsafe { WaitForSingleObject(e as HANDLE, INFINITE) } == WAIT_OBJECT_0 {
            f();
        }
    });
}

/// Llama a quien escuche ese nombre. Dice si había alguien.
pub fn llamar(nombre: &str) -> bool {
    unsafe {
        let e = OpenEventW(EVENT_MODIFY_STATE, 0, ancho(nombre).as_ptr());
        if e.is_null() {
            return false;
        }
        SetEvent(e);
        CloseHandle(e);
        true
    }
}

/// Espera hasta `ms` a que nadie tenga ese cerrojo.
pub fn libre(nombre: &str, ms: u32) -> bool {
    unsafe {
        let c = CreateMutexW(std::ptr::null(), 0, ancho(nombre).as_ptr());
        let r = WaitForSingleObject(c, ms);
        let bien = r == WAIT_OBJECT_0 || r == WAIT_ABANDONED;
        if bien {
            ReleaseMutex(c);
        }
        CloseHandle(c);
        bien
    }
}

/// Solo una copia abierta: la segunda llama a la primera para que se enseñe y se va.
pub struct Unica {
    cerrojo: HANDLE,
}

impl Unica {
    /// `espera` en milisegundos: tras una actualización la versión vieja aún se está cerrando.
    pub fn nueva(nombre: &str, llamada: &str, espera: u32, al_llamar: impl Fn() + Send + 'static) -> Option<Self> {
        unsafe {
            let cerrojo = CreateMutexW(std::ptr::null(), 0, ancho(nombre).as_ptr());
            let r = WaitForSingleObject(cerrojo, espera);
            if r != WAIT_OBJECT_0 && r != WAIT_ABANDONED {
                CloseHandle(cerrojo);
                llamar(llamada);
                return None;
            }
            escuchar(llamada, al_llamar);
            Some(Self { cerrojo })
        }
    }
}

impl Drop for Unica {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.cerrojo);
            CloseHandle(self.cerrojo);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_panel_no_se_sale() {
        let p = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let abajo = RECT { bottom: 1032, ..p };
        assert_eq!(sitio_del_panel((960, 1060), 440, 700, 12, abajo, p), (740, 320));
        assert_eq!(sitio_del_panel((1910, 1060), 440, 700, 12, abajo, p), (1468, 320));
        assert_eq!(sitio_del_panel((5, 1060), 440, 700, 12, abajo, p), (12, 320));
        assert_eq!(sitio_del_panel((960, 10), 440, 700, 12, RECT { top: 48, ..p }, p), (740, 60));
    }
}
