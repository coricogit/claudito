//! Los límites del plan: a qué ritmo van, cuándo se acaban y cuándo avisar.
use crate::redondo;
use serde_json::{json, Value};

/// Desde aquí Claudito pone cara de apuro.
pub const APURO: f64 = 80.0;
const HISTORIA: f64 = 6.0 * 3600.0;
const RITMO: f64 = 30.0 * 60.0; // el ritmo es el de la última media hora
const TRAMO_MINIMO: f64 = 5.0 * 60.0;
const MISMA_VENTANA: f64 = 120.0; // la hora del reinicio baila un poco
const ANTES: f64 = 45.0 * 60.0;
const AVISAR: f64 = 90.0;
const SEMANA: f64 = 7.0 * 86400.0;
const PUNTOS_DE_MAS: f64 = 10.0;
const SEMANA_MINIMA: f64 = 25.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limite { pub pct: f64, pub reinicio: Option<f64> }

/// (cuándo, porcentaje, reinicio).
pub type Muestra = (f64, f64, Option<f64>);

pub fn muestras_de(v: &Value) -> Vec<Muestra> {
    v.as_array().into_iter().flatten().filter_map(|s| s.as_array().filter(|a| a.len() == 3).and_then(|a| Some((a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64())))).collect()
}

pub fn muestras_a(v: &[Muestra]) -> Value {
    v.iter().map(|m| json!([m.0, m.1, m.2])).collect()
}

/// Con una más, sin las viejas ni las repetidas.
pub fn apuntar(v: &mut Vec<Muestra>, ahora: f64, l: Limite) {
    v.retain(|m| ahora - m.0 <= HISTORIA);
    if v.last().is_none_or(|m| m.1 != l.pct || ahora - m.0 >= 60.0) {
        v.push((ahora, l.pct, l.reinicio));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pronostico { pub en: f64, pub antes: bool, pub por_hora: f64 }

/// Cuándo llega al 100 % a este ritmo; None si no sube o hay poco con qué saberlo.
pub fn pronostico(v: &[Muestra], ahora: f64, l: Limite) -> Option<Pronostico> {
    let misma = |r: Option<f64>| match (r, l.reinicio) {
        (Some(a), Some(b)) => (a - b).abs() <= MISMA_VENTANA,
        (a, b) => a.is_none() && b.is_none(),
    };
    let (t0, p0, _) = *v.iter().find(|m| ahora - m.0 <= RITMO && misma(m.2))?;
    let tramo = ahora - t0;
    if l.pct >= 100.0 || tramo < TRAMO_MINIMO || l.pct <= p0 {
        return None;
    }
    let por_segundo = (l.pct - p0) / tramo;
    let en = ahora + (100.0 - l.pct) / por_segundo;
    Some(Pronostico { en, antes: l.reinicio.is_some_and(|r| en < r), por_hora: redondo(por_segundo * 3600.0, 1) })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ritmo { pub esperado: f64, pub adelanto: f64, pub por_dia: f64, pub dias: f64 }

/// Cómo va la semana frente a un gasto parejo hasta su reinicio.
pub fn ritmo(l: Limite, ahora: f64) -> Option<Ritmo> {
    let quedan = l.reinicio.map(|r| r - ahora).filter(|q| *q > 0.0)?.min(SEMANA);
    let esperado = 100.0 * (1.0 - quedan / SEMANA);
    let dias = quedan / 86400.0;
    Some(Ritmo { esperado: redondo(esperado, 1), adelanto: redondo(l.pct - esperado, 1), por_dia: redondo((100.0 - l.pct).max(0.0) / dias.max(1.0 / 24.0), 1), dias: redondo(dias, 2) })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aviso {
    /// El de 5 horas: `en` es cuándo se acaba, si es el ritmo lo que avisa y no el 90 %.
    Cinco { pct: f64, en: Option<f64>, reinicio: f64 },
    Semana { pct: f64, adelanto: f64, por_dia: f64, reinicio: f64 },
}

fn ya(avisado: f64, reinicio: f64) -> bool {
    (avisado - reinicio).abs() <= MISMA_VENTANA
}

/// Una vez por ventana: `avisado` es el reinicio de la última de la que se avisó.
pub fn aviso_de_cinco(v: &[Muestra], ahora: f64, l: Limite, avisado: f64) -> Option<Aviso> {
    let r = l.reinicio.filter(|r| l.pct < 100.0 && !ya(avisado, *r))?;
    let pronto = pronostico(v, ahora, l).filter(|p| p.antes && p.en - ahora <= ANTES);
    (pronto.is_some() || l.pct >= AVISAR).then_some(Aviso::Cinco { pct: l.pct, en: pronto.map(|p| p.en), reinicio: r })
}

pub fn aviso_de_semana(l: Limite, ahora: f64, avisado: f64) -> Option<Aviso> {
    let (p, r) = (ritmo(l, ahora)?, l.reinicio?);
    let toca = l.pct < 100.0 && l.pct >= SEMANA_MINIMA && p.adelanto >= PUNTOS_DE_MAS && !ya(avisado, r);
    toca.then_some(Aviso::Semana { pct: l.pct, adelanto: p.adelanto, por_dia: p.por_dia, reinicio: r })
}

/// Los dos límites como se saben ahora. El que ya se reinició cuenta como vacío.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Limites { pub cinco: Option<Limite>, pub semana: Option<Limite> }

impl Limites {
    pub fn a_dia(self, ahora: f64) -> Self {
        let f = |l: Option<Limite>| l.map(|l| if l.reinicio.is_some_and(|r| r <= ahora) { Limite::default() } else { l });
        Self { cinco: f(self.cinco), semana: f(self.semana) }
    }

    pub fn hay(&self) -> bool {
        self.cinco.is_some() || self.semana.is_some()
    }

    pub fn apurado(&self) -> bool {
        [self.cinco, self.semana].iter().flatten().any(|l| l.pct >= APURO)
    }

    /// El que está más cerca de acabarse.
    pub fn peor(&self) -> Option<Limite> {
        let clave = |l: &Limite| (l.pct, l.reinicio.unwrap_or(0.0));
        [self.cinco, self.semana].into_iter().flatten().reduce(|a, b| if clave(&b) > clave(&a) { b } else { a })
    }

    /// Una línea; `hora` escribe cuándo se reinician.
    pub fn texto(&self, hora: impl Fn(f64) -> String) -> String {
        [(self.cinco, "5 h"), (self.semana, "7 d")].into_iter().filter_map(|(l, n)| l.map(|l| {
            format!("{n} {:.0} %{}", l.pct, l.reinicio.map_or(String::new(), |r| format!(" ({})", hora(r))))
        })).collect::<Vec<_>>().join(" · ")
    }
}

/// Junta las líneas en `max` letras (de UTF-16, como las cuenta Windows) acortando la primera, para que las demás no se corten.
pub fn encajar(lineas: &[String], max: usize) -> String {
    let largo = |s: &str| s.encode_utf16().count();
    let resto: String = lineas.iter().skip(1).map(|l| format!("\n{l}")).collect();
    let sitio = max.saturating_sub(largo(&resto));
    let mut una = lineas.first().cloned().unwrap_or_default();
    if largo(&una) > sitio {
        while largo(&una) >= sitio.max(1) {
            una.pop();
        }
        una.push('…');
    }
    una + &resto
}
