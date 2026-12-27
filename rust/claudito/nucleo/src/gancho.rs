//! El gancho de Claude Code: apunta en state.json lo que está haciendo cada sesión. Nunca escribe nada ni falla, así no puede molestar a Claude Code.
use crate::{como_texto, diferencias, num, rutas, txt};
use comun::{archivos, hora};
use serde_json::{json, Map, Value};
use std::{fs, io::Read, path::Path, thread::sleep, time::{Duration, Instant}};

const GUARDAR: f64 = 24.0 * 3600.0;
/// Un subagente del que no se sabe nada en este rato ya no está: se perdió su final.
pub const VIDA_DE_AGENTE: f64 = 900.0;
const AGENTES: usize = 12;
const ARCHIVOS: usize = 50;
const TAREAS: usize = 60;
/// Las ediciones más grandes se cuentan línea a línea, sin compararlas.
const COMPARAR: usize = 200_000;
/// Un permiso y su PreToolUse llegan a la vez, por procesos distintos: en este rato puede ir cualquiera primero.
const CARRERA: f64 = 1.5;
const CERROJO: Duration = Duration::from_secs(60);

/// Lo que dice de una herramienta: search, build, terminal…
pub fn modo_de(h: &str) -> &'static str {
    match h {
        "Read" | "Grep" | "Glob" | "LS" | "LSP" | "NotebookRead" => "search",
        "Edit" | "Write" | "MultiEdit" | "NotebookEdit" => "build",
        "Bash" | "PowerShell" | "Monitor" | "BashOutput" | "KillShell" | "TaskStop" => "terminal",
        "WebFetch" | "WebSearch" => "explore",
        "Agent" | "Task" | "Workflow" | "SendMessage" | "ListAgents" => "lead",
        "TodoWrite" | "TaskCreate" | "TaskUpdate" | "EnterPlanMode" | "ExitPlanMode" | "CronCreate" | "ScheduleWakeup" => "plan",
        "Artifact" | "Skill" => "create",
        "AskUserQuestion" => "waiting",
        h if h.starts_with("mcp__") => "create",
        _ => "work",
    }
}

fn de_edicion(h: &str) -> bool {
    modo_de(h) == "build"
}

pub fn corto(t: &str, max: usize) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() <= max { t } else { t.chars().take(max - 1).chain(['…']).collect() }
}

/// El primero que diga algo.
fn primero(a: &Value, campos: &[&str]) -> String {
    campos.iter().map(|c| como_texto(&a[*c])).find(|t| !t.is_empty()).unwrap_or_default()
}

fn detalle(h: &str, a: &Value) -> String {
    if !a.is_object() {
        return String::new();
    }
    let c = |k: &[&str]| corto(&primero(a, k), 48);
    let ruta = primero(a, &["file_path", "notebook_path", "path"]);
    match h {
        _ if (de_edicion(h) || h == "Read") && !ruta.is_empty() => rutas::cola(ruta.trim_end_matches('/')).to_owned(),
        _ if modo_de(h) == "terminal" => c(&["description", "command"]),
        "Grep" | "Glob" => c(&["pattern"]),
        "WebSearch" => c(&["query"]),
        "WebFetch" => {
            let u = primero(a, &["url"]);
            corto(u.split_once("//").map_or(&*u, |x| x.1).split('/').next().unwrap_or(""), 48)
        }
        "Agent" | "Task" => c(&["description"]),
        "Skill" => c(&["skill"]),
        "Artifact" => Some(c(&["action"])).filter(|t| !t.is_empty()).unwrap_or_else(|| "publish".into()),
        _ => String::new(),
    }
}

type Paso = (String, String, String);

fn paso(modo: &str, h: &str, d: String) -> Option<Paso> {
    Some((modo.into(), h.into(), d))
}

/// De los avisos, solo cuentan los que esperan algo de ti; los demás solo informan.
fn de_aviso(ev: &Value) -> Option<Paso> {
    let mensaje = corto(&como_texto(&ev["message"]), 48);
    match txt(&ev["notification_type"]) {
        "" if mensaje.contains("waiting for your input") => None, // un Claude Code antiguo: solo el texto los distingue
        "" | "permission_prompt" | "worker_permission_prompt" | "elicitation_dialog" | "elicitation_url_dialog" | "agent_needs_input" => paso("waiting", "", mensaje),
        "elicitation_complete" | "elicitation_response" => paso("thinking", "", String::new()),
        _ => None,
    }
}

/// (modo, herramienta, detalle) de un suceso, o None si no dice nada.
fn paso_de(ev: &Value) -> Option<Paso> {
    let (h, a) = (como_texto(&ev["tool_name"]), &ev["tool_input"]);
    let con = |modo| paso(modo, &h, detalle(&h, a));
    let solo = |modo| paso(modo, "", String::new());
    match txt(&ev["hook_event_name"]) {
        "SessionStart" => solo(if ev["source"] == "compact" { "thinking" } else { "wake" }),
        "PreCompact" => paso("compact", "", como_texto(&ev["trigger"])),
        "UserPromptSubmit" | "PostToolUse" => solo("thinking"),
        "PreToolUse" => con(modo_de(&h)),
        "PostToolUseFailure" => con("oops"),
        "PermissionRequest" => con("waiting"),
        "Notification" => de_aviso(ev),
        "Stop" => solo("done"),
        "SessionEnd" => solo("sleep"),
        _ => None,
    }
}

fn de_herramienta(nombre: &str) -> bool {
    matches!(nombre, "PreToolUse" | "PostToolUse" | "PostToolUseFailure")
}

/// Este suceso no dice nada de lo que se espera: Claudito tiene que seguir pidiéndolo.
fn sigue_esperando(antes: &Value, ev: &Value, ahora: f64) -> bool {
    let nombre = txt(&ev["hook_event_name"]);
    if antes["mode"] != "waiting" || !de_herramienta(nombre) {
        return false;
    }
    if txt(&antes["agent"]) != como_texto(&ev["agent_id"]) {
        return true; // otro (sub)agente de la sesión sigue trabajando
    }
    let suya = txt(&antes["tool"]);
    if suya.is_empty() {
        return false;
    }
    let h = como_texto(&ev["tool_name"]);
    let misma = suya == h && txt(&antes["detail"]) == detalle(&h, &ev["tool_input"]);
    if nombre == "PreToolUse" { misma && ahora - num(&antes["ts"]) < CARRERA } else { !misma }
}

/// (añadidas, quitadas) de una edición que salió bien.
fn lineas_de(h: &str, a: &Value) -> (usize, usize) {
    let cuantas = |c: &str| (diferencias::lineas(&como_texto(&a[c])).len(), 0);
    match h {
        _ if !a.is_object() => (0, 0),
        "Write" => cuantas("content"),
        "NotebookEdit" => cuantas("new_source"),
        _ => {
            let una = std::slice::from_ref(a);
            let todas = if h == "MultiEdit" { a["edits"].as_array().map_or(&[][..], Vec::as_slice) } else { una };
            todas.iter().filter(|e| e.is_object()).fold((0, 0), |(m, q), e| {
                let (v, n) = (como_texto(&e["old_string"]), como_texto(&e["new_string"]));
                let (x, y) = if v.chars().count() + n.chars().count() > COMPARAR { (diferencias::lineas(&n).len(), diferencias::lineas(&v).len()) } else { diferencias::cambiadas(&v, &n) };
                (m + x, q + y)
            })
        }
    }
}

fn mapa(v: &Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

/// Lo que lleva hecho este turno, para el resumen del final.
fn cuentas(antes: &Value, ev: &Value) -> Map<String, Value> {
    let nombre = txt(&ev["hook_event_name"]);
    if nombre == "UserPromptSubmit" {
        return Map::new();
    }
    let mut c = mapa(&antes["stats"]);
    let sumar = |c: &mut Map<String, Value>, k: &str, n: usize| {
        let v = c.get(k).and_then(Value::as_u64).unwrap_or(0) + n as u64;
        c.insert(k.into(), v.into());
    };
    let (h, a) = (como_texto(&ev["tool_name"]), &ev["tool_input"]);
    if nombre == "PostToolUse" && de_edicion(&h) {
        let (mas, menos) = lineas_de(&h, a);
        sumar(&mut c, "add", mas);
        sumar(&mut c, "del", menos);
        let mut f = c.get("files").and_then(Value::as_array).cloned().unwrap_or_default();
        let ruta = primero(a, &["file_path", "notebook_path"]);
        if !ruta.is_empty() && f.len() < ARCHIVOS && !f.iter().any(|x| *x == ruta) {
            f.push(ruta.into());
        }
        c.insert("files".into(), f.into());
    } else if nombre == "PostToolUse" && matches!(&*h, "Bash" | "PowerShell") {
        sumar(&mut c, "cmds", 1);
    } else if nombre == "PostToolUseFailure" {
        sumar(&mut c, "errs", 1);
    }
    c
}

/// {tarea: estado} de la lista de la sesión, para «Tarea 4 de 7». Los subagentes llevan las suyas, que no cuentan.
fn tareas(antes: &Value, ev: &Value) -> Map<String, Value> {
    let nombre = txt(&ev["hook_event_name"]);
    let mut t = mapa(&antes["tasks"]);
    let nueva = nombre == "SessionEnd" || (nombre == "SessionStart" && ev["source"] == "clear") || (nombre == "UserPromptSubmit" && t.values().all(|v| v == "completed"));
    if nueva {
        return Map::new();
    }
    let a = &ev["tool_input"];
    if nombre != "PostToolUse" || !como_texto(&ev["agent_id"]).is_empty() || !a.is_object() {
        return t;
    }
    match txt(&ev["tool_name"]) {
        "TodoWrite" => {
            let v = a["todos"].as_array().map_or(&[][..], Vec::as_slice);
            return v.iter().take(TAREAS).enumerate().filter(|x| x.1.is_object()).map(|(i, x)| {
                let e = como_texto(&x["status"]);
                (i.to_string(), if e.is_empty() { "pending".into() } else { e.into() })
            }).collect();
        }
        "TaskCreate" => {
            let r = &ev["tool_response"];
            let id = match &r["task"]["id"] {
                Value::Null => r.as_str().and_then(|r| r.split('#').skip(1).map(|x| x.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>()).find(|x| !x.is_empty())),
                Value::String(s) => Some(s.clone()),
                v => Some(v.to_string()),
            };
            if let Some(id) = id.filter(|_| t.len() < TAREAS) {
                t.insert(id, "pending".into());
            }
        }
        "TaskUpdate" => if let Some(e) = a["status"].as_str() {
            let id = como_texto(&a["taskId"]);
            if e == "deleted" {
                t.shift_remove(&id);
            } else if let Some(x) = t.get_mut(&id) {
                *x = e.into();
            }
        },
        _ => {}
    }
    t
}

/// {subagente: {mode, detail, type, ts}} de los que están trabajando.
fn agentes(antes: &Value, ev: &Value, ahora: f64) -> Map<String, Value> {
    let nombre = txt(&ev["hook_event_name"]);
    let mut v = mapa(&antes["agents"]);
    v.retain(|_, a| a.is_object() && ahora - num(&a["ts"]) < VIDA_DE_AGENTE);
    let id = como_texto(&ev["agent_id"]);
    if nombre == "SessionEnd" {
        return Map::new();
    }
    if id.is_empty() {
        return v;
    }
    let mut a = v.get(&id).cloned().unwrap_or_else(|| json!({"mode": "thinking", "detail": "", "type": ""}));
    match nombre {
        "SubagentStop" => {
            v.shift_remove(&id);
            return v;
        }
        "SubagentStart" => a["type"] = corto(&como_texto(&ev["agent_type"]), 32).into(),
        "PreToolUse" => {
            let h = como_texto(&ev["tool_name"]);
            a["mode"] = modo_de(&h).into();
            a["detail"] = detalle(&h, &ev["tool_input"]).into();
        }
        "PostToolUse" => a["mode"] = "thinking".into(),
        "PostToolUseFailure" => a["mode"] = "oops".into(),
        _ => return v,
    }
    a["ts"] = ahora.into();
    if v.contains_key(&id) || v.len() < AGENTES {
        v.insert(id, a);
    }
    v
}

/// El proyecto de la sesión: la carpeta donde empezó, no la de ahora, que se mueve mientras Claude trabaja. Las que empiezan en tu carpeta personal no tienen
/// uno: el último repositorio en el que entraron.
fn proyecto(actual: &str, antes: &str, casa: &Path, de_claude: Option<&str>) -> String {
    let raiz = de_claude.filter(|d| !d.is_empty()).unwrap_or(actual);
    if raiz.is_empty() {
        return antes.into();
    }
    let raiz = rutas::normal(raiz);
    if !rutas::misma(&raiz, casa) {
        let repo = rutas::raiz_git(&raiz).and_then(rutas::repo_principal);
        return rutas::nombre(repo.as_deref().unwrap_or(&raiz));
    }
    let d = if actual.is_empty() { casa.to_owned() } else { rutas::normal(actual) };
    for x in d.ancestors().take_while(|x| !rutas::misma(x, casa)) {
        if x.join(".git").exists() {
            return rutas::nombre(rutas::repo_principal(x).as_deref().unwrap_or(x));
        }
    }
    if antes.is_empty() { rutas::nombre(casa) } else { antes.into() }
}

/// Dónde está el usuario, para saber el proyecto.
pub struct Entorno<'a> { pub casa: &'a Path, pub proyecto: Option<&'a str> }

/// Pone el suceso en el estado. false si no cambia nada.
pub fn aplicar(estado: &mut Value, ev: &Value, ahora: f64, e: &Entorno) -> bool {
    let nombre = txt(&ev["hook_event_name"]);
    let r = paso_de(ev);
    if r.is_none() && !matches!(nombre, "SubagentStart" | "SubagentStop") {
        return false;
    }
    if !estado["sessions"].is_object() {
        *estado = json!({"sessions": {}});
    }
    let id = Some(como_texto(&ev["session_id"])).filter(|s| !s.is_empty()).unwrap_or_else(|| "default".into());
    let sesiones = estado["sessions"].as_object_mut().expect("objeto");
    let antes = sesiones.get(&id).cloned().unwrap_or_else(|| json!({}));
    // Los ganchos van cada uno por su lado: uno viejo puede llegar después.
    if num(&antes["ts"]) > ahora {
        return false;
    }
    let ademas = [("stats", cuentas(&antes, ev)), ("agents", agentes(&antes, ev, ahora)), ("tasks", tareas(&antes, ev))];
    let r = r.filter(|_| !sigue_esperando(&antes, ev, ahora));
    let Some((mut modo, mut h, mut det)) = r else {
        // De la sesión, nada nuevo; quizá de su turno o de sus subagentes.
        let distinto = antes.as_object().is_some_and(|a| !a.is_empty()) && ademas.iter().any(|(k, v)| *v != mapa(&antes[*k]));
        if distinto {
            let mut n = mapa(&antes);
            n.extend(ademas.into_iter().map(|(k, v)| (k.to_owned(), v.into())));
            sesiones.insert(id, n.into());
        }
        return distinto;
    };
    let agente = como_texto(&ev["agent_id"]);
    let trabaja = matches!(&*modo, "thinking" | "work" | "search" | "build" | "terminal" | "explore" | "plan" | "create");
    if !agente.is_empty() && de_herramienta(nombre) && trabaja {
        // Un subagente trabajando se ve aparte: Claudito sigue dirigiendo.
        let dirigia = antes["mode"] == "lead";
        h = if dirigia && !txt(&antes["tool"]).is_empty() { txt(&antes["tool"]).into() } else { "Agent".into() };
        det = if dirigia { txt(&antes["detail"]).into() } else { String::new() };
        modo = "lead".into();
    }
    if nombre == "SessionStart" && ev["source"] == "compact" && antes["detail"] == "manual" {
        modo = "idle".into(); // /compact: no hay nada más que hacer
    }
    let espera = modo == "waiting";
    let proyecto = proyecto(&como_texto(&ev["cwd"]), txt(&antes["project"]), e.casa, e.proyecto);
    let mut n = json!({"mode": modo, "tool": h, "detail": det, "project": proyecto, "agent": agente, "ts": ahora});
    // Cuándo mandaste el mensaje en el que trabaja.
    let turno = if nombre == "UserPromptSubmit" { ahora } else { num(&antes["turn"]) };
    if turno != 0.0 {
        n["turn"] = turno.into();
    }
    for (k, v) in ademas.into_iter().filter(|x| !x.1.is_empty()) {
        n[k] = v.into();
    }
    if espera {
        if nombre == "Notification" && antes["mode"] == "waiting" {
            // El recordatorio de algo que ya se sabía.
            for k in ["tool", "detail", "agent"] {
                n[k] = txt(&antes[k]).into();
            }
            n["ts"] = antes["ts"].clone();
            n["resume"] = Some(txt(&antes["resume"])).filter(|r| !r.is_empty()).unwrap_or("thinking").into();
        } else {
            // A qué volverá Claude si dices que sí.
            n["resume"] = if h.is_empty() || h == "AskUserQuestion" { "thinking" } else { modo_de(&h) }.into();
        }
    }
    sesiones.insert(id.clone(), n);
    sesiones.retain(|_, v| ahora - num(&v["ts"]) <= GUARDAR);
    estado["latest"] = id.into();
    true
}

fn uno(datos: &Path) -> Result<(), String> {
    let mut t = String::new();
    std::io::stdin().read_to_string(&mut t).map_err(|e| e.to_string())?;
    let ev: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("el suceso no se entiende: {e}"))?;
    apuntar_en(datos, &ev)
}

pub fn apuntar_en(datos: &Path, ev: &Value) -> Result<(), String> {
    let ahora = hora::ahora();
    if paso_de(ev).is_none() && !matches!(txt(&ev["hook_event_name"]), "SubagentStart" | "SubagentStop") {
        return Ok(());
    }
    fs::create_dir_all(datos).map_err(|e| e.to_string())?;
    let cerrojo = fs::OpenOptions::new().create(true).truncate(false).write(true).open(datos.join("lock")).map_err(|e| e.to_string())?;
    // Con muchas sesiones a la vez hay que esperar turno; no cuesta nada, porque Claude Code no espera a este gancho.
    let empezo = Instant::now();
    while cerrojo.try_lock().is_err() {
        if empezo.elapsed() > CERROJO {
            return Err("el cerrojo no se suelta".into());
        }
        sleep(Duration::from_millis(20));
    }
    let ruta = datos.join("state.json");
    let mut estado = archivos::json_de(&ruta);
    let (casa, p) = (rutas::casa(), std::env::var("CLAUDE_PROJECT_DIR").ok());
    if aplicar(&mut estado, ev, ahora, &Entorno { casa: &casa, proyecto: p.as_deref() }) {
        estado["updated"] = hora::ahora().into();
        rutas::escribir(&ruta, ".state-", &estado.to_string()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Lo que falle se apunta, pero nunca el suceso, que puede llevar cualquier cosa.
pub fn correr() {
    let datos = rutas::datos();
    if let Err(e) = uno(&datos) {
        let _ = fs::create_dir_all(&datos);
        archivos::apuntar(&datos.join("hook.log"), "claudito-hook", &e);
    }
}
