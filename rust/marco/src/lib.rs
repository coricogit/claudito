//! Lo que comparten las ventanas de las apps: el panel que sale de la bandeja y, en `ui/base.slint`, sus piezas.
use comun::{tema, ventana as win};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::{PhysicalPosition, PhysicalSize, Timer, TimerMode, Window};
use std::{cell::Cell, ptr::null_mut, rc::Rc, time::Duration, time::Instant};
use windows_sys::Win32::{Foundation::HWND, UI::HiDpi::GetDpiForWindow, UI::WindowsAndMessaging::*};

pub mod menu;
#[cfg(feature = "muestra")]
pub mod muestra;

/// Una ventana que se crea la primera vez que hace falta.
pub type Propio<T> = std::cell::OnceCell<T>;

const HUECO: f32 = 12.0;
const SIN_MAS: u32 = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE;

pub fn asa(w: &Window) -> Option<HWND> {
    match w.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
        _ => None,
    }
}

pub fn vestir_panel(w: &Window, a: tema::Aspecto) {
    if let Some(h) = asa(w) {
        win::como_panel(h, tema::Color::hex(if a.apps_claras { 0xCFCFCF } else { 0x454545 }).para_windows());
        if a.omarchy.is_some() {
            win::recta(h);
        }
    }
}

pub fn de_tema(c: tema::Color) -> slint::Color {
    slint::Color::from_rgb_u8(c.0, c.1, c.2)
}

/// El énfasis, ajustado para que se lea.
pub fn enfasis(a: tema::Aspecto) -> tema::Color {
    if a.omarchy.is_some() { a.enfasis } else { a.enfasis.ajustado(a.apps_claras, tema::Color::hex(if a.apps_claras { 0xFFFFFF } else { 0x2B2B2B })) }
}

/// Le pone a una ventana los colores de `ui/base.slint`.
#[macro_export]
macro_rules! vestir {
    ($w:expr, $tema:ty, $a:expr) => {{
        let (a, t, c) = ($a, slint::ComponentHandle::global::<$tema>($w), $crate::de_tema);
        let e = $crate::enfasis(a);
        t.set_claro(a.apps_claras);
        t.set_movimiento(comun::ventana::con_movimiento());
        t.set_omarchy(a.omarchy.is_some());
        if let Some(o) = a.omarchy {
            t.set_suyo_fondo(c(o.fondo));
            t.set_suyo_texto(c(o.texto));
            t.set_suyo_tenue(c(o.tenue));
            t.set_acento(c(o.acento));
            t.set_suyo_bien(c(o.bien));
            t.set_suyo_ojo(c(o.ojo));
            t.set_suyo_mal(c(o.mal));
            // Lo puesto se distingue por ser más claro, no por el color.
            t.set_enfasis(c(o.texto));
            t.set_sobre_enfasis(c(o.fondo));
        } else {
            t.set_enfasis(c(e));
            t.set_sobre_enfasis(c(e.tinta(a.apps_claras)));
        }
        e
    }};
}

/// El panel sale junto al icono de la bandeja y se esconde al perder el foco.
#[derive(Default)]
pub struct Panel {
    punto: Cell<(i32, i32)>,
    cerrado: Cell<Option<Instant>>,
    foco: Timer,
}

impl Panel {
    /// ¿Hay que abrirlo? El clic que lo cerró al quitarle el foco no debe volver a abrirlo.
    pub fn toca_abrir(&self, w: &Window) -> bool {
        !w.is_visible() && self.cerrado.get().is_none_or(|c| c.elapsed() >= Duration::from_millis(300))
    }

    /// `preparar` se llama con la ventana ya creada y sin verse aún: la rellena y la mide.
    pub fn abrir(&self, w: &Window, preparar: impl FnOnce(), al_perder_el_foco: impl Fn() + 'static) {
        self.punto.set(win::raton());
        w.set_position(PhysicalPosition::new(-20000, -20000));
        if w.show().is_err() {
            return;
        }
        let Some(h) = asa(w) else { return };
        // El estilo «sin botón en la barra de tareas» solo vale al volver a enseñarla.
        unsafe { ShowWindow(h, SW_HIDE) };
        preparar();
        unsafe {
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
        }
        let (asa, tuvo) = (h as usize, Rc::new(Cell::new(false)));
        self.foco.start(TimerMode::Repeated, Duration::from_millis(80), move || {
            let suyo = asa == unsafe { GetForegroundWindow() } as usize;
            if !suyo && tuvo.get() {
                al_perder_el_foco();
            }
            tuvo.set(tuvo.get() || suyo);
        });
    }

    /// Le da su medida, sin pasar de la pantalla, y lo pone junto al icono.
    pub fn medir(&self, w: &Window, ancho: f32, alto: f32) {
        let Some(h) = asa(w).filter(|_| w.is_visible()) else { return };
        let p = self.punto.get();
        let (area, pantalla) = win::pantalla_de(p.0, p.1);
        // Primero a esa pantalla, que puede tener otra escala.
        unsafe { SetWindowPos(h, null_mut(), area.left, area.top, 0, 0, SIN_MAS) };
        let e = unsafe { GetDpiForWindow(h) } as f32 / 96.0;
        let hueco = (HUECO * e) as i32;
        let an = (ancho * e).round() as i32;
        let al = ((alto * e).ceil() as i32).min(area.bottom - area.top - 2 * hueco);
        w.set_size(PhysicalSize::new(an as u32, al as u32));
        let (x, y) = win::sitio_del_panel(p, an, al, hueco, area, pantalla);
        unsafe { SetWindowPos(h, null_mut(), x, y, 0, 0, SIN_MAS) };
    }

    /// true si estaba abierto.
    pub fn cerrar(&self, w: &Window) -> bool {
        self.foco.stop();
        let abierto = w.is_visible();
        if abierto {
            self.cerrado.set(Some(Instant::now()));
            let _ = w.hide();
        }
        abierto
    }
}
