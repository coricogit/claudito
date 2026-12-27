//! El modo claro u oscuro y el color de énfasis de Windows, ajustado para que se lea.
use crate::registro;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);

const NEGRO: Color = Color(0, 0, 0);
const BLANCO: Color = Color(255, 255, 255);

impl Color {
    pub const fn hex(v: u32) -> Self {
        Self((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    /// 0x00BBGGRR, como lo pide Windows.
    pub fn para_windows(self) -> u32 {
        u32::from_le_bytes([self.0, self.1, self.2, 0])
    }

    fn luz(self) -> f64 {
        let c = |v: u8| {
            let s = f64::from(v) / 255.0;
            if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * c(self.0) + 0.7152 * c(self.1) + 0.0722 * c(self.2)
    }

    pub fn contraste(self, otro: Self) -> f64 {
        let (a, b) = (self.luz(), otro.luz());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    pub fn mezcla(self, otro: Self, t: f64) -> Self {
        let m = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * t).round_ties_even() as u8;
        Self(m(self.0, otro.0), m(self.1, otro.1), m(self.2, otro.2))
    }

    /// Más claro sobre oscuro y más oscuro sobre claro, hasta que se lea bien en las tarjetas.
    pub fn ajustado(self, clara: bool, tarjeta: Self) -> Self {
        let (hacia, falta) = if clara { (NEGRO, 4.5) } else { (BLANCO, 6.0) };
        (0..19)
            .map(|i| self.mezcla(hacia, f64::from(i) * 0.05))
            .find(|c| c.contraste(tarjeta) >= falta)
            .unwrap_or_else(|| self.mezcla(hacia, 0.9))
    }

    /// El texto encima del énfasis: blanco en claro y negro en oscuro, como Windows, salvo que no se lea.
    pub fn tinta(self, clara: bool) -> Self {
        let (una, otra) = if clara { (BLANCO, NEGRO) } else { (NEGRO, BLANCO) };
        let c = self.contraste(una);
        if c >= 3.0 || c >= self.contraste(otra) { una } else { otra }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aspecto {
    pub apps_claras: bool,
    pub barra_clara: bool,
    pub enfasis: Color,
    /// Con Windows Bar en Omarchy, sus colores.
    pub omarchy: Option<Omarchy>,
}

/// Los colores que lleva Windows Bar en Omarchy. Los deja escritos para que las demás apps vayan a juego.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Omarchy { pub fondo: Color, pub texto: Color, pub tenue: Color, pub acento: Color, pub bien: Color, pub ojo: Color, pub mal: Color }

// Aparte de `Software\corico`, que es donde Claudito guarda sus ajustes.
const CASA: &str = r"Software\CoricoAspecto";
const SUYO: &str = "Omarchy";

impl Omarchy {
    fn a_texto(self) -> String {
        [self.fondo, self.texto, self.tenue, self.acento, self.bien, self.ojo, self.mal].map(|c| format!("{:02x}{:02x}{:02x}", c.0, c.1, c.2)).join(" ")
    }

    fn de_texto(t: &str) -> Option<Self> {
        let v: Vec<Color> = t.split(' ').map(|c| u32::from_str_radix(c, 16).ok().filter(|_| c.len() == 6).map(Color::hex)).collect::<Option<_>>()?;
        let [fondo, texto, tenue, acento, bien, ojo, mal] = v[..] else { return None };
        Some(Self { fondo, texto, tenue, acento, bien, ojo, mal })
    }

    pub fn claro(self) -> bool {
        self.fondo.luz() > 0.4
    }
}

/// Lo de Windows o, con Windows Bar en Omarchy, lo suyo.
pub fn leer_con_barra() -> Aspecto {
    let a = leer();
    match registro::texto(CASA, SUYO).as_deref().and_then(Omarchy::de_texto) {
        Some(o) => Aspecto { apps_claras: o.claro(), enfasis: o.acento, omarchy: Some(o), ..a },
        None => a,
    }
}

/// De la barra a las demás: sus colores, o nada si no está en Omarchy.
pub fn publicar(o: Option<Omarchy>) {
    let nuevo = o.map(Omarchy::a_texto);
    if registro::texto(CASA, SUYO) == nuevo {
        return;
    }
    match nuevo {
        Some(t) => drop(registro::poner_texto(CASA, SUYO, &t)),
        None => registro::quitar(CASA, SUYO),
    }
    crate::bandeja::avisar_del_aspecto();
}

pub fn leer() -> Aspecto {
    const P: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    let [r, g, b, _] = registro::numero(r"Software\Microsoft\Windows\DWM", "AccentColor").unwrap_or(0xFFD4_7800).to_le_bytes();
    Aspecto {
        apps_claras: registro::numero(P, "AppsUseLightTheme") == Some(1),
        barra_clara: registro::numero(P, "SystemUsesLightTheme") == Some(1),
        enfasis: Color(r, g, b),
        omarchy: None,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_colores_de_la_barra_van_y_vuelven() {
        let t = "1a1b26 c0caf5 8a91b0 7aa2f7 9ece6a e0af68 f7768e";
        let o = Omarchy::de_texto(t).expect("siete colores");
        assert_eq!((o.a_texto().as_str(), o.fondo, o.claro()), (t, Color::hex(0x1A1B26), false));
        for malo in ["", "1a1b26", "zzzzzz c0caf5 8a91b0 7aa2f7 9ece6a e0af68 f7768e", "1a1b26 c0caf5 8a91b0 7aa2f7 9ece6a e0af68 f7768e 000000"] {
            assert_eq!(Omarchy::de_texto(malo), None, "{malo}");
        }
    }

    #[test]
    fn el_enfasis_se_lee_siempre() {
        for (clara, tarjeta, falta) in [(true, 0xFFFFFF, 4.5), (false, 0x2B2B2B, 6.0)] {
            for v in [0x0078D4, 0xFFFF00, 0x000000, 0xFFFFFF, 0xE81123, 0x107C10, 0x8764B8] {
                let c = Color::hex(v).ajustado(clara, Color::hex(tarjeta));
                assert!(c.contraste(Color::hex(tarjeta)) >= falta, "{v:06x} {clara}");
                assert!(c.contraste(c.tinta(clara)) >= 3.0, "{v:06x} {clara}");
            }
        }
        assert!((BLANCO.contraste(NEGRO) - 21.0).abs() < 0.01);
        assert_eq!(Color(1, 2, 3).para_windows(), 0x030201);
    }
}
