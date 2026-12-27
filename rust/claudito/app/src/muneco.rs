//! Claudito dibujado en una cuadrícula de 60 × 50 puntos: un bloque de color con un lado en sombra, ojos ^ ^ y patitas, con un gorro distinto para cada trabajo.
use crate::sprites::{self, Sprite};
use claudito_nucleo::colores::{Piel, CORAL};
use comun::tema::Color;
use std::f64::consts::{PI, TAU};

pub const ANCHO: i32 = 60;
pub const ALTO: i32 = 50;
/// En la cuadrícula, dónde acaban las patas y dónde se sienta.
pub const PIES: i32 = 45;
pub const ASIENTO: i32 = 42;
const TINTA: u32 = 0x1A1A1A;

pub fn gorro_de(modo: &str) -> &'static str {
    match modo {
        "thinking" => "beanie",
        "build" => "hardhat",
        "terminal" => "miner",
        "search" => "detective",
        "explore" => "explorer",
        "lead" => "captain",
        "plan" => "wizard",
        "create" => "beret",
        "done" => "party",
        "sleep" => "nightcap",
        _ => "",
    }
}

/// Todo lo que decide un fotograma.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub modo: String,
    /// El que lleva ahora puesto, y cuánto le falta para bajar.
    pub gorro: String,
    pub alza: f64,
    pub traje: String,
    pub piel: Piel,
    /// Lo gastado del plan: la pila de encima de la cabeza.
    pub limite: Option<f64>,
    pub cayendo: bool,
    pub sentado: bool,
    pub parpadea: bool,
    pub cuadro: u32,
}

impl Default for Pose {
    fn default() -> Self {
        Self { modo: "idle".into(), gorro: String::new(), alza: 0.0, traje: String::new(), piel: CORAL, limite: None, cayendo: false, sentado: false, parpadea: false, cuadro: 0 }
    }
}

/// Como Math.round de JavaScript.
fn r(x: f64) -> i32 {
    (x + 0.5).floor() as i32
}

/// Un lienzo de puntos RGBA ya multiplicados por su transparencia.
pub struct Lienzo { pub ancho: i32, pub alto: i32, pub v: Vec<[u8; 4]> }

impl Lienzo {
    pub fn nuevo(ancho: i32, alto: i32) -> Self {
        Self { ancho, alto, v: vec![[0; 4]; (ancho * alto) as usize] }
    }

    pub fn con(&mut self, x: i32, y: i32, an: i32, al: i32, c: Color, a: f64) {
        for y in y.max(0)..(y + al).min(self.alto) {
            for x in x.max(0)..(x + an).min(self.ancho) {
                let p = &mut self.v[(y * self.ancho + x) as usize];
                for (p, c) in p.iter_mut().zip([c.0, c.1, c.2, 255]) {
                    *p = (f64::from(c) * a + f64::from(*p) * (1.0 - a)).round() as u8;
                }
            }
        }
    }

    pub fn px(&mut self, x: i32, y: i32, an: i32, al: i32, c: impl Into<Tinte>) {
        self.con(x, y, an, al, c.into().0, 1.0);
    }

    pub fn filas(&mut self, paleta: &[(u8, u32)], filas: &[&str], x: i32, y: i32) {
        for (j, f) in filas.iter().enumerate() {
            for (i, b) in f.bytes().enumerate() {
                if let Some(c) = paleta.iter().find(|p| p.0 == b) {
                    self.px(x + i as i32, y + j as i32, 1, 1, c.1);
                }
            }
        }
    }

    pub fn sprite(&mut self, s: &Sprite, x: f64, y: f64) {
        self.filas(s.paleta, s.filas, r(x), r(y));
    }
}

/// Un color, como número o ya hecho.
pub struct Tinte(Color);
impl From<u32> for Tinte {
    fn from(c: u32) -> Self {
        Self(Color::hex(c))
    }
}
impl From<Color> for Tinte {
    fn from(c: Color) -> Self {
        Self(c)
    }
}

pub fn dibujar(q: &Pose) -> Lienzo {
    let mut l = Lienzo::nuevo(ANCHO, ALTO);
    let (f, m) = (q.cuadro as i32, &*q.modo);
    let ff = f64::from(f);
    let vaiven = |t: f64| (t % 2.0 - 1.0).abs();
    let es = |v: &[&str]| v.contains(&m);
    let compacta = m == "compact";
    let ocupado = es(&["build", "terminal", "search", "explore", "lead", "plan", "create", "work", "compact"]);

    // ---------- El movimiento ----------
    let aplasta = if compacta { vaiven(ff / 12.0) } else { 0.0 }; // con cuánta fuerza aprieta la caja
    let salto = match m {
        _ if q.cayendo || q.sentado || compacta => 0,
        "done" => r((ff * 0.45).sin().abs() * 7.0),
        "build" => [0, 1, 2, 1][(f % 4) as usize],
        _ if ocupado || m == "wake" => (f >> 1) % 2,
        _ => 0,
    };
    let corre = if m == "explore" { [0, 1, 0, -1][((f >> 1) % 4) as usize] } else { 0 };
    let (bx, by) = (18 + corre, 20 - salto);
    let (fx, fy) = (f64::from(bx), f64::from(by));

    // ---------- La sombra y las patas ----------
    let s = (24 - salto * 2).max(12);
    l.con(32 - s / 2 + corre, 46, s, 1, Color::hex(0), 0.22);
    l.con(34 - s / 2 + corre, 47, s - 4, 1, Color::hex(0), 0.12);
    for (i, x) in (0..).zip([bx + 4, bx + 9, bx + 15, bx + 20]) {
        let (sube, largo) = match () {
            () if q.cayendo => (0, 2 + i % 2),
            () if q.sentado => (0, 3 + (i + (f >> 2)) % 2), // las balancea
            () => (if m == "explore" { (i + (f >> 1)) % 2 } else { 0 }, if m == "done" && salto > 2 { 2 } else { 3 }),
        };
        l.px(x, by + 22 - sube, 2, largo, q.piel.lado);
    }

    // ---------- El cuerpo ----------
    let Piel { frente, lado, arriba, abajo } = q.piel;
    l.px(bx, by + 3, 2, 19, lado);
    l.px(bx + 1, by + 2, 1, 1, lado);
    l.px(bx + 2, by + 2, 24, 19, frente);
    l.px(bx + 3, by + 1, 22, 1, frente);
    l.px(bx + 4, by, 20, 1, arriba);
    l.px(bx + 3, by + 1, 1, 1, arriba);
    l.px(bx + 24, by + 1, 1, 1, arriba);
    l.px(bx + 3, by + 21, 22, 1, abajo);
    l.px(bx + 2, by + 20, 1, 1, abajo);
    l.px(bx + 25, by + 20, 1, 1, abajo);
    l.px(bx + 1, by + 21, 2, 1, lado);

    let traje = sprites::traje(&q.traje);
    if let Some(t) = traje {
        l.sprite(t, fx, fy + 14.0);
        for (y, fila) in (by + 14..).zip(t.filas) {
            for (x, _) in (bx..).zip(fila.bytes().take(2)).filter(|c| c.1 != b'.') {
                l.con(x, y, 1, 1, Color::hex(0), 0.22); // el lado izquierdo sigue en sombra
            }
        }
    }

    // ---------- Los brazos ----------
    let alto_caja = r(14.0 - aplasta * 6.0);
    let tapa = 44 - alto_caja;
    let agita = (f >> 1) % 2;
    let arriba_del_golpe = f % 4 < 2;
    let (izq, der) = match m {
        _ if q.cayendo => ((bx - 2, by + 1), (bx + 26, by + 1)),
        "done" => ((bx - 2, by + 2), (bx + 26, by + 2)),
        "sleep" => ((bx - 1, by + 15), (bx + 25, by + 15)),
        _ => (
            (bx - 2, by + if es(&["idle", "thinking"]) { 11 } else { 12 }),
            match m {
                "waiting" | "wake" => (bx + 26 + agita, by + 2 + agita * 2),
                "lead" => (bx + 26, by + 5),
                "build" => (bx + 26, by + if arriba_del_golpe { 6 } else { 10 }),
                "terminal" | "work" => (bx + 22, by + 17 + f % 2),
                "compact" => (bx + 27, tapa - 2),
                _ => (bx + 26, by + 12),
            },
        ),
    };
    l.px(izq.0, izq.1, 3, 3, abajo);
    l.px(der.0, der.1, 3, 3, abajo);
    if let Some(c) = traje.and_then(|t| t.manga) {
        l.px(izq.0 + 1, izq.1, 2, 3, c); // todo menos la mano
        l.px(der.0, der.1, 2, 3, c);
    }

    // ---------- La cara ----------
    let (mira, baja) = match m {
        "search" => (r((vaiven(ff / 12.0) - 0.5) * 4.0), 0),
        "thinking" => (1, -1),
        "terminal" | "work" => (2, 1),
        _ => (0, 0),
    };
    let aprieta = compacta && aplasta > 0.55;
    let y = by + 7 + baja;
    for (x, primero) in [(bx + 6 + mira, true), (bx + 17 + mira, false)] {
        if m == "sleep" || q.parpadea {
            l.px(x, y + 1, 5, 1, TINTA);
        } else if m == "oops" || aprieta {
            let fuera = if primero { x } else { x + 3 };
            l.px(fuera, y, 1, 1, TINTA);
            l.px(x + 1, y + 1, 2, 1, TINTA);
            l.px(fuera, y + 2, 1, 1, TINTA);
        } else if ocupado {
            l.px(x + 1, y, 3, 3, TINTA);
            l.px(x + 1, y, 1, 1, 0xFFFFFF);
        } else {
            l.px(x + 1, y, 3, 1, TINTA);
            l.px(x, y + 1, 1, 2, TINTA);
            l.px(x + 4, y + 1, 1, 2, TINTA);
        }
    }
    if es(&["done", "wake", "idle"]) {
        l.px(bx + 4, by + 12, 3, 1, 0xF28B82);
        l.px(bx + 21, by + 12, 3, 1, 0xF28B82);
    }
    if es(&["done", "wake"]) {
        l.px(bx + 13, by + 12, 2, 1, TINTA);
        l.px(bx + 12, by + 11, 1, 1, TINTA);
        l.px(bx + 15, by + 11, 1, 1, TINTA);
    }
    if m == "oops" || aprieta {
        l.px(bx + 12, by + 13, 1, 1, TINTA);
        l.px(bx + 13, by + 12, 2, 1, TINTA);
        l.px(bx + 15, by + 13, 1, 1, TINTA);
    }
    if q.cayendo {
        l.px(bx + 13, by + 12, 2, 2, TINTA); // «o»
    }

    // ---------- El gorro ----------
    if let Some(g) = sprites::gorro(&q.gorro) {
        let x = bx + 1 + i32::from(q.gorro == "beret");
        let y = by - g.filas.len() as i32 + 2 + r(q.alza);
        l.sprite(g, x.into(), y.into());
        if q.gorro == "beanie" {
            l.filas(sprites::PALETA_HELICE, &[sprites::HELICE[(f % 5) as usize]], x + 8, y - 1);
        }
        if q.gorro == "miner" && q.alza == 0.0 && f % 14 != 0 {
            for i in 1..=16 {
                let abre = i / 3;
                l.con(x + 16 + i, y + 4 - abre, 1, abre * 2 + 1, Color::hex(0xFFF3BF), 0.55 - f64::from(i) * 0.03);
            }
        }
    }

    // ---------- Lo que lleva ----------
    match m {
        "idle" | "thinking" => {
            l.sprite(&sprites::TAZA, fx - 10.0, fy + 9.0);
            for i in 0..3 {
                let t = (f + i * 5) % 15;
                l.con(bx - 8 + i * 2 + (t >> 2) % 2, r(fy + 7.0 - f64::from(t) / 2.0), 1, 1, Color::hex(0xE9D3B0), 1.0 - f64::from(t) / 15.0);
            }
        }
        "terminal" | "work" => {
            l.sprite(&sprites::PORTATIL, fx + 20.0, fy + 12.0);
            if f % 3 == 0 {
                l.px(bx + 24 + f * 7 % 9, by + 20, 1, 1, 0x8CE99A);
            }
        }
        "build" => {
            if arriba_del_golpe {
                l.sprite(&sprites::MARTILLO_ARRIBA, fx + 27.0, fy - 5.0);
            } else {
                l.sprite(&sprites::MARTILLO_ABAJO, fx + 27.0, fy + 6.0);
            }
            if f % 4 == 2 {
                for (x, y) in [(37, 4), (38, 8), (36, 12)] {
                    l.px(bx + x, by + y, 1, 1, 0xFFD43B);
                }
            }
        }
        "search" => l.sprite(&sprites::LUPA, fx + 26.0 + f64::from(r((vaiven(ff / 12.0) - 0.5) * 4.0)), fy + 2.0),
        "create" => {
            l.sprite(&sprites::PINCEL, fx + 28.0, f64::from(by + 1 + agita));
            for (i, c) in (0..).zip([0xFA5252, 0xFCC419, 0x40C057, 0x4C6EF5]) {
                l.px(bx + 31 + (i * 3 + f) % 6, by + 9 + i, 1, 1, c);
            }
        }
        "lead" => {
            l.px(bx + 28, by - 3, 1, 9, 0x495057);
            l.px(bx + 29, by - 3, 5 + agita, 3, 0xE03131);
        }
        "waiting" => l.sprite(&sprites::LLAMADA, fx + 27.0, f64::from(by - 12 + (f >> 2) % 2)),
        _ => {}
    }
    if m == "thinking" {
        for i in (0..3).filter(|i| (f >> 2) % 4 > *i) {
            l.px(bx + 28 + i * 3, by - 6, 2, 2, 0xADB5BD);
        }
    }
    if m == "oops" || (ocupado && q.limite.is_some_and(|x| x >= 80.0)) {
        l.sprite(&sprites::GOTA, fx + 25.0, fy + 1.0 + f64::from(f % 10) / 2.0);
    }
    if compacta {
        // Una caja de cartón con papeles que se salen, cada vez más aplastada.
        let x = bx + 30;
        l.px(x + 2, tapa - 2, 7, 2, 0xF8F9FA);
        l.px(x + 11, tapa - 1, 8, 1, 0xDEE2E6);
        l.px(x, tapa, 22, alto_caja, 0xC9A06A);
        l.px(x, tapa, 22, 2, 0xB08850);
        l.px(x, tapa, 2, alto_caja, 0xA67C45);
        l.px(x + 9, tapa, 4, alto_caja, 0xE2C08A);
        if aplasta > 0.6 {
            l.px(x - 2, tapa + 3, 1, 1, 0xADB5BD);
            l.px(x + 24, tapa + 2, 1, 1, 0xADB5BD);
        }
    }
    if let Some(p) = q.limite {
        // Ocho celdas: verdes, ámbar desde el 50 % y rojas desde el 80 %.
        let p = p.clamp(0.0, 100.0);
        let c = if p >= 100.0 && (f >> 2) % 2 == 1 { 0xFF8787 } else if p >= 80.0 { 0xFA5252 } else if p >= 50.0 { 0xFAB005 } else { 0x40C057 };
        l.px(17, 0, 26, 6, TINTA);
        l.px(43, 2, 2, 2, TINTA);
        l.px(18, 1, 24, 4, 0x343A40);
        for i in 0..r(p / 12.5) {
            l.px(18 + i * 3, 1, 2, 4, c);
        }
    }
    if m == "sleep" {
        for i in 0..3 {
            let t = f64::from((f + i * 10) % 30);
            l.sprite(&sprites::ZETA, fx + 27.0 + t / 4.0, fy - 2.0 - t / 2.0);
        }
    }
    if es(&["done", "plan"]) {
        for i in 0..6 {
            let a = f64::from(i) / 6.0 * TAU + ff * if m == "done" { 0.15 } else { 0.05 };
            if m == "done" || (f + i * 3) % 8 >= 3 {
                l.sprite(&sprites::ESTRELLA, 31.0 + a.cos() * 26.0, 30.0 + a.sin() * 16.0);
            }
        }
    }
    if m == "done" {
        for (i, c) in (0..10).zip([0xFA5252, 0xFCC419, 0x40C057, 0x4C6EF5, 0xBE4BDB].into_iter().cycle()) {
            let y = (ff * 1.5 + f64::from(i) * 9.0) % 46.0;
            l.px((i * 13 + (y / 6.0) as i32) % 58, r(y), 1, 1, c);
        }
    }
    l
}

/// El gorro nuevo cae y bota: del quitado del viejo a la última cabezada, según los milisegundos que lleva.
#[derive(Clone, Debug, Default)]
pub struct Gorro { pub puesto: String, nuevo: String, pub alza: f64, ms: f64, cambia: bool }

impl Gorro {
    const QUITAR: f64 = 150.0;
    const PONER: f64 = 500.0;

    pub fn de(g: &str) -> Self {
        Self { puesto: g.into(), nuevo: g.into(), ..Default::default() }
    }

    pub fn quiere(&mut self, g: &str) {
        if self.nuevo != g {
            g.clone_into(&mut self.nuevo);
            self.cambia = true;
            self.ms = if self.puesto.is_empty() { Self::QUITAR } else { 0.0 };
        }
    }

    pub fn cambiando(&self) -> bool {
        self.cambia
    }

    pub fn paso(&mut self, ms: f64) {
        if !self.cambia {
            return;
        }
        self.ms += ms;
        if self.ms < Self::QUITAR {
            self.alza = -22.0 * (self.ms / Self::QUITAR).powi(2);
            return;
        }
        self.puesto.clone_from(&self.nuevo);
        let t = ((self.ms - Self::QUITAR) / Self::PONER).min(1.0);
        self.alza = -22.0 * (1.0 - bota(t));
        self.cambia = t < 1.0;
    }
}

/// La curva OutBounce.
fn bota(t: f64) -> f64 {
    let c = |t: f64, s: f64| 7.5625 * t * t + s;
    match t * 2.75 {
        x if x < 1.0 => c(t, 0.0),
        x if x < 2.0 => c(t - 1.5 / 2.75, 0.75),
        x if x < 2.5 => c(t - 2.25 / 2.75, 0.9375),
        _ => c(t - 2.625 / 2.75, 0.984_375),
    }
}

/// La curva OutElastic, para el toque.
pub fn elastico(t: f64) -> f64 {
    if t <= 0.0 { 0.0 } else if t >= 1.0 { 1.0 } else { 2f64.powf(-10.0 * t) * ((t - 0.075) * 2.0 * PI / 0.3).sin() + 1.0 }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::Value;

    /// Contra los fotogramas del dibujo original: CLAUDITO_REF=<archivo> cargo test -- --ignored
    #[test]
    #[ignore = "pide el archivo con los fotogramas"]
    fn como_el_original() {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(std::env::var("CLAUDITO_REF").unwrap()).unwrap()).unwrap();
        let (mut mal, mut total) = (vec![], 0);
        for c in v.as_array().unwrap() {
            let t = |k: &str| c[k].as_str().unwrap().to_owned();
            let q = Pose {
                modo: t("modo"), gorro: t("gorro"), traje: t("traje"), alza: c["alza"].as_f64().unwrap(), limite: c["limite"].as_f64().filter(|x| *x >= 0.0), cayendo: c["cae"] == true, sentado: c["sienta"] == true,
                parpadea: c["ciego"] == true, cuadro: c["real"].as_u64().unwrap() as u32, ..Default::default()
            };
            let (l, px) = (dibujar(&q), t("px"));
            let lejos = l.v.iter().flatten().enumerate().filter(|(i, b)| u8::from_str_radix(&px[i * 2..i * 2 + 2], 16).unwrap().abs_diff(**b) > 2).count();
            total += 1;
            if lejos > 0 {
                mal.push(format!("{} {} {}: {lejos}", q.modo, q.cuadro, q.gorro));
            }
        }
        assert!(mal.is_empty(), "{} de {total}: {mal:#?}", mal.len());
    }

    #[test]
    fn el_gorro_cae_y_bota() {
        let mut g = Gorro::de("miner");
        g.quiere("hardhat");
        g.paso(100.0);
        assert!(g.puesto == "miner" && g.alza < 0.0);
        g.paso(100.0);
        assert!(g.puesto == "hardhat" && g.alza < -15.0);
        g.paso(500.0);
        assert!(!g.cambiando() && g.alza == 0.0);
        assert!((bota(1.0) - 1.0).abs() < 1e-9 && elastico(1.0) == 1.0);
    }

    #[test]
    fn todo_gorro_y_traje_existe() {
        use claudito_nucleo::{actividad::de_herramienta, temporada::{ESTACIONES, FIESTAS}};
        for e in ESTACIONES.iter().chain(&FIESTAS) {
            assert!(sprites::gorro(e).is_some() && sprites::gorrito(e).is_some() && sprites::trajecito(e).is_some());
            assert!(sprites::traje(e).unwrap().filas.iter().all(|f| f.len() == 26));
        }
        for m in ["thinking", "done", "sleep", "build", "terminal", "search", "explore", "lead", "plan", "create"] {
            assert!(sprites::gorro(gorro_de(m)).is_some() && (de_herramienta(m) || ["thinking", "done", "sleep"].contains(&m)));
        }
    }
}
