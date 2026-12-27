//! La ventana de Claudito: sin marco, transparente y sin robar el foco. Solo recibe el ratón donde hay algo dibujado.
use claudito_nucleo::pantalla::{a_caja, Caja};
use slint::{winit_030::WinitWindowAccessor, PhysicalPosition, PhysicalSize, Window};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*}};

const FUERA: i32 = -20000;
const MARCOS: u32 = WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

/// Que Windows no pinte nunca su barra de título encima, ni winit le devuelva ese estilo (como en la barra).
unsafe extern "system" fn sin_titulo(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _id: usize, _dato: usize) -> LRESULT {
    const TITULO: u32 = 0xAE; // WM_NCUAHDRAWCAPTION y WM_NCUAHDRAWFRAME, sin documentar
    const MARCO: u32 = 0xAF;
    unsafe {
        match m {
            WM_NCPAINT | TITULO | MARCO => 0,
            WM_NCACTIVATE => DefSubclassProc(h, m, wp, -1),
            WM_STYLECHANGING if wp as i32 == GWL_STYLE && lp != 0 => {
                let s = &mut *(lp as *mut STYLESTRUCT);
                s.styleNew = s.styleNew & !MARCOS | WS_POPUP;
                DefSubclassProc(h, m, wp, lp)
            }
            _ => DefSubclassProc(h, m, wp, lp),
        }
    }
}

/// La crea sin que se vea. Hay que esperarla: Windows la recibe en la siguiente vuelta del bucle.
pub async fn crear(w: &Window) -> Option<HWND> {
    w.set_position(PhysicalPosition::new(FUERA, FUERA));
    w.show().ok()?;
    w.winit_window().await.ok()?;
    let h = marco::asa(w)?;
    unsafe {
        ShowWindow(h, SW_HIDE);
        SetWindowSubclass(h, Some(sin_titulo), 1, 0);
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32 & !WS_EX_APPWINDOW | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        SetWindowLongW(h, GWL_EXSTYLE, ex as i32);
        SetWindowLongW(h, GWL_STYLE, (GetWindowLongW(h, GWL_STYLE) as u32 & !MARCOS | WS_POPUP) as i32);
    }
    Some(h)
}

pub fn poner(w: &Window, h: HWND, c: Caja) {
    let mut r = RECT::default();
    unsafe {
        GetWindowRect(h, &mut r);
        if a_caja(r) != c {
            SetWindowPos(h, null_mut(), c[0], c[1], c[2] - c[0], c[3] - c[1], SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
    let m = PhysicalSize::new((c[2] - c[0]) as u32, (c[3] - c[1]) as u32);
    if w.size() != m {
        w.set_size(m);
    }
}

pub fn ver(h: HWND, si: bool) {
    unsafe { ShowWindow(h, if si { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
}

pub fn encima(h: HWND, si: bool) {
    unsafe { SetWindowPos(h, if si { HWND_TOPMOST } else { HWND_NOTOPMOST }, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
}

/// Un mensaje de Windows, para cuando aún no hay icono en la bandeja.
pub fn decir(titulo: &str, texto: &str) {
    let (titulo, texto) = (comun::ventana::ancho(titulo), comun::ventana::ancho(texto));
    unsafe { MessageBoxW(null_mut(), texto.as_ptr(), titulo.as_ptr(), MB_ICONINFORMATION) };
}

/// Solo esos trozos de la ventana se ven y reciben el ratón.
pub fn recortar(h: HWND, trozos: &[Caja]) {
    unsafe {
        let toda = CreateRectRgn(0, 0, 0, 0);
        for c in trozos {
            let r = CreateRectRgn(c[0], c[1], c[2], c[3]);
            CombineRgn(toda, toda, r, RGN_OR);
            DeleteObject(r);
        }
        // Windows se queda con ella si la acepta.
        if SetWindowRgn(h, toda, 1) == 0 {
            DeleteObject(toda);
        }
    }
}

/// Una pantalla entera, sin la barra de tareas, y su escala.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pantalla { pub toda: Caja, pub area: Caja, pub escala: f64, pub principal: bool }

pub fn pantallas() -> Vec<Pantalla> {
    unsafe extern "system" fn una(m: HMONITOR, _: HDC, _: *mut RECT, lp: LPARAM) -> i32 {
        unsafe {
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let (mut x, mut y) = (96, 96);
            GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            if GetMonitorInfoW(m, &mut i) != 0 {
                (*(lp as *mut Vec<Pantalla>)).push(Pantalla { toda: a_caja(i.rcMonitor), area: a_caja(i.rcWork), escala: f64::from(x) / 96.0, principal: i.dwFlags & 1 != 0 });
            }
        }
        1
    }
    let mut v: Vec<Pantalla> = vec![];
    unsafe { EnumDisplayMonitors(null_mut(), std::ptr::null(), Some(una), &raw mut v as isize) };
    v.sort_by_key(|p| !p.principal);
    v
}

/// Los ajustes guardan los sitios como los da Qt, que usaba la versión de Python: desde la esquina de su pantalla, en puntos lógicos.
impl Pantalla {
    pub fn a_logico(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let f = |v: i32, o: i32| o + (f64::from(v - o) / self.escala).round() as i32;
        (f(x, self.toda[0]), f(y, self.toda[1]))
    }

    pub fn a_fisico(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let f = |v: i32, o: i32| o + (f64::from(v - o) * self.escala).round() as i32;
        (f(x, self.toda[0]), f(y, self.toda[1]))
    }

    pub fn tiene(&self, (x, y): (i32, i32)) -> bool {
        self.toda[0] <= x && x < self.toda[2] && self.toda[1] <= y && y < self.toda[3]
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta_entre_pantallas() {
        let p = Pantalla { toda: [2560, -200, 5120, 1240], area: [2560, -200, 5120, 1192], escala: 1.5, principal: false };
        assert_eq!(p.a_fisico((2660, -100)), (2710, -50));
        assert_eq!(p.a_logico((2710, -50)), (2660, -100));
        assert!(p.tiene((2560, 0)) && !p.tiene((5120, 0)));
    }
}
