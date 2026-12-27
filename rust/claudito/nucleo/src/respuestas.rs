//! Los permisos que se responden desde Claudito. `claudito-cc claudito-answer`, un gancho que espera, deja cada petición en ask\<id>.json; Claudito enseña la más
//! nueva de la sesión que se ve y sus botones dejan la respuesta en <id>.answer. A la vez pregunta la terminal, y vale quien conteste antes.
//! Solo se ofrecen las que se pueden leer enteras: nunca se aprueba algo recortado o con caracteres escondidos.
use crate::{actividad::{proceso_vivo, Vista}, como_texto, rutas, txt};
use comun::{archivos, hora};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, hash::{BuildHasher, RandomState}, io, io::Read, path::{Path, PathBuf}, thread::sleep, time::{Duration, Instant}};

const LETRAS: usize = 500;
const LINEAS: usize = 12;
/// El estado de la sesión puede llegar justo después que su petición.
const MARGEN: f64 = 2.0;
/// Menos que el tope del gancho, que `instalar` pone en 600 s.
const ESPERA: Duration = Duration::from_secs(580);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Peticion { pub id: String, pub herramienta: String, pub texto: String }

fn carpeta(datos: &Path) -> PathBuf {
    datos.join("ask")
}

/// Está mientras la opción esté puesta.
fn interruptor(datos: &Path) -> PathBuf {
    datos.join("answer.on")
}

pub fn puesto(datos: &Path) -> bool {
    interruptor(datos).is_file()
}

pub fn poner(datos: &Path, si: bool) -> io::Result<()> {
    if si {
        fs::create_dir_all(datos)?;
        return fs::write(interruptor(datos), "1");
    }
    match fs::remove_file(interruptor(datos)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Mientras está abierto, Claudito tiene app.lock, con su número de proceso en la primera línea.
pub fn claudito_abierto(datos: &Path) -> bool {
    fs::read(datos.join("app.lock")).ok().and_then(|b| String::from_utf8_lossy(&b).lines().next()?.trim().parse().ok()).is_some_and(|pid| proceso_vivo(pid, None))
}

/// El texto que se aprobaría, entero; None si hay que contestarlo en la terminal. Al editar no se ofrece: el nombre del archivo no dice qué cambiaría.
pub fn pregunta(h: &str, a: &Value) -> Option<String> {
    let campo = match h {
        "Bash" | "PowerShell" => "command",
        "WebFetch" => "url",
        "WebSearch" => "query",
        "Read" => "file_path",
        _ => return None,
    };
    if !como_texto(&a["dangerouslyDisableSandbox"]).is_empty() {
        return None;
    }
    let t = a[campo].as_str()?.trim_matches(['\r', '\n']);
    // Se ve si Rust lo escribe tal cual: ni controles, ni marcas de dirección, ni espacios raros o de ancho cero.
    let se_ve = |c: char| matches!(c, '\n' | '\t' | '\\' | '\'' | '"') || c.escape_debug().eq([c]);
    let bien = !t.trim().is_empty() && t.chars().count() <= LETRAS && t.matches('\n').count() < LINEAS && t.chars().all(se_ve);
    bien.then(|| t.to_owned())
}

fn es_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn de(datos: &Path, id: &str, final_: &str) -> PathBuf {
    carpeta(datos).join(format!("{id}{final_}"))
}

fn quitar(datos: &Path, id: &str) {
    for f in [".json", ".answer"] {
        let _ = fs::remove_file(de(datos, id, f));
    }
}

/// Deja tu respuesta. false si esa petición ya no está.
pub fn responder(datos: &Path, id: &str, si: bool) -> io::Result<bool> {
    if !es_id(id) || !de(datos, id, ".json").is_file() {
        return Ok(false);
    }
    rutas::escribir(&de(datos, id, ".answer"), ".tmp-", if si { "allow" } else { "deny" }).map(|()| true)
}

/// Lo que hay que preguntar de la sesión que se ve. Quita las de las sesiones que ya no esperan: contestaste en la terminal.
pub fn actual(datos: &Path, vista: &Vista, vistas: &HashMap<String, Vista>, ahora: f64) -> Option<Peticion> {
    let mut v: Vec<(f64, String, Peticion)> = fs::read_dir(carpeta(datos)).ok()?.flatten().filter_map(|f| {
        let n = f.file_name().to_str()?.strip_suffix(".json")?.to_owned();
        if !es_id(&n) || de(datos, &n, ".answer").exists() {
            return None;
        }
        let r: Value = serde_json::from_str(&fs::read_to_string(f.path()).ok()?).ok()?;
        Some((r["ts"].as_f64()?, r["session"].as_str()?.to_owned(), Peticion { id: n, herramienta: r["tool"].as_str()?.to_owned(), texto: r["text"].as_str()?.to_owned() }))
    }).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut hallada = None;
    for (ts, sesion, p) in v {
        if vistas.get(&sesion).is_none_or(|v| v.modo != "waiting") {
            if ahora - ts > MARGEN {
                quitar(datos, &p.id);
            }
        } else if hallada.is_none() && sesion == vista.sesion {
            hallada = Some(p);
        }
    }
    hallada
}

fn decision(si: bool) -> Value {
    let d = if si { json!({"behavior": "allow"}) } else { json!({"behavior": "deny", "message": "The user denied this from Claudito."}) };
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": d}})
}

/// La decisión que hay que darle a Claude Code, o None para no decidir nada.
pub fn preguntar(datos: &Path, ev: &Value) -> Option<Value> {
    if ev["hook_event_name"] != "PermissionRequest" || !puesto(datos) {
        return None;
    }
    let h = txt(&ev["tool_name"]);
    let t = pregunta(h, &ev["tool_input"])?;
    if !claudito_abierto(datos) {
        return None; // nadie la enseñaría
    }
    let r = RandomState::new();
    let id = format!("{:016x}{:016x}", r.hash_one(std::process::id()), r.hash_one(hora::ahora().to_bits()));
    let sesion = Some(como_texto(&ev["session_id"])).filter(|s| !s.is_empty()).unwrap_or_else(|| "default".into());
    let p = de(datos, &id, ".json");
    rutas::escribir(&p, ".tmp-", &json!({"session": sesion, "tool": h, "text": t, "ts": hora::ahora()}).to_string()).ok()?;
    let (empezo, mut mirado) = (Instant::now(), Instant::now());
    let mut d = None;
    while empezo.elapsed() < ESPERA {
        match archivos::leer(&de(datos, &id, ".answer")).as_deref() {
            Some("allow") => d = Some(true),
            Some("deny") => d = Some(false),
            _ => {}
        }
        // Sin petición, se contestó en la terminal.
        if d.is_some() || !p.exists() {
            break;
        }
        if mirado.elapsed() > Duration::from_secs(3) {
            mirado = Instant::now();
            if !claudito_abierto(datos) {
                break;
            }
        }
        sleep(Duration::from_millis(150));
    }
    quitar(datos, &id);
    d.map(decision)
}

pub fn correr() {
    let mut t = String::new();
    let _ = std::io::stdin().read_to_string(&mut t);
    if let Some(d) = serde_json::from_str(t.trim_start_matches('\u{feff}')).ok().and_then(|ev| preguntar(&rutas::datos(), &ev)) {
        println!("{d}");
    }
}
