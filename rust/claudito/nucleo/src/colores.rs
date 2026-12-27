//! El color de su cuerpo.
use comun::tema::Color;

pub const NOMBRES: [&str; 5] = ["coral", "kanagawa", "mint", "midnight", "accent"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piel { pub frente: Color, pub lado: Color, pub arriba: Color, pub abajo: Color }

const fn piel(f: u32, l: u32, a: u32, b: u32) -> Piel {
    Piel { frente: Color::hex(f), lado: Color::hex(l), arriba: Color::hex(a), abajo: Color::hex(b) }
}
pub const CORAL: Piel = piel(0xEE7E55, 0xC2582F, 0xF7A07B, 0xD96A41);

/// `enfasis`: el color de Windows, para «accent», con las sombras del coral.
pub fn de(nombre: &str, enfasis: Color) -> Piel {
    match nombre {
        "kanagawa" => piel(0x7E9CD8, 0x4E5F94, 0xA9BEEA, 0x6580BC),
        "mint" => piel(0x5FC39E, 0x378A6C, 0x92DDC0, 0x4AA886),
        "midnight" => piel(0x5D6290, 0x393C5E, 0x8489B8, 0x4B4F78),
        "accent" => Piel { frente: enfasis, lado: enfasis.mezcla(Color::hex(0), 0.28), arriba: enfasis.mezcla(Color::hex(0xFFFFFF), 0.32), abajo: enfasis.mezcla(Color::hex(0), 0.12) },
        _ => CORAL,
    }
}
