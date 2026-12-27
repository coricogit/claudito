//! ¿Es un juego lo que hay delante?
use windows_sys::Win32::UI::{Shell::*, WindowsAndMessaging::GetForegroundWindow};

// Dónde viven los juegos. Sus lanzadores están ahí también y no son juegos.
const CARPETAS: [&str; 8] = [
    r"\steamapps\common\", r"\epic games\", r"\riot games\", r"\xboxgames\", r"\gog galaxy\games\",
    r"\ubisoft game launcher\games\", r"\ea games\", r"\minecraft",
];
const LANZADORES: [&str; 3] = [r"\epic games\launcher\", r"\riot games\riot client\", r"\minecraft launcher\"];

pub fn es_juego(ruta: &str) -> bool {
    let r = ruta.replace('/', "\\").to_lowercase();
    CARPETAS.iter().any(|c| r.contains(c)) && !LANZADORES.iter().any(|c| r.contains(c))
}

/// Un juego delante, a pantalla completa o en una ventana.
pub fn delante() -> bool {
    let mut s = 0;
    let completa = unsafe { SHQueryUserNotificationState(&mut s) } == 0 && s == QUNS_RUNNING_D3D_FULL_SCREEN;
    completa || crate::ventana::programa_de(unsafe { GetForegroundWindow() }).is_some_and(|p| es_juego(&p))
}
