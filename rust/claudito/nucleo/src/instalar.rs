//! Conectar Claudito con Claude Code: los ganchos y la línea de estado en settings.json, sin tocar lo demás que haya.
use crate::{ajustes::{self, Ajustes}, respuestas, rutas, txt};
use comun::registro;
use serde_json::{json, Value};
use std::{fs, path::{Path, PathBuf}};

const SUCESOS: [&str; 12] = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "PostToolUseFailure", "PermissionRequest", "Notification", "Stop", "SessionEnd", "SubagentStart", "SubagentStop", "PreCompact"];
// También los de la versión de Python, que se llamaban con guion bajo.
const GANCHO: [&str; 2] = ["claudito-hook", "claudito_hook"];
const LINEA: [&str; 2] = ["claudito-statusline", "claudito_statusline"];
const RESPUESTA: [&str; 2] = ["claudito-answer", "claudito_answer"];

/// Para arrancar con Windows, de esta copia. El nombre es el de la versión de Python, que así queda sustituida.
pub fn poner_arranque(si: bool) {
    let exe = programa().with_file_name("Claudito.exe");
    registro::poner_arranque(&ajustes::nombre(), si.then(|| format!("\"{}\"", exe.display())).as_deref());
}

pub fn arranca() -> bool {
    registro::arranca(&ajustes::nombre())
}

pub fn ajustes_de_claude() -> PathBuf {
    rutas::de_claude().join("settings.json")
}

/// claudito-cc.exe, al lado de este programa.
pub fn programa() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("claudito-cc.exe")
}

/// Con barras normales, que valen en cmd y en el Git Bash que usa Claude Code.
fn orden(cc: &Path, que: &str) -> String {
    format!("\"{}\" {que}", cc.to_string_lossy().replace('\\', "/"))
}

fn nuestra(h: &Value, nombres: &[&str]) -> bool {
    nombres.iter().any(|n| txt(&h["command"]).contains(n))
}

/// Lo que no se entiende no se toca.
pub fn leer(ruta: &Path) -> Result<Value, String> {
    let t = match fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!({})),
        Err(e) => return Err(format!("{}: {e}", ruta.display())),
    };
    let v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("{} no es JSON ({e}): no se toca", ruta.display()))?;
    if v.is_object() { Ok(v) } else { Err(format!("{} no es un objeto JSON: no se toca", ruta.display())) }
}

/// Con copia del anterior en settings.json.claudito-backup.
fn guardar(ruta: &Path, v: &Value) -> Result<(), String> {
    let hacer = || {
        if ruta.exists() {
            fs::copy(ruta, ruta.with_file_name("settings.json.claudito-backup"))?;
        }
        rutas::escribir(ruta, ".claudito-", &(serde_json::to_string_pretty(v)? + "\n"))
    };
    hacer().map_err(|e| format!("{}: {e}", ruta.display()))
}

fn quitar(v: &mut Value, nombres: &[&str]) {
    let Some(h) = v.get_mut("hooks").and_then(Value::as_object_mut) else { return };
    let mut quito = false;
    for grupos in h.values_mut().filter_map(Value::as_array_mut) {
        grupos.retain_mut(|g| {
            let Some(d) = g.get_mut("hooks").and_then(Value::as_array_mut) else { return true };
            let antes = d.len();
            d.retain(|x| !nuestra(x, nombres));
            quito |= d.len() != antes;
            d.len() == antes || !d.is_empty()
        });
    }
    if quito {
        h.retain(|_, g| g.as_array().is_none_or(|g| !g.is_empty()));
        if h.is_empty() {
            v.as_object_mut().expect("objeto").shift_remove("hooks");
        }
    }
}

fn anadir(v: &mut Value, suceso: &str, gancho: Value) -> Result<(), String> {
    let mal = || format!("los ganchos de {suceso} no están como se esperaba: no se toca");
    let h = v.as_object_mut().expect("objeto").entry("hooks").or_insert_with(|| json!({})).as_object_mut().ok_or_else(mal)?;
    h.entry(suceso).or_insert_with(|| json!([])).as_array_mut().ok_or_else(mal)?.push(json!({"hooks": [gancho]}));
    Ok(())
}

fn responde(v: &Value) -> bool {
    v["hooks"]["PermissionRequest"].as_array().into_iter().flatten().any(|g| g["hooks"].as_array().into_iter().flatten().any(|h| nuestra(h, &RESPUESTA)))
}

/// Este no es «async»: Claude Code lee lo que contesta, y mientras pregunta en la terminal.
fn con_respuesta(v: &mut Value, cc: &Path) -> Result<(), String> {
    anadir(v, "PermissionRequest", json!({"type": "command", "command": orden(cc, RESPUESTA[0]), "timeout": 600}))
}

/// Los ganchos, la línea de estado (si no hay otra) y, si ya estaba, la respuesta a los permisos, con las rutas de esta copia.
pub fn conectar(ruta: &Path, cc: &Path) -> Result<bool, String> {
    let antes = leer(ruta)?;
    let mut v = antes.clone();
    quitar(&mut v, &GANCHO);
    if responde(&v) {
        quitar(&mut v, &RESPUESTA);
        con_respuesta(&mut v, cc)?;
    }
    for s in SUCESOS {
        anadir(&mut v, s, json!({"type": "command", "command": orden(cc, GANCHO[0]), "async": true, "timeout": 5}))?;
    }
    if txt(&v["statusLine"]["command"]).is_empty() || nuestra(&v["statusLine"], &LINEA) {
        v["statusLine"] = json!({"type": "command", "command": orden(cc, LINEA[0])});
    }
    let cambia = v != antes;
    if cambia {
        guardar(ruta, &v)?;
    }
    Ok(cambia)
}

pub fn desconectar(ruta: &Path) -> Result<(), String> {
    let antes = leer(ruta)?;
    let mut v = antes.clone();
    for n in [GANCHO, RESPUESTA] {
        quitar(&mut v, &n);
    }
    if nuestra(&v["statusLine"], &LINEA) {
        v.as_object_mut().expect("objeto").shift_remove("statusLine");
    }
    if v == antes { Ok(()) } else { guardar(ruta, &v) }
}

/// Que se pueda responder a los permisos desde Claudito: su gancho y el interruptor que él mira.
pub fn poner_respuesta(si: bool, ruta: &Path, cc: &Path, datos: &Path) -> Result<(), String> {
    let antes = leer(ruta)?;
    let mut v = antes.clone();
    quitar(&mut v, &RESPUESTA);
    if si {
        con_respuesta(&mut v, cc)?;
    }
    if v != antes {
        guardar(ruta, &v)?;
    }
    respuestas::poner(datos, si).map_err(|e| e.to_string())
}

pub fn con_respuestas(ruta: &Path) -> bool {
    leer(ruta).is_ok_and(|v| responde(&v))
}

/// Para el instalador: `--install [--autostart on|off|keep]`, `--uninstall [--purge]` o `--answer on|off`; `--log <archivo>` deja dicho lo que falle.
pub fn correr(a: &[String]) -> i32 {
    let tras = |x: &str| a.iter().skip_while(|y| *y != x).nth(1).map(String::as_str);
    let lleva = |x: &str| a.iter().any(|y| y == x);
    let (ruta, cc) = (ajustes_de_claude(), programa());
    let r = if lleva("--install") {
        match tras("--autostart") {
            Some("on") => poner_arranque(true),
            Some("off") => poner_arranque(false),
            // Al actualizar se respeta, pero con el programa de ahora: puede que apuntara al de Python.
            Some("keep") if arranca() => poner_arranque(true),
            _ => {}
        }
        conectar(&ruta, &cc).map(drop)
    } else if lleva("--uninstall") {
        poner_arranque(false);
        if lleva("--purge") {
            let _ = fs::remove_dir_all(rutas::datos());
            Ajustes::default().borrar();
        }
        desconectar(&ruta)
    } else if let Some(x) = tras("--answer") {
        poner_respuesta(x == "on", &ruta, &cc, &rutas::datos())
    } else {
        Err("claudito-cc: --install | --uninstall | --answer on|off".into())
    };
    if let Err(e) = &r {
        eprintln!("{e}");
        if let Some(l) = tras("--log") {
            let _ = fs::write(l, e);
        }
    }
    i32::from(r.is_err())
}
