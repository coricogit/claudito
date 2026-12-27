#![windows_subsystem = "windows"]
//! Claudito: el muñeco del escritorio que enseña lo que hace Claude Code, y su panel de uso. Lo que sabe está en claudito-nucleo.
mod app;
mod escena;
mod icono;
mod letrero;
#[cfg(feature = "muestra")]
mod muestra;
mod muneco;
mod sprites;
mod tecla;
mod textos;
mod trabajo;
mod ventana;
mod vista;
slint::include_modules!();

fn main() {
    #[cfg(feature = "muestra")]
    if let Some(c) = std::env::args().skip_while(|a| a != "--muestra").nth(1) {
        return muestra::hacer(std::path::Path::new(&c));
    }
    if std::env::args().any(|a| a == "--quit") {
        return app::cerrar_la_abierta();
    }
    app::correr();
}
