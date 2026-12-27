//! El uso de Claude: lo que dejó la línea de estado, la cuenta y los tokens por día, proyecto y modelo, que salen de las conversaciones guardadas en este PC.
use crate::{dia::{fecha, medianoche}, limites::{Limite, Limites}, num, rutas, txt};
use comun::{archivos::json_de, hora};
use serde_json::{json, Map, Value};
use std::{collections::{BTreeMap, HashMap, HashSet}, fs, io::Read, os::windows::process::CommandExt, path::{Path, PathBuf}, process::{Command, Stdio}, thread::sleep, time::{Duration, Instant, SystemTime}};

const VERSION: u64 = 3;
pub const DIAS: usize = 30;
/// 20 semanas.
pub const CALENDARIO: usize = 140;
/// Se vuelve a preguntar por la cuenta cada tanto.
const CUENTA: f64 = 600.0;
const SIN_VENTANA: u32 = 0x0800_0000;

/// «2026-12-15T07:08:09.123Z» o con «+02:00», en segundos desde 1970.
pub fn epoca(s: &str) -> Option<f64> {
    let base = hora::de_texto(s, 0.0)?;
    let resto = s.get(16..)?;
    let (seg, zona) = resto.split_at(resto.find(['Z', '+', '-']).unwrap_or(resto.len()));
    let seg: f64 = seg.strip_prefix(':').map_or(Some(0.0), |x| x.parse().ok())?;
    let desfase = match zona.as_bytes().first() {
        Some(c @ (b'+' | b'-')) => {
            let n = |a: usize, b: usize| zona.get(a..b).and_then(|x| x.parse::<f64>().ok());
            (n(1, 3)? * 3600.0 + n(4, 6).unwrap_or(0.0) * 60.0) * if *c == b'-' { -1.0 } else { 1.0 }
        }
        _ => 0.0,
    };
    Some(base + seg - desfase)
}

// ---------- La sesión de ahora ----------

/// Lo que dijo la línea de estado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sesion {
    pub cuando: Option<f64>,
    pub nombre: String,
    pub modelo: String,
    pub version: String,
    pub proyecto: String,
    pub contexto: Option<f64>,
    pub contexto_max: Option<f64>,
    pub coste: Option<f64>,
    pub ms: Option<f64>,
    pub ms_generando: Option<f64>,
    pub mas: u64,
    pub menos: u64,
}

pub fn de_linea(d: &Value, ahora: f64, proyecto_de: impl FnOnce(&str) -> String) -> Option<(Sesion, Limites)> {
    if !d.is_object() || d.as_object().is_some_and(Map::is_empty) {
        return None;
    }
    let limite = |k: &str| d["rate_limits"][k].as_object().and_then(|l| {
        let pct = l.get("used_percentage")?.as_f64()?;
        Some(Limite { pct, reinicio: l.get("resets_at").and_then(Value::as_f64) })
    });
    let (c, g, w) = (&d["context_window"], &d["cost"], &d["workspace"]);
    let cwd = [&d["cwd"], &w["current_dir"], &w["project_dir"]].into_iter().map(txt).find(|t| !t.is_empty()).unwrap_or("");
    let s = Sesion {
        cuando: d["_saved"].as_f64(),
        nombre: txt(&d["session_name"]).into(),
        modelo: txt(&d["model"]["display_name"]).into(),
        version: txt(&d["version"]).into(),
        proyecto: proyecto_de(cwd),
        contexto: c["used_percentage"].as_f64(),
        contexto_max: c["context_window_size"].as_f64(),
        coste: g["total_cost_usd"].as_f64(),
        ms: g["total_duration_ms"].as_f64(),
        ms_generando: g["total_api_duration_ms"].as_f64(),
        mas: num(&g["total_lines_added"]) as u64,
        menos: num(&g["total_lines_removed"]) as u64,
    };
    // El que se reinició desde entonces está vacío.
    Some((s, Limites { cinco: limite("five_hour"), semana: limite("seven_day") }.a_dia(ahora)))
}

// ---------- Los proyectos ----------

/// El repositorio que contiene la carpeta, o ella misma. Recuerda los que ya buscó.
#[derive(Default)]
pub struct Proyectos(HashMap<String, String>);

impl Proyectos {
    pub fn de(&mut self, cwd: &str) -> String {
        let c = cwd.trim_end_matches(['/', '\\']);
        if c.is_empty() {
            return "?".into();
        }
        if c.to_lowercase().split(['/', '\\']).any(|p| p == "scratch-workspaces") {
            return "Claude".into(); // una conversación de la app de escritorio fuera de un proyecto
        }
        if let Some(n) = self.0.get(c) {
            return n.clone();
        }
        let p = Path::new(c);
        let raiz = rutas::raiz_git(p).map_or_else(|| p.to_owned(), |r| rutas::repo_principal(r).unwrap_or_else(|| r.to_owned()));
        let n = rutas::nombre(&raiz);
        self.0.insert(c.into(), n.clone());
        n
    }
}

// ---------- La cuenta ----------

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cuenta { pub correo: String, pub plan: String, pub hasta: Option<i64> }

/// El programa `claude`: el del PATH, o la copia que la app de escritorio guarda para su pestaña Code.
fn programa() -> Option<PathBuf> {
    let camino = std::env::var_os("PATH").unwrap_or_default();
    let hallado = std::env::split_paths(&camino).flat_map(|d| ["claude.exe", "claude.cmd"].map(|n| d.join(n))).find(|p| p.is_file());
    hallado.or_else(|| {
        let hijos = |d: PathBuf| fs::read_dir(d).into_iter().flatten().flatten().map(|f| f.path()).collect::<Vec<_>>();
        let copias = hijos(comun::ventana::datos_locales().join("Claude-Data")).into_iter().flat_map(|a| hijos(a.join("claude-code"))).flat_map(hijos).map(|d| d.join("claude.exe"));
        copias.filter_map(|p| Some((fs::metadata(&p).ok()?.modified().ok()?, p))).max().map(|x| x.1)
    })
}

/// Lo que contesta `claude auth status`, que tiene 15 segundos.
fn preguntar() -> Option<Value> {
    let mut c = Command::new(programa()?).args(["auth", "status"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(SIN_VENTANA).spawn().ok()?;
    let empezo = Instant::now();
    while c.try_wait().ok()?.is_none() {
        if empezo.elapsed() > Duration::from_secs(15) {
            let _ = c.kill();
            let _ = c.wait();
            return None;
        }
        sleep(Duration::from_millis(50));
    }
    let mut t = String::new();
    c.stdout.take()?.read_to_string(&mut t).ok()?;
    serde_json::from_str(&t).ok().filter(Value::is_object)
}

/// La que Claude Code guarda en ~/.claude.json, para quien solo usa la app de escritorio.
fn guardada(v: &Value) -> Option<Cuenta> {
    let o = &v["oauthAccount"];
    let tipo = txt(&o["organizationType"]);
    (!txt(&o["emailAddress"]).is_empty()).then(|| Cuenta { correo: txt(&o["emailAddress"]).into(), plan: tipo.replace("claude_", ""), hasta: None })
}

pub fn cuenta(datos: &Path, ahora: f64) -> Cuenta {
    let ruta = datos.join("auth.json");
    let mut v = json_de(&ruta);
    if ahora - num(&v["_at"]) >= CUENTA {
        if let Some(r) = preguntar() {
            v = json!({});
            for k in ["loggedIn", "authMethod", "email", "orgName", "subscriptionType", "planTier", "loginExpiresAt"] {
                v[k] = r[k].clone();
            }
            v["_at"] = ahora.into();
            let _ = rutas::escribir(&ruta, ".auth-", &v.to_string());
        }
    }
    let hasta = v["loginExpiresAt"].as_i64().or_else(|| epoca(txt(&v["loginExpiresAt"])).map(|t| (t * 1000.0) as i64));
    let c = Cuenta { correo: txt(&v["email"]).into(), plan: Some(txt(&v["subscriptionType"])).filter(|p| !p.is_empty()).unwrap_or(txt(&v["planTier"])).into(), hasta };
    if c.correo.is_empty() { guardada(&json_de(&rutas::casa().join(".claude.json"))).unwrap_or(c) } else { c }
}

// ---------- Las conversaciones ----------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tokens { pub entran: u64, pub salen: u64, pub a_cache: u64, pub de_cache: u64, pub mensajes: u64 }

impl Tokens {
    fn sumar(&mut self, o: Self) {
        self.entran += o.entran;
        self.salen += o.salen;
        self.a_cache += o.a_cache;
        self.de_cache += o.de_cache;
        self.mensajes += o.mensajes;
    }

    fn peso(&self) -> u64 {
        self.entran + self.salen + self.a_cache
    }

    fn a_json(self) -> Value {
        json!({"in": self.entran, "out": self.salen, "cacheW": self.a_cache, "cacheR": self.de_cache, "msgs": self.mensajes})
    }

    fn de_json(v: &Value) -> Self {
        let n = |k: &str| v[k].as_u64().unwrap_or(0);
        Self { entran: n("in"), salen: n("out"), a_cache: n("cacheW"), de_cache: n("cacheR"), mensajes: n("msgs") }
    }
}

/// Lo que se saca de una conversación: (día, proyecto, modelo) y cuándo empezó y acabó cada sesión.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conversacion { pub dias: Vec<(String, String, String, Tokens)>, pub sesiones: Vec<(String, f64, f64)> }

pub fn leer_conversacion(texto: &str, proyectos: &mut Proyectos) -> Conversacion {
    let (mut c, mut vistos) = (Conversacion::default(), HashSet::new());
    let mut donde: HashMap<(String, String, String), usize> = HashMap::new();
    for l in texto.lines().filter(|l| l.contains("\"assistant\"") && l.contains("\"usage\"")) {
        let Ok(v) = serde_json::from_str::<Value>(l) else { continue };
        if v["type"] != "assistant" {
            continue;
        }
        let (m, u) = (&v["message"], &v["message"]["usage"]);
        // Un mismo mensaje se apunta una vez por cada trozo.
        let id = [&m["id"], &v["requestId"], &v["uuid"]].into_iter().map(txt).find(|t| !t.is_empty()).unwrap_or("");
        if !vistos.insert(id.to_owned()) {
            continue;
        }
        let modelo = Some(txt(&m["model"])).filter(|t| !t.is_empty()).unwrap_or("?");
        let Some(ts) = epoca(txt(&v["timestamp"])).filter(|_| !modelo.starts_with('<')) else { continue };
        let n = |k: &str| u[k].as_u64().unwrap_or(0);
        let t = Tokens { entran: n("input_tokens"), salen: n("output_tokens"), a_cache: n("cache_creation_input_tokens"), de_cache: n("cache_read_input_tokens"), mensajes: 1 };
        let clave = (fecha(ts), proyectos.de(txt(&v["cwd"])), modelo.to_owned());
        let i = *donde.entry(clave.clone()).or_insert_with(|| {
            c.dias.push((clave.0, clave.1, clave.2, Tokens::default()));
            c.dias.len() - 1
        });
        c.dias[i].3.sumar(t);
        let s = txt(&v["sessionId"]);
        if !s.is_empty() {
            match c.sesiones.iter_mut().find(|x| x.0 == s) {
                Some(x) => (x.1, x.2) = (x.1.min(ts), x.2.max(ts)),
                None => c.sesiones.push((s.into(), ts, ts)),
            }
        }
    }
    c
}

impl Conversacion {
    fn a_json(&self) -> Value {
        let mut dias = json!({});
        for (d, p, m, t) in &self.dias {
            dias[d][p][m] = t.a_json();
        }
        let s: Map<String, Value> = self.sesiones.iter().map(|(s, a, b)| (s.clone(), json!({"first": a, "last": b}))).collect();
        json!({"days": dias, "sessions": s})
    }

    fn de_json(v: &Value) -> Option<Self> {
        let (d, s) = (v["days"].as_object()?, v["sessions"].as_object()?);
        let mut c = Self::default();
        for (d, ps) in d {
            for (p, ms) in ps.as_object()? {
                c.dias.extend(ms.as_object()?.iter().map(|(m, t)| (d.clone(), p.clone(), m.clone(), Tokens::de_json(t))));
            }
        }
        c.sesiones = s.iter().map(|(id, x)| (id.clone(), num(&x["first"]), num(&x["last"]))).collect();
        Some(c)
    }
}

/// Lo ya leído, por tamaño y fecha: solo se vuelve a leer la conversación que cambia. Se guarda en transcripts.json.
#[derive(Default)]
pub struct Archivo { v: HashMap<PathBuf, (u64, f64, Conversacion)>, cargado: bool }

fn cuando(m: &fs::Metadata) -> f64 {
    m.modified().ok().and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs() as f64 + 1e-9 * f64::from(d.subsec_nanos()))
}

impl Archivo {
    pub fn leer(&mut self, datos: &Path, rutas: &[PathBuf], proyectos: &mut Proyectos) -> Vec<&Conversacion> {
        let ruta = datos.join("transcripts.json");
        if !std::mem::replace(&mut self.cargado, true) {
            let g = json_de(&ruta);
            if g["version"] == VERSION {
                self.v = g["files"].as_object().into_iter().flatten().filter_map(|(r, x)| Some((r.into(), (x["size"].as_u64()?, x["mtime"].as_f64()?, Conversacion::de_json(x)?)))).collect();
            }
        }
        let mut cambio = !ruta.exists();
        for r in rutas {
            let Ok(m) = fs::metadata(r) else { continue };
            let firma = (m.len(), cuando(&m));
            if self.v.get(r).is_some_and(|x| (x.0, x.1) == firma) {
                continue;
            }
            if let Ok(b) = fs::read(r) {
                self.v.insert(r.clone(), (firma.0, firma.1, leer_conversacion(&String::from_utf8_lossy(&b), proyectos)));
                cambio = true;
            }
        }
        let antes = self.v.len();
        let estan: HashSet<&PathBuf> = rutas.iter().collect();
        self.v.retain(|r, _| estan.contains(r));
        if cambio || self.v.len() != antes {
            let f: Map<String, Value> = self.v.iter().map(|(r, (n, t, c))| {
                let mut x = c.a_json();
                x["size"] = (*n).into();
                x["mtime"] = (*t).into();
                (r.to_string_lossy().into_owned(), x)
            }).collect();
            let _ = crate::rutas::escribir(&ruta, ".transcripts-", &json!({"version": VERSION, "files": f}).to_string());
        }
        rutas.iter().filter_map(|r| self.v.get(r)).map(|x| &x.2).collect()
    }
}

// ---------- Las sumas ----------

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Logro { pub id: &'static str, pub valor: f64, pub meta: f64 }

impl Logro {
    pub fn conseguido(&self) -> bool {
        self.valor >= self.meta
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Totales {
    /// Hoy, 7 días y 30 días, con sus sesiones.
    pub periodos: [(Tokens, usize); 3],
    /// Los últimos 30 días, el de hoy el último.
    pub dias: Vec<(String, Tokens)>,
    /// El primer día del que hay datos: antes no es que no se usara, es que no se sabe.
    pub desde: String,
    pub proyectos: Vec<(String, Tokens)>,
    pub modelos: Vec<(String, Tokens)>,
    /// (día, tokens escritos), 20 semanas.
    pub calendario: Vec<(String, u64)>,
    pub racha: usize,
    pub mejor: usize,
    pub logros: Vec<Logro>,
}

/// El mediodía de hace `n` días, que siempre cae en su día.
fn mediodia(hoy: f64, n: usize) -> f64 {
    hoy + 43200.0 - n as f64 * 86400.0
}

fn numero_de_dia(f: &str) -> Option<i64> {
    let n = |r: std::ops::Range<usize>| f.get(r)?.parse().ok();
    Some(hora::a_dias(n(0..4)?, n(5..7)?, n(8..10)?))
}

pub fn totales(v: &[&Conversacion], ahora: f64) -> Totales {
    let hoy = medianoche(ahora);
    let dia = |n| fecha(mediodia(hoy, n));
    let (de_hoy, semana, mes) = (dia(0), dia(6), dia(DIAS - 1));
    let mut t = Totales { dias: (0..DIAS).rev().map(|n| (dia(n), Tokens::default())).collect(), ..Default::default() };
    let sitio: HashMap<String, usize> = t.dias.iter().enumerate().map(|(i, d)| (d.0.clone(), i)).collect();
    let mut por_dia: BTreeMap<&str, (u64, u64)> = BTreeMap::new();
    let mut sesiones: Vec<(&str, f64, f64)> = vec![];
    let mut cual: HashMap<&str, usize> = HashMap::new();
    let sumar = |v: &mut Vec<(String, Tokens)>, n: &str, x: Tokens| match v.iter_mut().find(|y| y.0 == n) {
        Some(y) => y.1.sumar(x),
        None => v.push((n.into(), x)),
    };
    for c in v {
        for (d, p, m, x) in &c.dias {
            let y = por_dia.entry(d).or_default();
            *y = (y.0 + x.salen, y.1 + x.mensajes);
            let Some(i) = sitio.get(d) else { continue };
            t.dias[*i].1.sumar(*x);
            t.periodos[2].0.sumar(*x);
            if *d >= semana {
                t.periodos[1].0.sumar(*x);
            }
            if *d == de_hoy {
                t.periodos[0].0.sumar(*x);
            }
            sumar(&mut t.proyectos, p, *x);
            sumar(&mut t.modelos, m, *x);
        }
        for (id, a, b) in &c.sesiones {
            let i = *cual.entry(id).or_insert_with(|| {
                sesiones.push((id, *a, *b));
                sesiones.len() - 1
            });
            sesiones[i] = (id, sesiones[i].1.min(*a), sesiones[i].2.max(*b));
        }
    }
    t.desde = por_dia.keys().next().map_or(String::new(), |d| (*d).into());
    for (i, n) in [0, 6, DIAS - 1].into_iter().enumerate() {
        let de = medianoche(mediodia(hoy, n));
        t.periodos[i].1 = sesiones.iter().filter(|s| s.2 >= de).count();
    }
    debug_assert!(mes <= semana);
    for v in [&mut t.proyectos, &mut t.modelos] {
        v.sort_by_key(|x| std::cmp::Reverse(x.1.peso()));
        v.truncate(5);
    }
    t.calendario = (0..CALENDARIO).rev().map(&dia).map(|d| { let s = por_dia.get(&*d).map_or(0, |x| x.0); (d, s) }).collect();
    let activos: Vec<i64> = por_dia.iter().filter(|x| x.1.1 > 0).filter_map(|x| numero_de_dia(x.0)).collect();
    let (mut seguidos, mut anterior) = (0, None);
    for d in &activos {
        seguidos = if anterior == Some(d - 1) { seguidos + 1 } else { 1 };
        t.mejor = t.mejor.max(seguidos);
        anterior = Some(*d);
    }
    // Hoy puede no haber empezado todavía.
    let n = numero_de_dia(&de_hoy).unwrap_or(0);
    let ultimo = if activos.contains(&n) { n } else { n - 1 };
    t.racha = activos.iter().rev().skip_while(|d| **d > ultimo).zip(0..).take_while(|(d, i)| **d == ultimo - i).count();
    let de_noche = |t: f64| (1..5).contains(&hora::local(t).hora);
    let l = |id, valor, meta| Logro { id, valor, meta };
    t.logros = vec![
        l("streak7", t.mejor as f64, 7.0),
        l("million", por_dia.values().map(|x| x.0).sum::<u64>() as f64, 1e6),
        l("sessions100", sesiones.len() as f64, 100.0),
        l("nightOwl", f64::from(u8::from(sesiones.iter().any(|s| de_noche(s.1) || de_noche(s.2)))), 1.0),
        l("marathon", sesiones.iter().map(|s| s.2 - s.1).fold(0.0, f64::max), 10800.0),
    ];
    t
}
