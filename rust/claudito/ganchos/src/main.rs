//! Lo que Claude Code llama a cada paso: `claudito-cc claudito-hook | claudito-statusline | claudito-answer`. Aparte de la app, que es mucho más grande, y de
//! consola, porque la línea de estado y la respuesta a un permiso se leen de lo que escribe. Nunca falla: siempre acaba con 0.
//! `--install`, `--uninstall`… son para el instalador.
use claudito_nucleo::{gancho, instalar, linea, respuestas};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map_or("", String::as_str) {
        "claudito-hook" => gancho::correr(),
        "claudito-statusline" => linea::correr(),
        "claudito-answer" => respuestas::correr(),
        _ => std::process::exit(instalar::correr(&a)),
    }
}
