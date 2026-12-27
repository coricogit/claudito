//! De lo que se sabe del uso a lo que enseña el panel.
use crate::{escena::a_color, icono, muneco::Lienzo, textos::*, trabajo::Uso, *};
use claudito_nucleo::{dia::Resumen, limites::*, uso::{Tokens, Totales, DIAS}};
use comun::{hora::{a_dias, local}, tema::{self, Color}};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

/// Con menos, los límites de la línea de estado son de ahora.
const RECIENTE: f64 = 120.0;
const RECIENTE_DE_ANTHROPIC: f64 = 900.0;

/// Lo que se calcula con los límites y las muestras.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Marcha { pub limites: Limites, pub pronostico: Option<Pronostico>, pub ritmo: Option<Ritmo> }

impl Marcha {
    pub fn nueva(l: Limites, muestras: &[Muestra], ahora: f64) -> Self {
        let limites = l.a_dia(ahora);
        Self { limites, pronostico: limites.cinco.and_then(|l| pronostico(muestras, ahora, l)).filter(|p| p.en > ahora), ritmo: limites.semana.and_then(|l| ritmo(l, ahora)) }
    }

    /// Se acaba antes de reiniciarse.
    pub fn se_acaba(&self) -> Option<Pronostico> {
        self.pronostico.filter(|p| p.antes)
    }

    fn semana_rapida(&self) -> bool {
        self.limites.semana.is_some_and(|l| l.pct >= 25.0) && self.ritmo.is_some_and(|r| r.adelanto >= 10.0)
    }

    pub fn apurada(&self) -> bool {
        self.limites.apurado() || self.se_acaba().is_some() || self.semana_rapida()
    }
}

/// Un anillo, o los dos juntos, dibujado a la medida de la pantalla.
struct Arco { radio: f64, grueso: f64, de: f64, vuelta: f64, tinta: Color, alfa: f64 }

/// `marca`: dónde estaría un ritmo parejo.
fn arcos(lado: u32, v: &[Arco], marca: Option<(f64, f64, f64, Color)>) -> slint::Image {
    let mut l = Lienzo::nuevo(lado as i32, lado as i32);
    let c = f64::from(lado) / 2.0;
    for y in 0..lado as i32 {
        for x in 0..lado as i32 {
            let (dx, dy) = (f64::from(x) + 0.5 - c, f64::from(y) + 0.5 - c);
            let d = dx.hypot(dy);
            // Desde arriba, en el sentido del reloj.
            let g = dx.atan2(-dy).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
            for a in v {
                let punta = |t: f64| {
                    let r = t * std::f64::consts::TAU;
                    (dx - a.radio * r.sin()).hypot(dy + a.radio * r.cos())
                };
                let dentro = a.vuelta >= 1.0 || (g - a.de).rem_euclid(1.0) <= a.vuelta;
                let lejos = if dentro { (d - a.radio).abs() } else { punta(a.de).min(punta(a.de + a.vuelta)) };
                let k = (a.grueso / 2.0 - lejos + 0.5).clamp(0.0, 1.0);
                if k > 0.0 {
                    l.con(x, y, 1, 1, a.tinta, k * a.alfa);
                }
            }
            if let Some((t, radio, grueso, tinta)) = marca {
                let r = t * std::f64::consts::TAU;
                let (largo, lado) = (dx * r.sin() - dy * r.cos(), (dx * r.cos() + dy * r.sin()).abs());
                let k = (grueso * 0.15 - lado + 0.5).clamp(0.0, 1.0) * (grueso * 0.9 - (largo - radio).abs() + 0.5).clamp(0.0, 1.0);
                if k > 0.0 {
                    l.con(x, y, 1, 1, tinta, k);
                }
            }
        }
    }
    icono::imagen(&l)
}

/// Los colores del panel.
#[derive(Clone, Copy)]
pub struct Tinta { pub enfasis: Color, pub texto: Color, pub mal: Color, pub ojo: Color, pub linea: Color }

impl Tinta {
    pub fn de(a: tema::Aspecto, enfasis: Color) -> Self {
        if let Some(o) = a.omarchy {
            return Self { enfasis: o.acento, texto: o.texto, mal: o.mal, ojo: o.ojo, linea: o.fondo.mezcla(o.texto, 0.2) };
        }
        let claro = a.apps_claras;
        let c = |a: u32, b: u32| Color::hex(if claro { a } else { b });
        Self { enfasis, texto: c(0x1B1B1B, 0xFFFFFF), mal: c(0xC42B1C, 0xFF99A4), ojo: c(0x9D5D00, 0xFCE100), linea: c(0xE5E5E5, 0x3A3A3A) }
    }
}

fn anillo(pct: f64, marca: Option<f64>, alarma: bool, escala: f32, t: &Tinta) -> slint::Image {
    let lado = (84.0 * escala).round() as u32;
    let s = f64::from(lado);
    let grueso = s * 0.1;
    let radio = s / 2.0 - grueso / 2.0 - s * 0.05;
    let uno = |vuelta, tinta| Arco { radio, grueso, de: 0.0, vuelta, tinta, alfa: 1.0 };
    let mut v = vec![uno(1.0, t.linea)];
    if pct > 0.0 {
        v.push(uno((pct / 100.0).clamp(0.01, 1.0), if alarma { t.mal } else { t.enfasis }));
    }
    arcos(lado, &v, marca.map(|m| ((m / 100.0).clamp(0.0, 1.0), radio, grueso, t.texto)))
}

/// Las cinco horas por fuera y la semana por dentro.
fn dos_anillos(m: &Marcha, escala: f32, t: &Tinta) -> slint::Image {
    let lado = (58.0 * escala).round() as u32;
    let s = f64::from(lado);
    let (g1, g2) = (s * 0.085, s * 0.065);
    let r1 = s / 2.0 - g1 / 2.0 - 1.0;
    let r2 = r1 - g1 - s * 0.05;
    let mut v = vec![];
    let malo = |l: Limite, si: bool| si || l.pct >= APURO;
    for (l, radio, grueso, tinta) in [
        (m.limites.cinco, r1, g1, m.limites.cinco.map(|l| if malo(l, m.se_acaba().is_some()) { t.mal } else { t.enfasis })),
        (m.limites.semana, r2, g2, m.limites.semana.map(|l| if malo(l, m.semana_rapida()) { t.ojo } else { t.texto })),
    ] {
        let uno = |vuelta: f64, tinta| Arco { radio, grueso, de: 0.625, vuelta: vuelta * 0.75, tinta, alfa: 1.0 };
        v.push(uno(1.0, t.linea));
        if let (Some(l), Some(c)) = (l, tinta) {
            v.push(uno((l.pct / 100.0).clamp(0.02, 1.0), c));
        }
    }
    arcos(lado, &v, None)
}

fn cuando_se_reinicia(l: Limite, ahora: f64) -> String {
    match l.reinicio.map(|r| r - ahora) {
        Some(q) if q > 0.0 && q < 86400.0 => con("uso.resetsIn", &[&dura(q, true)]),
        Some(q) if q > 0.0 => con("uso.resetsAt", &[&dia_y_hora(ahora + q)]),
        None if l.pct > 0.0 => String::new(),
        _ => t("uso.reset").into(),
    }
}

fn como_va(p: Pronostico, ahora: f64, clave: [&str; 2]) -> String {
    con(clave[usize::from(!p.antes)], &[&hora(p.en, ahora)])
}

fn puntos_de_ritmo(r: Ritmo, claves: [&str; 3]) -> String {
    let n = format!("{:.0}", r.adelanto.abs());
    if r.adelanto.abs() < 2.0 { t(claves[0]).into() } else { con(claves[if r.adelanto > 0.0 { 1 } else { 2 }], &[&n]) }
}

fn cupos(m: &Marcha, ahora: f64, escala: f32, tinta: &Tinta) -> Vec<Cupo> {
    let cinco = m.limites.cinco.map(|l| {
        let alarma = l.pct >= APURO || m.se_acaba().is_some();
        Cupo {
            nombre: t("uso.fiveHour").into(), tanto: tanto(Some(l.pct)).into(), anillo: anillo(l.pct, None, alarma, escala, tinta), lleno: (l.pct / 100.0) as f32, marca: -1.0, reinicio: cuando_se_reinicia(l, ahora).into(), alarma,
            breve: m.pronostico.map_or(String::new(), |p| con("uso.reaches", &[&hora(p.en, ahora)])).into(),
            linea: m.pronostico.map_or(String::new(), |p| como_va(p, ahora, ["uso.beforeShort", "uso.afterShort"])).into(),
            pista: m.pronostico.map_or(String::new(), |p| como_va(p, ahora, ["uso.forecastBefore", "uso.forecastAfter"])).into(),
        }
    });
    let semana = m.limites.semana.map(|l| {
        let alarma = l.pct >= APURO || m.semana_rapida();
        Cupo {
            nombre: t("uso.week").into(), tanto: tanto(Some(l.pct)).into(), anillo: anillo(l.pct, m.ritmo.map(|r| r.esperado), alarma, escala, tinta), lleno: (l.pct / 100.0) as f32, marca: m.ritmo.map_or(-1.0, |r| (r.esperado / 100.0) as f32), reinicio: cuando_se_reinicia(l, ahora).into(), alarma,
            breve: m.ritmo.map_or(String::new(), |r| puntos_de_ritmo(r, ["uso.evenShort", "uso.overShort", "uso.underShort"])).into(),
            linea: m.ritmo.map_or(String::new(), |r| puntos_de_ritmo(r, ["uso.evenShort", "uso.overShort", "uso.underShort"])).into(),
            pista: m.ritmo.map_or(String::new(), |r| format!("{} · {}. {}", con("uso.pacePerDay", &[&format!("{:.0}", r.por_dia)]), puntos_de_ritmo(r, ["uso.paceEven", "uso.paceOver", "uso.paceUnder"]), t("uso.paceMark"))).into(),
        }
    });
    [cinco, semana].into_iter().flatten().collect()
}

pub fn color_de(modo: &str) -> Color {
    Color::hex(match modo {
        "build" => 0xF08C00,
        "terminal" => 0x5C7CFA,
        "search" => 0x20C997,
        "explore" => 0x15AABF,
        "lead" => 0xBE4BDB,
        "plan" => 0x7950F2,
        "create" => 0xE64980,
        "thinking" => 0xADB5BD,
        _ => 0x868E96,
    })
}

fn tramos(r: &Resumen, ahora: f64) -> (Vec<Tramo>, f64, f64) {
    let de = r.tramos.iter().map(|x| x.de).reduce(f64::min).unwrap_or(ahora);
    let de = (de / 3600.0).floor() * 3600.0;
    let a = r.tramos.iter().map(|x| x.a).fold(ahora.max(de + 3600.0), f64::max);
    let v = r.tramos.iter().map(|x| {
        let quien = if x.proyecto.is_empty() { String::new() } else { format!(" · {}", x.proyecto) };
        Tramo { x: ((x.de - de) / (a - de)) as f32, ancho: ((x.a - x.de) / (a - de)) as f32, tinta: a_color(color_de(&x.modo)),
            pista: format!("{}{quien} · {}–{} ({})", t(&format!("uso.m_{}", x.modo)), hora(x.de, ahora), hora(x.a, ahora), dura(x.a - x.de, true)).into() }
    }).collect();
    (v, de, a)
}

fn dato(valor: String, nombre: &str) -> Dato {
    Dato { valor: valor.into(), nombre: nombre.into(), pista: "".into() }
}

fn del_periodo(t0: &Totales, i: usize) -> Vec<Dato> {
    let (k, sesiones) = t0.periodos[i.min(2)];
    let tk = |n: u64| tokens(n as f64);
    vec![dato(tk(k.salen), t("uso.output")), dato(tk(k.entran + k.a_cache), t("uso.input")), dato(tk(k.de_cache), t("uso.cacheRead")), dato(numero(k.mensajes as f64, 0), t("uso.messages")), dato(numero(sesiones as f64, 0), t("uso.sessions"))]
}

fn barras(t0: &Totales) -> (String, Vec<Barra>) {
    const N: usize = 14;
    let dias = &t0.dias[t0.dias.len().saturating_sub(N)..];
    let tope = dias.iter().map(|d| d.1.salen).max().unwrap_or(0).max(1) as f64;
    let se_sabe = |d: &str| t0.desde.is_empty() || d >= &*t0.desde;
    let cuantos = dias.iter().filter(|d| se_sabe(&d.0)).count();
    let titulo = if t0.desde.is_empty() || cuantos >= N { t("uso.perDay").into() } else { con("uso.gathering", &[&cuantos.to_string(), &N.to_string()]) };
    (titulo, dias.iter().map(|(d, k)| Barra {
        alto: (k.salen as f64 / tope) as f32, hay: se_sabe(d), vacia: k.salen == 0,
        pista: format!("{} · {}: {} · {}: {}", dia_corto(d), t("uso.output"), tokens(k.salen as f64), t("uso.messages"), k.mensajes).into(),
    }).collect())
}

fn partes(v: &[(String, Tokens)]) -> Vec<Parte> {
    let total = v.iter().map(|p| p.1.salen).sum::<u64>().max(1) as f64;
    v.iter().map(|(n, k)| Parte { nombre: n.trim_start_matches("claude-").into(), texto: tokens(k.salen as f64).into(), lleno: (k.salen as f64 / total) as f32 }).collect()
}

/// Los días en columnas por semanas, el lunes arriba; la primera puede empezar a medias.
fn calendario(v: &[(String, u64)]) -> (Vec<Dia>, i32) {
    let n = |f: &str, r: std::ops::Range<usize>| f.get(r).and_then(|x| x.parse().ok()).unwrap_or(1);
    let corre = v.first().map_or(0, |d| (a_dias(n(&d.0, 0..4), n(&d.0, 5..7), n(&d.0, 8..10)) + 3).rem_euclid(7) as i32);
    let tope = v.iter().map(|d| d.1).max().unwrap_or(0).max(1) as f64;
    let ultimo = v.len().saturating_sub(1);
    let dias: Vec<Dia> = (0..).zip(v).map(|(i, (f, k))| Dia {
        columna: (i + corre) / 7, fila: (i + corre) % 7, hoy: i as usize == ultimo,
        nivel: if *k == 0 { 0 } else { (1 + (3.0 * (*k as f64 / tope).sqrt()) as i32).min(4) },
        pista: con("uso.dayTip", &[&dia_corto(f), &tokens(*k as f64)]).into(),
    }).collect();
    let columnas = dias.last().map_or(1, |d| d.columna + 1);
    (dias, columnas)
}

fn logros(t0: &Totales) -> Vec<Logro> {
    t0.logros.iter().map(|l| {
        let falta = match l.id {
            _ if l.conseguido() => String::new(),
            "nightOwl" => String::new(),
            "marathon" => format!(" · {}", dura(l.valor, true)),
            "million" => format!(" · {}", tokens(l.valor)),
            _ => format!(" · {:.0}/{:.0}", l.valor.floor(), l.meta),
        };
        Logro { texto: format!("{}{falta}", t(&format!("uso.ach_{}", l.id))).into(), conseguido: l.conseguido(), pista: if l.id == "nightOwl" { t("uso.ach_nightOwlTip") } else { "" }.into() }
    }).collect()
}

pub fn tapar(correo: &str) -> String {
    let Some((quien, donde)) = correo.split_once('@') else { return if correo.is_empty() { "" } else { "•••" }.into() };
    format!("{}•••@{donde}", quien.chars().take(2).collect::<String>())
}

/// Lo que elige quien mira.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Elegido { pub periodo: usize, pub con_correo: bool }

fn modelo<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub fn preparar(w: &Panel) {
    let d = w.global::<Datos>();
    d.on_t(|k| t(&format!("uso.{k}")).into());
    d.set_version(concat!("Claudito ", env!("CARGO_PKG_VERSION"), " · Hecha con Slint (slint.dev)").into());
    d.set_version_corta(concat!("Claudito ", env!("CARGO_PKG_VERSION"), " · Hecha con Slint").into());
}

/// Con el aspecto de Windows, el énfasis es el color de su cuerpo.
pub fn vestir(w: &Panel, a: tema::Aspecto, piel: Color) -> Tinta {
    let a = if a.omarchy.is_some() { a } else { tema::Aspecto { enfasis: piel, ..a } };
    let enfasis = marco::vestir!(w, Tema, a);
    Tinta::de(a, enfasis)
}

pub fn pintar(w: &Panel, u: &Uso, m: &Marcha, hoy: &Resumen, elegido: Elegido, ahora: f64, tinta: &Tinta) {
    let (d, escala) = (w.global::<Datos>(), w.window().scale_factor());
    let plan: String = u.cuenta.plan.chars().take(30).collect();
    let mayuscula = plan.chars().next().map(|c| c.to_uppercase().chain(plan.chars().skip(1)).collect::<String>());
    d.set_plan(mayuscula.map_or("Claudito".into(), |p| con("uso.plan", &[&p])).into());
    d.set_cupos(modelo(cupos(m, ahora, escala, tinta)));
    d.set_anillos(dos_anillos(m, escala, tinta));
    d.set_anillos_tanto(tanto(m.limites.cinco.or(m.limites.semana).map(|l| l.pct)).into());
    d.set_apurado(m.apurada());
    let fresco = |c: f64| ahora - c < if u.leidos.de_anthropic { RECIENTE_DE_ANTHROPIC } else { RECIENTE };
    d.set_nota(u.leidos.cuando.filter(|c| m.limites.hay() && !fresco(*c)).map_or(String::new(), |c| con("uso.staleLimits", &[&dura(ahora - c, true)])).into());
    d.set_problema(u.problema.as_ref().map_or(String::new(), |p| {
        let que = Some(t(&format!("uso.problem_{}", p.que))).filter(|x| !x.is_empty()).unwrap_or(t("uso.problem_offline"));
        con("uso.limitsProblem", &[&dura(ahora - p.desde, true), que])
    }).into());

    let s = u.sesion.clone().filter(|s| s.cuando.is_some());
    d.set_hay_sesion(s.is_some());
    let s = s.unwrap_or_default();
    let corto = |x: &str, n: usize| x.chars().take(n).collect::<String>();
    d.set_viva(s.cuando.is_some_and(|c| ahora - c < RECIENTE));
    d.set_sesion(corto(if s.nombre.is_empty() { &s.proyecto } else { &s.nombre }, 80).into());
    let version = if s.version.is_empty() { String::new() } else { format!("v{}", s.version) };
    d.set_sesion_pie([&s.modelo, &s.proyecto, &version].iter().filter(|x| !x.is_empty()).map(|x| corto(x, 40)).collect::<Vec<_>>().join(" · ").into());
    d.set_contexto((s.contexto.unwrap_or(0.0) / 100.0) as f32);
    let n = |x: u64| numero(x as f64, 0);
    d.set_sesion_datos(modelo(vec![
        dato(tanto(s.contexto), &con("uso.context", &[&s.contexto_max.map_or("?".into(), tokens)])),
        Dato { pista: s.ms.map_or(String::new(), |_| con("uso.timeHint", &[&dura(s.ms_generando.unwrap_or(0.0) / 1000.0, true)])).into(), ..dato(s.ms.map_or("?".into(), |x| dura(x / 1000.0, true)), &format!("+{} / −{}", n(s.mas), n(s.menos))) },
        Dato { pista: t("uso.costHint").into(), ..dato(s.coste.map_or("?".into(), |x| format!("${}", numero(x, 2))), t("uso.cost")) },
    ]));
    d.set_correo(if elegido.con_correo { u.cuenta.correo.clone() } else { tapar(&u.cuenta.correo) }.into());
    d.set_hasta(u.cuenta.hasta.map_or(String::new(), |h| con("uso.loginUntil", &[&fecha_larga(h as f64 / 1000.0)])).into());

    d.set_hoy(if hoy.segundos > 0.0 { con("uso.dayTitle", &[&dura(hoy.segundos, true)]) } else { t("uso.dayNone").into() }.into());
    let (v, de, a) = tramos(hoy, ahora);
    d.set_de(local(de).hhmm().into());
    d.set_a(local(a).hhmm().into());
    d.set_tramos(modelo(v));
    let mut claves = hoy.totales.clone();
    claves.sort_by(|a, b| b.1.total_cmp(&a.1));
    d.set_claves(modelo(claves.iter().map(|(m, s)| Clave { tinta: a_color(color_de(m)), texto: format!("{} {}", t(&format!("uso.m_{m}")), dura(*s, true)).into() }).collect()));
    d.set_periodo(elegido.periodo as i32);
    d.set_uso(modelo(del_periodo(&u.totales, elegido.periodo)));
    let (titulo, v) = barras(&u.totales);
    d.set_barras_titulo(titulo.into());
    d.set_barras(modelo(v));
    d.set_proyectos(modelo(partes(&u.totales.proyectos)));
    d.set_modelos(modelo(partes(&u.totales.modelos)));
    let k = &u.totales;
    d.set_hay_actividad(k.dias.len() >= DIAS);
    d.set_racha(if k.racha > 0 { con("uso.streak", &[&k.racha.to_string()]) } else { t("uso.streakNone").into() }.into());
    d.set_mejor(if k.mejor > 0 { con("uso.bestStreak", &[&k.mejor.to_string()]).into() } else { SharedString::default() });
    let (v, columnas) = calendario(&k.calendario);
    d.set_columnas(columnas);
    d.set_calendario(modelo(v));
    d.set_logros(modelo(logros(k)));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_correo_se_tapa() {
        assert_eq!(["alguien@example.com", "a@b.c", "", "raro"].map(tapar), ["al•••@example.com", "a•••@b.c", "", "•••"]);
    }

    #[test]
    fn el_calendario_empieza_en_su_dia() {
        // El 15 de diciembre de 2026 es martes.
        let (v, n) = calendario(&[("2026-12-15".into(), 0), ("2026-12-16".into(), 25), ("2026-12-17".into(), 100)]);
        assert_eq!(v.iter().map(|d| (d.columna, d.fila, d.nivel, d.hoy)).collect::<Vec<_>>(), [(0, 1, 0, false), (0, 2, 2, false), (0, 3, 4, true)]);
        assert_eq!(n, 1);
    }

    #[test]
    fn se_apura_con_el_ritmo() {
        let l = |c: f64, s: f64| Limites { cinco: Some(Limite { pct: c, reinicio: Some(4000.0) }), semana: Some(Limite { pct: s, reinicio: Some(500_000.0) }) };
        assert!(!Marcha::nueva(l(10.0, 10.0), &[], 1000.0).apurada());
        assert!(Marcha::nueva(l(85.0, 10.0), &[], 1000.0).apurada());
        assert!(Marcha::nueva(l(10.0, 60.0), &[], 1000.0).apurada(), "la semana va muy por delante");
        assert!(!Marcha::nueva(l(85.0, 10.0), &[], 5000.0).apurada(), "ya se reinició");
    }
}
