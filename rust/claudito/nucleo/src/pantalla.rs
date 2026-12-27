//! ¿Tapa la pantalla de Claudito algo a pantalla completa (un vídeo, una presentación), o hay un juego delante en ella? Muchos van en una ventana sin borde.
#![allow(clippy::not_unsafe_ptr_arg_deref)] // un HWND no se lee: lo resuelve Windows
use comun::{juegos::es_juego, ventana::programa_de};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub type Caja = [i32; 4];

/// Las de Windows que ocupan la pantalla: el escritorio, Inicio, Alt+Tab, el bloqueo…
pub fn del_sistema(clase: &str) -> bool {
    matches!(clase, "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "Windows.UI.Core.CoreWindow" | "LockScreenBackstopFrame")
}

pub fn clase(h: HWND) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, b.as_mut_ptr(), 128) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}

pub fn a_caja(r: RECT) -> Caja {
    [r.left, r.top, r.right, r.bottom]
}

/// Lo que se le pregunta a Windows; en las pruebas, a unas ventanas de mentira.
pub trait Ventanas {
    fn delante(&self) -> isize;
    fn pantalla(&self, h: isize) -> isize;
    fn completa(&self, h: isize) -> bool;
    fn juego(&self, h: isize) -> bool;
}

pub struct DeWindows;

impl DeWindows {
    /// El programa de una ventana a la vista que no sea nuestra.
    fn ajena(h: HWND) -> Option<String> {
        (unsafe { IsWindowVisible(h) != 0 && IsIconic(h) == 0 }).then(|| programa_de(h))?
    }
}

impl Ventanas for DeWindows {
    fn delante(&self) -> isize {
        unsafe { GetForegroundWindow() as isize }
    }
    fn pantalla(&self, h: isize) -> isize {
        unsafe { MonitorFromWindow(h as HWND, MONITOR_DEFAULTTONEAREST) as isize }
    }
    fn completa(&self, h: isize) -> bool {
        let v = h as HWND;
        // Con barra de título solo está maximizada.
        if Self::ajena(v).is_none() || del_sistema(&clase(v)) || unsafe { GetWindowLongW(v, GWL_STYLE) } as u32 & WS_CAPTION == WS_CAPTION {
            return false;
        }
        let (mut r, mut m) = (RECT::default(), MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() });
        let bien = unsafe { GetWindowRect(v, &mut r) != 0 && GetMonitorInfoW(self.pantalla(h) as HMONITOR, &mut m) != 0 };
        let p = m.rcMonitor;
        bien && r.left <= p.left && r.top <= p.top && r.right >= p.right && r.bottom >= p.bottom
    }
    fn juego(&self, h: isize) -> bool {
        Self::ajena(h as HWND).is_some_and(|p| es_juego(&p))
    }
}

/// Recuerda la última que tapaba su pantalla: puedes estar usando otra.
#[derive(Default)]
pub struct Tapado(isize);

impl Tapado {
    pub fn mirar(&mut self, w: &impl Ventanas, claudito: isize, completas: bool, juegos: bool) -> bool {
        if !(completas || juegos) {
            return false;
        }
        let suya = w.pantalla(claudito);
        let tapa = |h| (completas && w.completa(h)) || (juegos && w.juego(h));
        let d = w.delante();
        if d != 0 && w.pantalla(d) == suya {
            self.0 = if tapa(d) { d } else { 0 };
        } else if self.0 != 0 && !(w.pantalla(self.0) == suya && tapa(self.0)) {
            self.0 = 0; // se cerró, se minimizó o se movió mientras tanto
        }
        self.0 != 0
    }
}
