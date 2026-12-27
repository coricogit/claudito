//! Dos sonidos de 8 bits, hechos aquí.
use crate::actividad::Que;
use std::sync::OnceLock;
use windows_sys::Win32::Media::Audio::*;

const POR_SEGUNDO: u32 = 22050;
const VOLUMEN: f64 = 0.22;
/// (frecuencia, o 0 para callar; segundos).
const ACABA: [(f64, f64); 4] = [(784.0, 0.07), (988.0, 0.07), (1175.0, 0.07), (1568.0, 0.16)]; // sol, si, re, sol: ¡tachán!
const ESPERA: [(f64, f64); 5] = [(1319.0, 0.09), (0.0, 0.06), (1319.0, 0.09), (0.0, 0.06), (1760.0, 0.14)]; // ¡eh!

/// Una onda cuadrada por nota, que entra y sale suave para que no chasque.
pub fn wav(q: Que) -> Vec<u8> {
    let notas: &[_] = if q == Que::Acaba { &ACABA } else { &ESPERA };
    let mut d = vec![];
    for &(f, s) in notas {
        let n = (f64::from(POR_SEGUNDO) * s) as usize;
        let borde = (n / 4).min((f64::from(POR_SEGUNDO) * 0.012) as usize).max(1) as f64;
        for i in 0..n {
            let onda = if f == 0.0 { 0.0 } else if (std::f64::consts::TAU * f * i as f64 / f64::from(POR_SEGUNDO)).sin() >= 0.0 { 1.0 } else { -1.0 };
            let v = onda * (i as f64 / borde).min((n - i) as f64 / borde).min(1.0);
            d.extend(((v * VOLUMEN * 32767.0) as i16).to_le_bytes());
        }
    }
    let n = d.len() as u32;
    let mut w = b"RIFF".to_vec();
    w.extend((36 + n).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1u16, 1].map(u16::to_le_bytes).concat());
    w.extend([POR_SEGUNDO, POR_SEGUNDO * 2].map(u32::to_le_bytes).concat());
    w.extend([2u16, 16].map(u16::to_le_bytes).concat());
    w.extend(b"data");
    w.extend(n.to_le_bytes());
    w.extend(d);
    w
}

pub fn sonar(q: Que) {
    static S: [OnceLock<Vec<u8>>; 2] = [OnceLock::new(), OnceLock::new()];
    // Windows lo lee mientras suena: no puede moverse.
    let w = S[q as usize].get_or_init(|| wav(q));
    unsafe { PlaySoundW(w.as_ptr().cast(), std::ptr::null_mut(), SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
}
