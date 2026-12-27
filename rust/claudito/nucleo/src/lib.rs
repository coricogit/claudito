//! Claudito sin ventanas: lo que hace Claude Code (los ganchos y sus archivos), el uso y los límites del plan, la ropa, la gravedad y la instalación.
//! Los archivos de %LOCALAPPDATA%\claudito son los mismos que los de la versión de Python: las dos se entienden, y otras apps los leen.
pub mod actividad;
pub mod ajustes;
pub mod colores;
pub mod dia;
pub mod diferencias;
pub mod foco;
pub mod gancho;
pub mod gravedad;
pub mod instalar;
pub mod limites;
pub mod linea;
pub mod pantalla;
pub mod plan;
pub mod renueva;
pub mod respuestas;
pub mod rutas;
pub mod sonidos;
pub mod temporada;
pub mod uso;

use serde_json::Value;

/// El número, o 0.
pub(crate) fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

/// El texto; vacío si no lo es.
pub(crate) fn txt(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// El texto, o el valor escrito si es otra cosa; vacío para null, false y 0.
pub(crate) fn como_texto(v: &Value) -> String {
    match v {
        Value::Null | Value::Bool(false) => String::new(),
        Value::String(s) => s.clone(),
        v if v.as_f64() == Some(0.0) => String::new(),
        v => v.to_string(),
    }
}

/// Redondea como Python: `round(x, n)`.
pub(crate) fn redondo(x: f64, n: usize) -> f64 {
    format!("{x:.n$}").parse().unwrap_or(x)
}
