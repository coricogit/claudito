//! Dónde cae Claudito al soltarlo: el borde de arriba de la ventana que tenga debajo, o la barra de tareas. Todo en puntos de la pantalla.
use crate::pantalla::{a_caja, clase, del_sistema, Caja};
use windows_sys::Win32::{Foundation::*, Graphics::{Dwm::*, Gdi::*}, UI::WindowsAndMessaging::*};

const MARGEN: i32 = 3; // un borde así de poco por encima de los pies aún está debajo
const ESTRECHA: i32 = 120; // en una más estrecha no se sienta nadie

pub type Ventanas = Vec<(isize, Caja)>;

fn dentro(r: Caja, x: i32, y: i32) -> bool {
    r[0] <= x && x < r[2] && r[1] <= y && y < r[3]
}

fn tapado(delante: &[(isize, Caja)], x: i32, y: i32) -> bool {
    delante.iter().any(|w| dentro(w.1, x, y))
}

/// Lo primero que hay bajo ese punto: la altura y la ventana, o `suelo`. `v` va de delante atrás; un borde tapado por otra no cuenta.
pub fn aterrizaje(v: &[(isize, Caja)], x: i32, pies: i32, suelo: i32) -> (i32, Option<isize>) {
    v.iter().enumerate().fold((suelo, None), |m, (i, (h, r))| {
        let vale = r[0] <= x && x < r[2] && r[1] >= pies - MARGEN && r[1] < m.0 && !tapado(&v[..i], x, r[1] + 1);
        if vale { (r[1], Some(*h)) } else { m }
    })
}

/// La ventana en la que está sentado, si sigue bajo él y nada tapa el sitio.
pub fn sigue(v: &[(isize, Caja)], h: isize, x: i32) -> Option<Caja> {
    let i = v.iter().position(|w| w.0 == h)?;
    let r = v[i].1;
    (r[0] <= x && x < r[2] && !tapado(&v[..i], x, r[1] + 1)).then_some(r)
}

/// Lo que se ve de ella, sin los bordes invisibles de Windows.
fn a_la_vista(h: HWND) -> Caja {
    let mut r = RECT::default();
    unsafe {
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut r).cast(), size_of::<RECT>() as u32) != 0 {
            GetWindowRect(h, &mut r);
        }
    }
    a_caja(r)
}

unsafe extern "system" fn una(h: HWND, lp: LPARAM) -> i32 {
    unsafe {
        let v = &mut *(lp as *mut Ventanas);
        let (mut pid, mut oculta) = (0, 0u32);
        if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
            return 1;
        }
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, (&raw mut oculta).cast(), 4);
        GetWindowThreadProcessId(h, &mut pid);
        let ex = GetWindowLongW(h, GWL_EXSTYLE) as u32;
        if oculta != 0 || pid == std::process::id() || ex & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 || GetWindowTextLengthW(h) == 0 || del_sistema(&clase(h)) {
            return 1;
        }
        let r = a_la_vista(h);
        if r[2] - r[0] >= ESTRECHA && r[3] > r[1] {
            v.push((h as isize, r));
        }
        1
    }
}

/// Las de las demás apps, de delante atrás.
pub fn ventanas() -> Ventanas {
    let mut v: Ventanas = vec![];
    unsafe { EnumWindows(Some(una), &raw mut v as isize) };
    v
}

/// Su pantalla, sin la barra de tareas.
pub fn area(h: isize) -> Option<Caja> {
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    (unsafe { GetMonitorInfoW(MonitorFromWindow(h as HWND, MONITOR_DEFAULTTONEAREST), &mut m) } != 0).then(|| a_caja(m.rcWork))
}

const G: f64 = 2600.0; // puntos lógicos por segundo, cada segundo
const BOTE: f64 = 0.3;
const BOTE_MINIMO: f64 = 260.0;

/// Una caída, en puntos lógicos.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Caida { pub y: f64, vel: f64, destino: f64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cae { Cayendo, Bota, Llega }

impl Caida {
    pub fn nueva(y: f64, destino: f64) -> Self {
        Self { y, vel: 0.0, destino }
    }

    pub fn paso(&mut self, dt: f64) -> Cae {
        self.vel += G * dt;
        self.y += self.vel * dt;
        if self.y < self.destino {
            return Cae::Cayendo;
        }
        self.y = self.destino;
        if self.vel <= BOTE_MINIMO {
            return Cae::Llega;
        }
        self.vel *= -BOTE;
        Cae::Bota
    }
}
