//! El día de hoy con Claude, tramo a tramo: lo que Claudito va viendo, o lo que cuentan las conversaciones, que saben también lo de antes de abrirlo.
use crate::{gancho::modo_de, rutas, txt, uso::epoca};
use comun::hora;
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, fs, path::{Path, PathBuf}, time::SystemTime};

const HUECO: f64 = 20.0; // un hueco así de corto une dos tramos iguales
const TRAMOS: usize = 2000;
/// En las conversaciones, un silencio más largo que esto no es trabajo.
const SILENCIO: f64 = 300.0;

fn de_trabajo(m: &str) -> bool {
    crate::actividad::de_herramienta(m) || m == "thinking"
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tramo { pub de: f64, pub a: f64, pub modo: String, pub proyecto: String, pub sesion: String }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Diario { pub fecha: String, pub tramos: Vec<Tramo>, pub abiertas: HashSet<String> }

pub fn fecha(t: f64) -> String {
    let l = hora::local(t);
    format!("{:04}-{:02}-{:02}", l.ano, l.mes, l.dia)
}

/// Cuándo empezó el día de ese momento.
pub fn medianoche(t: f64) -> f64 {
    let t = t.floor();
    let l = hora::local(t);
    let m = t - f64::from(l.hora) * 3600.0 - f64::from(l.minuto) * 60.0 - f64::from(l.segundo);
    // El día del cambio de hora no cuadra a la primera.
    match hora::local(m) {
        x if x.dia != l.dia => m + 86400.0 - f64::from(x.hora) * 3600.0,
        x => m - f64::from(x.hora) * 3600.0,
    }
}

fn corto(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

impl Diario {
    pub fn de_json(v: &Value) -> Self {
        let tramos = v["spans"].as_array().into_iter().flatten().filter_map(|s| {
            let s = s.as_array().filter(|s| matches!(s.len(), 4 | 5))?;
            Some(Tramo { de: s[0].as_f64()?, a: s[1].as_f64()?, modo: s[2].as_str()?.into(), proyecto: txt(&s[3]).into(), sesion: s.get(4).map_or("", txt).into() })
        }).collect();
        // Lo que corría al cerrar Claudito ya acabó: ninguna abierta.
        Self { fecha: txt(&v["date"]).into(), tramos, abiertas: HashSet::new() }
    }

    pub fn a_json(&self) -> Value {
        let abiertas: serde_json::Map<String, Value> = self.abiertas.iter().map(|s| (s.clone(), true.into())).collect();
        json!({"date": self.fecha, "spans": self.tramos.iter().map(|t| json!([t.de, t.a, t.modo, t.proyecto, t.sesion])).collect::<Vec<_>>(), "open": abiertas})
    }

    fn uno(&mut self, ahora: f64, modo: &str, proyecto: &str, sesion: &str) {
        let sesion = corto(sesion, 64);
        let abierta = self.abiertas.contains(&sesion);
        if !de_trabajo(modo) {
            self.abiertas.remove(&sesion);
            return;
        }
        let ultimo = self.tramos.iter_mut().rfind(|t| t.sesion == sesion);
        let proyecto = corto(proyecto, 60);
        if let Some(u) = ultimo {
            let mismo = u.modo == modo && u.proyecto == proyecto;
            // Pensar entre dos herramientas sigue con el último gorro.
            if abierta && (modo == "thinking" || mismo) || mismo && ahora - u.a <= HUECO {
                u.a = ahora;
                self.abiertas.insert(sesion);
                return;
            }
            if abierta {
                u.a = ahora;
            }
        }
        self.tramos.push(Tramo { de: ahora, a: ahora, modo: modo.into(), proyecto, sesion: sesion.clone() });
        let sobran = self.tramos.len().saturating_sub(TRAMOS);
        self.tramos.drain(..sobran);
        self.abiertas.insert(sesion);
    }

    /// Todas las sesiones, cada una con su tramo; las que ya no están lo cierran. Cada día empieza uno nuevo.
    pub fn seguir<'a>(&mut self, ahora: f64, vistas: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>) {
        let hoy = fecha(ahora);
        if self.fecha != hoy {
            *self = Self { fecha: hoy, ..Default::default() };
        }
        let mut estan = HashSet::new();
        for (sesion, modo, proyecto) in vistas {
            self.uno(ahora, modo, proyecto, sesion);
            estan.insert(corto(sesion, 64));
        }
        self.abiertas.retain(|s| estan.contains(s));
    }
}

/// Lo de hoy para el panel. Lo de un modo se suma entre sesiones; `segundos` es de reloj, sin contar dos veces lo que va a la vez.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resumen { pub tramos: Vec<Tramo>, pub totales: Vec<(String, f64)>, pub segundos: f64 }

pub fn resumen(d: &Diario, ahora: f64) -> Resumen {
    if d.fecha != fecha(ahora) {
        return Resumen::default();
    }
    let mut r = Resumen::default();
    for t in d.tramos.iter().filter(|t| de_trabajo(&t.modo)) {
        let t = Tramo { a: t.a.max(t.de + 1.0), proyecto: corto(&t.proyecto, 60), ..t.clone() };
        match r.totales.iter_mut().find(|x| x.0 == t.modo) {
            Some(x) => x.1 += t.a - t.de,
            None => r.totales.push((t.modo.clone(), t.a - t.de)),
        }
        r.tramos.push(t);
    }
    r.totales.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut v: Vec<(f64, f64)> = r.tramos.iter().map(|t| (t.de, t.a)).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut fin = f64::MIN;
    for (de, a) in v {
        r.segundos += (a - de.max(fin)).max(0.0);
        fin = fin.max(a);
    }
    r
}

/// Un mensaje de una conversación: cuándo, si es tuyo, el modo de la herramienta que usa, su sesión y su proyecto.
#[derive(Clone, Debug, PartialEq)]
pub struct Mensaje { pub ts: f64, pub tuyo: bool, pub modo: &'static str, pub sesion: String, pub proyecto: String }

pub fn mensajes(texto: &str, mut proyecto_de: impl FnMut(&str) -> String) -> Vec<Mensaje> {
    texto.lines().filter(|l| l.contains("\"timestamp\"") && (l.contains("\"assistant\"") || l.contains("\"user\""))).filter_map(|l| {
        let v: Value = serde_json::from_str(l).ok()?;
        let suyo = v["type"] == "assistant";
        if !(suyo || v["type"] == "user") || v["isSidechain"] == true {
            return None;
        }
        let ts = epoca(txt(&v["timestamp"]))?;
        let trozos = v["message"]["content"].as_array().map_or(&[][..], Vec::as_slice);
        let modo = trozos.iter().find(|b| suyo && b["type"] == "tool_use").map_or("thinking", |b| match modo_de(txt(&b["name"])) {
            "waiting" => "work",
            m => m,
        });
        Some(Mensaje { ts, tuyo: !suyo && !trozos.iter().any(|b| b["type"] == "tool_result"), modo, sesion: corto(txt(&v["sessionId"]), 64), proyecto: corto(&proyecto_de(txt(&v["cwd"])), 60) })
    }).collect()
}

/// De un mensaje al siguiente cuenta como trabajo, con lo que hacía el primero, salvo que el siguiente sea tuyo (Claude te esperaba) o tarde demasiado.
pub fn tramos_de(mensajes: &[&Mensaje], de: f64, a: f64) -> Vec<Tramo> {
    let mut m = mensajes.to_vec();
    m.sort_by(|x, y| x.ts.total_cmp(&y.ts));
    let mut v: Vec<Tramo> = vec![];
    for p in m.windows(2) {
        let (x, y) = (p[0], p[1]);
        if y.sesion != x.sesion || y.tuyo || y.ts - x.ts > SILENCIO || y.ts <= de || x.ts >= a {
            continue;
        }
        let (d, h) = (x.ts.max(de), y.ts.min(a));
        match v.last_mut() {
            Some(u) if u.modo == x.modo && u.proyecto == x.proyecto && d - u.a <= 1.0 => u.a = h,
            _ => v.push(Tramo { de: d, a: h, modo: x.modo.into(), proyecto: x.proyecto.clone(), sesion: x.sesion.clone() }),
        }
    }
    v
}

/// Las conversaciones ya leídas: solo se vuelve a leer la que crece.
#[derive(Default)]
pub struct Conversaciones(HashMap<PathBuf, (u64, SystemTime, Vec<Mensaje>)>);

impl Conversaciones {
    pub fn hoy(&mut self, rutas: &[PathBuf], ahora: f64, mut proyecto_de: impl FnMut(&str) -> String) -> Diario {
        let de = medianoche(ahora);
        let mut tramos = vec![];
        let mut usadas = HashSet::new();
        for r in rutas {
            let Ok(m) = fs::metadata(r) else { continue };
            let Ok(cuando) = m.modified() else { continue };
            if cuando.duration_since(SystemTime::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) < de {
                continue;
            }
            if self.0.get(r).is_none_or(|g| (g.0, g.1) != (m.len(), cuando)) {
                let Ok(b) = fs::read(r) else { continue };
                self.0.insert(r.clone(), (m.len(), cuando, mensajes(&String::from_utf8_lossy(&b), &mut proyecto_de)));
            }
            usadas.insert(r.clone());
            let mut por: HashMap<&str, Vec<&Mensaje>> = HashMap::new();
            for m in &self.0[r].2 {
                por.entry(&m.sesion).or_default().push(m);
            }
            tramos.extend(por.values().flat_map(|m| tramos_de(m, de, ahora)));
        }
        self.0.retain(|r, _| usadas.contains(r));
        tramos.sort_by(|a, b| a.de.total_cmp(&b.de).then(a.a.total_cmp(&b.a)));
        tramos.drain(..tramos.len().saturating_sub(TRAMOS));
        Diario { fecha: fecha(ahora), tramos, abiertas: HashSet::new() }
    }
}

/// Todas las conversaciones: ~/.claude/projects/**/*.jsonl.
pub fn conversaciones() -> Vec<PathBuf> {
    fn dentro(d: &Path, v: &mut Vec<PathBuf>) {
        for f in fs::read_dir(d).into_iter().flatten().flatten() {
            let r = f.path();
            match f.file_type() {
                Ok(t) if t.is_dir() => dentro(&r, v),
                Ok(_) if r.extension().is_some_and(|e| e == "jsonl") => v.push(r),
                _ => {}
            }
        }
    }
    let mut v = vec![];
    dentro(&rutas::de_claude().join("projects"), &mut v);
    v.sort();
    v
}
