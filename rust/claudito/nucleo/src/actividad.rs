//! Qué tiene que enseñar Claudito, con lo que hay en el disco: state.json, que escribe el gancho, y sessions\<pid>.json, donde Claude Code dice si cada sesión
//! trabaja, espera o descansa. Al contestar un permiso, pulsar Esc o cerrar la terminal no salta ningún gancho, y esos archivos son lo único que lo cuenta. Son
//! internos de Claude Code y pueden cambiar o desaparecer: todo funciona también sin ellos.
use crate::{como_texto, gancho::VIDA_DE_AGENTE, num, rutas, txt};
use serde_json::{json, Map, Value};
use std::{cmp::Ordering, collections::HashMap, fs, path::{Path, PathBuf}};
use windows_sys::Win32::{Foundation::*, System::Threading::*};

const LISTO: f64 = 6.0;
const DESPIERTA: f64 = 3.0;
const UY: f64 = 3.0;
const QUIETO: f64 = 600.0; // y luego se duerme
const HERRAMIENTA_PERDIDA: f64 = 900.0;
const ESPERA_PERDIDA: f64 = 1800.0; // nadie contestó, y no hay archivo de la sesión al que preguntar
const CERRADA: f64 = 5.0; // este rato sin su archivo: se cerró
const ASENTARSE: f64 = 1.5; // la sesión queda libre justo antes de que llegue su Stop
const HUECO_DE_GORRO: f64 = 1.5; // entre dos herramientas, pensar un momento no le quita el gorro
/// Las sesiones que se ven al lado de la principal, como mucho.
pub const GRUPO: usize = 3;

pub fn de_herramienta(m: &str) -> bool {
    matches!(m, "build" | "terminal" | "search" | "explore" | "lead" | "plan" | "create" | "work")
}

pub fn ocupado(m: &str) -> bool {
    de_herramienta(m) || matches!(m, "thinking" | "oops" | "compact")
}

/// Cuál se enseña si hay varias.
fn rango(m: &str) -> u8 {
    match m {
        "waiting" => 4,
        "done" => 3,
        "wake" | "idle" => 1,
        "sleep" => 0,
        _ => 2,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Agente { pub id: String, pub modo: String, pub detalle: String, pub tipo: String, pub ts: f64 }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cuentas { pub mas: u64, pub menos: u64, pub archivos: u64, pub ordenes: u64, pub errores: u64 }

impl Cuentas {
    pub fn hay(&self) -> bool {
        *self != Self::default()
    }
}

/// Lo que hace una sesión.
#[derive(Clone, Debug, PartialEq)]
pub struct Vista {
    pub modo: String,
    pub herramienta: String,
    pub detalle: String,
    pub proyecto: String,
    pub ts: f64,
    pub turno: f64,
    pub sesion: String,
    /// De la app de escritorio, que ya avisa ella de los permisos.
    pub escritorio: bool,
    pub pid: u32,
    /// A qué volverá si dices que sí.
    pub vuelve: String,
    pub agentes: Vec<Agente>,
    pub cuentas: Cuentas,
    /// (hechas, todas).
    pub tareas: (usize, usize),
}

impl Default for Vista {
    fn default() -> Self {
        let n = String::new;
        Self { modo: "sleep".into(), herramienta: n(), detalle: n(), proyecto: n(), ts: 0.0, turno: 0.0, sesion: n(), escritorio: false, pid: 0, vuelve: n(), agentes: vec![], cuentas: Cuentas::default(), tareas: (0, 0) }
    }
}

/// Lo que dice Claude Code de una sesión abierta.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Viva { pub estado: String, pub desde: f64, pub escritorio: bool, pub pid: u32, pub proyecto: String, pub nombre: String }

pub type Registro = HashMap<String, Viva>;

/// ¿Sigue abierto, y es el mismo? Windows vuelve a usar los números. Si no se puede saber, que sí.
pub fn proceso_vivo(pid: u32, empezo: Option<u64>) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return GetLastError() != ERROR_INVALID_PARAMETER; // con ese número no hay ninguno
        }
        let (mut fin, mut t) = (0, [FILETIME::default(); 4]);
        let vivo = GetExitCodeProcess(h, &mut fin) == 0 || fin == STILL_ACTIVE as u32;
        let [c, s, k, u] = &mut t;
        let sabe = GetProcessTimes(h, c, s, k, u) != 0;
        CloseHandle(h);
        let creado = u64::from(t[0].dwHighDateTime) << 32 | u64::from(t[0].dwLowDateTime);
        vivo && empezo.is_none_or(|e| !sabe || creado.abs_diff(e) < 20_000_000) // 2 s
    }
}

fn carpetas() -> Vec<PathBuf> {
    let mut v = vec![rutas::de_claude().join("sessions"), rutas::casa().join(".claude").join("sessions")];
    v.dedup();
    v.retain(|d| d.is_dir());
    v
}

/// Las sesiones abiertas ahora, o None si este Claude Code no las apunta.
pub fn registro() -> Option<Registro> {
    let c = carpetas();
    if c.is_empty() {
        return None;
    }
    let mut r = Registro::new();
    for d in c {
        leer_registro(&d, &mut r, proceso_vivo);
    }
    Some(r)
}

pub fn leer_registro(carpeta: &Path, r: &mut Registro, vivo: impl Fn(u32, Option<u64>) -> bool) {
    for f in fs::read_dir(carpeta).into_iter().flatten().flatten() {
        let Some(pid) = f.file_name().to_str().and_then(|n| n.strip_suffix(".json")?.parse().ok()) else { continue };
        let Some(d) = fs::read_to_string(f.path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
        let Some(id) = d["sessionId"].as_str() else { continue };
        if !vivo(pid, como_texto(&d["procStart"]).parse().ok()) {
            continue;
        }
        let desde = num(&d["statusUpdatedAt"]) / 1000.0;
        if r.get(id).is_none_or(|v| desde >= v.desde) {
            let cwd = txt(&d["cwd"]).trim_end_matches(['\\', '/']);
            let proyecto = if cwd.is_empty() { String::new() } else { rutas::nombre(&rutas::repo_principal(Path::new(cwd)).unwrap_or_else(|| cwd.into())) };
            r.insert(id.to_owned(), Viva { estado: txt(&d["status"]).into(), desde, escritorio: matches!(txt(&d["entrypoint"]), "claude-desktop" | "claude-desktop-3p"), pid, proyecto, nombre: txt(&d["name"]).into() });
        }
    }
}

/// La carpeta de una conversación de la app de escritorio fuera de un proyecto: scratch-2026-12-14-4d58fa.
fn suelta(p: &str) -> bool {
    let p = p.to_ascii_lowercase();
    let v: Vec<&str> = p.split('-').collect();
    let cifras = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    v.len() == 5 && v[0] == "scratch" && cifras(v[1], 4) && cifras(v[2], 2) && cifras(v[3], 2) && !v[4].is_empty() && v[4].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Esas se llaman como la sesión: el nombre de su carpeta no dice nada.
fn rotulo(proyecto: &str, viva: Option<&Viva>) -> String {
    if !suelta(proyecto) {
        return proyecto.into();
    }
    let n: String = viva.map_or("", |v| v.nombre.trim()).chars().take(48).collect();
    if n.is_empty() { "Claude".into() } else { n }
}

/// Como una entrada de state.json, para una sesión de la que el gancho no sabe nada: empezó antes de instalar Claudito.
fn de_registro(v: &Viva) -> Value {
    let modo = match &*v.estado { "busy" => "thinking", "waiting" => "waiting", _ => "idle" };
    json!({"mode": modo, "project": v.proyecto, "ts": v.desde, "turn": if modo == "thinking" { v.desde } else { 0.0 }})
}

fn descanso(edad: f64) -> &'static str {
    if edad < QUIETO { "idle" } else { "sleep" }
}

/// Qué hace una sesión. `cerrada`: estaba en el registro y ya no.
pub fn modo_de_sesion(s: &Value, ahora: f64, viva: Option<&Viva>, cerrada: bool) -> String {
    if cerrada {
        return "sleep".into();
    }
    let m = Some(txt(&s["mode"])).filter(|m| !m.is_empty()).unwrap_or("idle");
    let ts = num(&s["ts"]);
    let edad = ahora - ts;
    let estado = viva.map_or("", |v| &*v.estado);
    let cambio = viva.is_some_and(|v| v.desde > ts); // Claude Code cambió después del último suceso
    let desde = viva.map_or(0.0, |v| ahora - v.desde);
    let parada = cambio && estado == "idle" && desde >= ASENTARSE; // y no llegó ningún Stop
    let reposo = matches!(m, "idle" | "done" | "wake" | "sleep");
    match m {
        "waiting" if cambio && estado == "busy" => Some(txt(&s["resume"])).filter(|r| !r.is_empty()).unwrap_or("thinking"), // dijiste que sí
        "waiting" if parada => descanso(desde), // que no, o Esc
        "waiting" if estado != "waiting" && edad > ESPERA_PERDIDA => "sleep",
        "waiting" => "waiting",
        _ if ocupado(m) && parada => descanso(desde),
        _ if reposo && cambio && estado == "busy" => "thinking",
        _ if reposo && cambio && estado == "waiting" => "waiting",
        "done" if edad < LISTO => "done",
        "wake" if edad < DESPIERTA => "wake",
        "sleep" => "sleep",
        "done" | "wake" | "idle" => descanso(edad),
        _ if edad > HERRAMIENTA_PERDIDA && estado != "busy" => "sleep",
        "oops" if edad >= UY => "thinking",
        m => m,
    }.into()
}

fn agentes_de(s: &Value, ahora: f64, modo: &str) -> Vec<Agente> {
    let Some(a) = s["agents"].as_object().filter(|_| modo != "sleep") else { return vec![] };
    let mut v: Vec<Agente> = a.iter().filter(|x| x.1.is_object() && ahora - num(&x.1["ts"]) < VIDA_DE_AGENTE).map(|(id, a)| Agente {
        id: id.clone(),
        modo: Some(como_texto(&a["mode"])).filter(|m| !m.is_empty()).unwrap_or_else(|| "thinking".into()),
        detalle: como_texto(&a["detail"]),
        tipo: como_texto(&a["type"]),
        ts: num(&a["ts"]),
    }).collect();
    v.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    v
}

fn vista_de(id: &str, s: &Value, ahora: f64, viva: Option<&Viva>, cerrada: bool) -> Vista {
    let modo = modo_de_sesion(s, ahora, viva, cerrada);
    let c = |k: &str| num(&s["stats"][k]).max(0.0) as u64;
    let tareas = s["tasks"].as_object().map_or((0, 0), |t| (t.values().filter(|v| *v == "completed").count(), t.len()));
    Vista {
        agentes: agentes_de(s, ahora, &modo),
        modo,
        herramienta: como_texto(&s["tool"]),
        detalle: como_texto(&s["detail"]),
        proyecto: rotulo(&como_texto(&s["project"]), viva),
        ts: num(&s["ts"]),
        turno: num(&s["turn"]),
        sesion: id.into(),
        escritorio: viva.is_some_and(|v| v.escritorio),
        pid: viva.map_or(0, |v| v.pid),
        vuelve: como_texto(&s["resume"]),
        cuentas: Cuentas { mas: c("add"), menos: c("del"), archivos: s["stats"]["files"].as_array().map_or(0, |f| f.len() as u64), ordenes: c("cmds"), errores: c("errs") },
        tareas,
    }
}

fn urgencia(a: &Vista, b: &Vista) -> Ordering {
    rango(&a.modo).cmp(&rango(&b.modo)).then(a.ts.total_cmp(&b.ts))
}

/// Las demás sesiones despiertas, la más urgente primero, y cuántas no caben.
pub fn grupo(vistas: &HashMap<String, Vista>, principal: &Vista) -> (Vec<Vista>, usize) {
    let mut v: Vec<&Vista> = vistas.values().filter(|v| v.sesion != principal.sesion && v.modo != "sleep").collect();
    v.sort_by(|a, b| urgencia(b, a).then_with(|| a.sesion.cmp(&b.sesion)));
    (v.iter().take(GRUPO).map(|v| (*v).clone()).collect(), v.len().saturating_sub(GRUPO))
}

/// Sigue todas las sesiones y elige la que se enseña.
#[derive(Default)]
pub struct Seguidor { vistas_en: HashMap<String, f64>, principal: Vista }

impl Seguidor {
    /// (la que se enseña, todas). None si state.json está a medio escribir: a la siguiente.
    pub fn mirar(&mut self, estado: &str, registro: Option<&Registro>, ahora: f64) -> Option<(Vista, HashMap<String, Vista>)> {
        let e: Value = if estado.is_empty() { json!({}) } else { serde_json::from_str(estado).ok()? };
        let mut sesiones: Map<String, Value> = e.as_object()?.get("sessions").and_then(Value::as_object).cloned().unwrap_or_default();
        for (id, v) in registro.into_iter().flatten() {
            self.vistas_en.insert(id.clone(), ahora);
            if !sesiones.contains_key(id) {
                sesiones.insert(id.clone(), de_registro(v));
            }
        }
        let vistas: HashMap<String, Vista> = sesiones.iter().filter(|x| x.1.is_object()).map(|(id, s)| {
            // No a la primera: su archivo puede estar a medias.
            let cerrada = registro.is_some() && self.vistas_en.get(id).is_some_and(|t| ahora - t > CERRADA);
            (id.clone(), vista_de(id, s, ahora, registro.and_then(|r| r.get(id)), cerrada))
        }).collect();
        self.vistas_en.retain(|id, _| vistas.contains_key(id));
        // Con empate, la primera, como en state.json.
        let mejor = sesiones.keys().filter_map(|k| vistas.get(k)).fold(None, |m: Option<&Vista>, v| if m.is_some_and(|m| urgencia(v, m) != Ordering::Greater) { m } else { Some(v) });
        let mut mejor = mejor.cloned().unwrap_or_default();
        let antes = &self.principal;
        if mejor.modo == "thinking" && de_herramienta(&antes.modo) && antes.sesion == mejor.sesion && ahora - mejor.ts < HUECO_DE_GORRO {
            mejor.modo.clone_from(&antes.modo);
            mejor.herramienta.clone_from(&antes.herramienta);
            mejor.detalle.clone_from(&antes.detalle);
        }
        self.principal = mejor.clone();
        Some((mejor, vistas))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Que { Espera, Acaba }

/// Cuándo hace falta un aviso de Windows.
pub struct Avisador { empezo: f64, esperan: HashMap<String, (f64, f64, bool)>, acabaron: HashMap<String, f64> }

impl Avisador {
    /// Lo que contestas enseguida no merece aviso.
    const PACIENCIA: f64 = 5.0;
    const LARGA: f64 = 60.0;

    pub fn nuevo(ahora: f64) -> Self {
        Self { empezo: ahora, esperan: HashMap::new(), acabaron: HashMap::new() }
    }

    /// Qué contar ahora, de qué sesión y cuántos segundos.
    pub fn mirar(&mut self, vistas: &HashMap<String, Vista>, ahora: f64) -> Vec<(Que, Vista, f64)> {
        let mut v = vec![];
        for (id, x) in vistas {
            if x.modo == "waiting" {
                // Lo anterior a esta app ya lo sabes, o es viejo.
                let nueva = (x.ts, ahora, x.ts < self.empezo);
                let e = self.esperan.entry(id.clone()).and_modify(|e| if e.0 != x.ts { *e = nueva }).or_insert(nueva);
                if !e.2 && ahora - e.1 >= Self::PACIENCIA {
                    e.2 = true;
                    let permiso = !x.herramienta.is_empty() && !matches!(&*x.herramienta, "AskUserQuestion" | "ExitPlanMode");
                    if !(permiso && x.escritorio) {
                        v.push((Que::Espera, x.clone(), ahora - x.ts));
                    }
                }
            } else {
                self.esperan.remove(id);
            }
            if x.modo == "done" && self.acabaron.get(id) != Some(&x.ts) {
                self.acabaron.insert(id.clone(), x.ts);
                let tardo = if x.turno != 0.0 { x.ts - x.turno } else { 0.0 };
                if x.ts >= self.empezo && tardo >= Self::LARGA {
                    v.push((Que::Acaba, x.clone(), tardo));
                }
            }
        }
        v
    }
}

/// Cuándo suena algo: en cuanto una sesión te espera, y al acabar una tarea de unos segundos.
pub struct Campanas { empezo: f64, oidas: HashMap<String, (String, f64)> }

impl Campanas {
    const MINIMA: f64 = 10.0;

    pub fn nuevas(ahora: f64) -> Self {
        Self { empezo: ahora, oidas: HashMap::new() }
    }

    pub fn mirar(&mut self, vistas: &HashMap<String, Vista>) -> Vec<Que> {
        let mut v = vec![];
        for (id, x) in vistas {
            if !matches!(&*x.modo, "waiting" | "done") {
                self.oidas.remove(id);
                continue;
            }
            let clave = (x.modo.clone(), x.ts);
            if self.oidas.get(id) == Some(&clave) {
                continue;
            }
            self.oidas.insert(id.clone(), clave);
            if x.ts < self.empezo {
                continue;
            }
            if x.modo == "waiting" {
                v.push(Que::Espera);
            } else if x.turno != 0.0 && x.ts - x.turno >= Self::MINIMA {
                v.push(Que::Acaba);
            }
        }
        v.sort();
        v.dedup();
        v
    }
}
