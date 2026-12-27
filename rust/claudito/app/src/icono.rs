//! El Claudito pequeño (16 × 16): el del icono de la bandeja, los avisos y el panel.
use crate::{muneco::Lienzo, sprites};
use claudito_nucleo::colores::Piel;
use comun::{bandeja::LADO, tema::Color};

const TINTA: u32 = 0x1A1A1A;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Humor { Duerme, Feliz, Preocupado, Atento }

impl Humor {
    /// `apuro`: queda poco del plan.
    pub fn de(modo: &str, apuro: bool) -> Self {
        match modo {
            "sleep" => Self::Duerme,
            "waiting" | "oops" => Self::Preocupado,
            _ if apuro => Self::Preocupado,
            "idle" | "done" | "wake" => Self::Feliz,
            _ => Self::Atento,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cara { pub humor: Humor, pub gorro: String, pub traje: String, pub piel: Piel, pub llama: bool, pub parpadea: bool }

/// 16 × 16 puntos. Con gorro se apoya en el borde de abajo, para que quepan las tres filas de encima.
pub fn puntos(c: &Cara) -> Lienzo {
    let mut l = Lienzo::nuevo(16, 16);
    let y0 = if c.gorro.is_empty() { 1 } else { 3 };
    let mut px = |x: i32, y: i32, an: i32, al: i32, c: Color| l.px(x, y0 + y, an, al, c);
    let tinta = Color::hex(TINTA);
    let Piel { frente, lado, arriba, .. } = c.piel;
    px(1, 2, 1, 9, lado);
    px(2, 1, 13, 10, frente);
    px(3, 0, 11, 1, arriba);
    px(2, 1, 1, 1, arriba);
    for x in [3, 6, 9, 12] {
        px(x, 11, 1, 2, lado);
    }
    // La primera columna, en sombra como la del cuerpo.
    let sombra = |x: i32, k: Color| if x == 1 { k.mezcla(Color::hex(0), 0.23) } else { k };
    for (ropa, y, traje) in [(sprites::trajecito(&c.traje), 8, true), (sprites::gorrito(&c.gorro), -3, false)] {
        for (j, f) in (y..).zip(ropa.map_or(&[][..], |r| r.filas)) {
            for (i, b) in (0..).zip(f.bytes()) {
                if let Some(k) = ropa.and_then(|r| r.paleta.iter().find(|p| p.0 == b)) {
                    px(i, j, 1, 1, if traje { sombra(i, Color::hex(k.1)) } else { Color::hex(k.1) });
                }
            }
        }
    }
    for (x, primero) in [(4, true), (10, false)] {
        match c.humor {
            _ if c.parpadea || c.humor == Humor::Duerme => px(x, 5, 3, 1, tinta),
            Humor::Feliz => {
                px(x + 1, 4, 1, 1, tinta);
                px(x, 5, 1, 1, tinta);
                px(x + 2, 5, 1, 1, tinta);
            }
            Humor::Preocupado => {
                let fuera = if primero { x } else { x + 2 };
                px(fuera, 4, 1, 1, tinta);
                px(x + 1, 5, 1, 1, tinta);
                px(fuera, 6, 1, 1, tinta);
            }
            _ => px(x + 1, 4, 2, 2, tinta),
        }
    }
    if c.humor == Humor::Preocupado {
        px(14, 1, 1, 1, Color::hex(0x74C0FC));
        px(14, 2, 1, 2, Color::hex(0x1C7ED6));
    }
    if c.humor == Humor::Feliz {
        px(3, 7, 2, 1, Color::hex(0xF28B82));
        px(12, 7, 2, 1, Color::hex(0xF28B82));
    }
    if c.llama {
        // «!»: Claude Code te espera.
        l.px(13, 0, 3, 8, 0xE67700);
        l.px(14, 1, 1, 4, 0xFFF3BF);
        l.px(14, 6, 1, 1, 0xFFF3BF);
    }
    l
}

/// Para la bandeja y los avisos.
pub fn de_bandeja(c: &Cara) -> Vec<u8> {
    let l = puntos(c);
    let n = LADO / 16;
    (0..LADO * LADO).flat_map(|i| l.v[(i / LADO / n) * 16 + i % LADO / n]).collect()
}

/// La misma, para lo alto del menú y del panel.
pub fn grande(c: &Cara) -> slint::Image {
    slint::Image::from_rgba8_premultiplied(slint::SharedPixelBuffer::clone_from_slice(&de_bandeja(c), LADO as u32, LADO as u32))
}

pub fn imagen(l: &Lienzo) -> slint::Image {
    let mut b = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(l.ancho as u32, l.alto as u32);
    for (p, c) in b.make_mut_slice().iter_mut().zip(&l.v) {
        *p = slint::Rgba8Pixel::new(c[0], c[1], c[2], c[3]);
    }
    slint::Image::from_rgba8_premultiplied(b)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use claudito_nucleo::colores::CORAL;

    #[test]
    fn cada_humor_se_distingue() {
        let c = |humor, llama, gorro: &str| de_bandeja(&Cara { humor, gorro: gorro.into(), traje: gorro.into(), piel: CORAL, llama, parpadea: false });
        let v = [c(Humor::Duerme, false, ""), c(Humor::Feliz, false, ""), c(Humor::Preocupado, false, ""), c(Humor::Atento, false, ""), c(Humor::Preocupado, true, ""), c(Humor::Feliz, false, "winter")];
        for i in 0..v.len() {
            assert_eq!(v[i].len(), LADO * LADO * 4);
            assert!((0..i).all(|j| v[i] != v[j]));
        }
        assert_eq!(Humor::de("build", true), Humor::Preocupado);
        assert_eq!(Humor::de("sleep", true), Humor::Duerme);
    }
}
