//! Los iconos dibujados a mano en 16 × 16: primero los colores, uno por línea («r #ff4b5c»), y tras una línea en blanco las filas.
use std::collections::HashMap;

const N: usize = 16;

/// En RGBA y de `lado` píxeles, múltiplo de 16. `fuerza`: 1, tal cual; menos, tenue.
pub fn icono(dibujo: &str, lado: usize, fuerza: f32) -> Vec<u8> {
    let (colores, filas) = dibujo.trim().split_once("\n\n").unwrap_or_default();
    let paleta: HashMap<u8, [u8; 3]> = colores.lines().filter_map(|l| Some((*l.as_bytes().first()?, u32::from_str_radix(l.get(3..)?.trim(), 16).ok()?))).map(|(k, v)| (k, [(v >> 16) as u8, (v >> 8) as u8, v as u8])).collect();
    let filas: Vec<&[u8]> = filas.lines().map(str::as_bytes).collect();
    let k = (lado / N).max(1);
    (0..lado * lado).flat_map(|i| {
        let c = filas.get(i / lado / k).and_then(|f| f.get(i % lado / k)).and_then(|c| paleta.get(c));
        c.map_or([0; 4], |c| [c[0], c[1], c[2], (255.0 * fuerza).round() as u8])
    }).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_pixel_ocupa_su_cuadro() {
        let d = "a #ff0000\nb #0000ff\n\nab..............\n.a..............\n";
        let v = icono(d, 32, 0.5);
        let en = |x: usize, y: usize| &v[(y * 32 + x) * 4..][..4];
        assert_eq!((v.len(), en(1, 1), en(2, 0), en(0, 2), en(3, 3), en(31, 31)), (32 * 32 * 4, &[255, 0, 0, 128][..], &[0, 0, 255, 128][..], &[0; 4][..], &[255, 0, 0, 128][..], &[0; 4][..]));
    }
}
