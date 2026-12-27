//! Los ajustes, en el mismo sitio y con la misma forma que los de la versión de Python (QSettings): se conservan al pasar de una a otra.
use comun::registro;

/// CLAUDITO_PROFILE aparta los de una copia de prueba.
#[derive(Clone)]
pub struct Ajustes(String);

/// «Claudito», o «Claudito-<perfil>» en una copia de prueba.
pub fn nombre() -> String {
    std::env::var("CLAUDITO_PROFILE").ok().filter(|p| !p.is_empty()).map_or("Claudito".into(), |p| format!("Claudito-{p}"))
}

impl Default for Ajustes {
    fn default() -> Self {
        Self(format!(r"Software\corico\{}", nombre()))
    }
}

impl Ajustes {
    pub fn borrar(self) {
        registro::quitar_clave(&self.0);
    }

    pub fn texto(&self, k: &str) -> String {
        registro::texto(&self.0, k).unwrap_or_default()
    }

    pub fn si(&self, k: &str, defecto: bool) -> bool {
        match &*self.texto(k) {
            "true" | "1" => true,
            "" => registro::numero(&self.0, k).map_or(defecto, |n| n != 0),
            _ => false,
        }
    }

    pub fn entero(&self, k: &str) -> Option<i32> {
        registro::numero(&self.0, k).map(|n| n as i32).or_else(|| self.texto(k).parse().ok())
    }

    pub fn numero(&self, k: &str) -> f64 {
        self.texto(k).parse().unwrap_or(0.0)
    }

    pub fn poner(&self, k: &str, v: &str) {
        registro::poner_texto(&self.0, k, v);
    }

    pub fn poner_si(&self, k: &str, v: bool) {
        self.poner(k, if v { "true" } else { "false" });
    }

    pub fn poner_entero(&self, k: &str, v: i32) {
        registro::poner_numero(&self.0, k, v as u32);
    }
}
