//! La línea de estado de Claude Code: guarda lo que le pasa (modelo, contexto, límites del plan) para el panel, y escribe una línea corta.
use crate::{num, rutas, txt};
use comun::hora;
use serde_json::Value;
use std::{fs, io::Read, path::Path, time::Duration};

fn en_espanol() -> bool {
    ["LC_ALL", "LC_TIME", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|x| !x.is_empty())).map_or_else(comun::ventana::en_espanol, |v| v.starts_with("es"))
}

/// Cuándo se reinicia, en hora local: «02:10», o «mar 12:00» si falta más de un día.
fn reinicio(limite: &Value, ahora: f64, es: bool) -> String {
    let Some(en) = limite["resets_at"].as_f64().filter(|t| *t > ahora) else { return String::new() };
    let l = hora::local(en);
    if en - ahora < 86400.0 {
        return format!(" ({})", l.hhmm());
    }
    let dias = if es { ["lun", "mar", "mié", "jue", "vie", "sáb", "dom"] } else { ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] };
    format!(" ({} {})", dias[l.semana], l.hhmm())
}

pub fn texto(d: &Value, ahora: f64, es: bool) -> String {
    let mut v = vec![];
    v.extend(Some(txt(&d["model"]["display_name"]).to_owned()).filter(|m| !m.is_empty()));
    v.extend(d["context_window"]["used_percentage"].as_f64().map(|p| format!("ctx {p:.0}%")));
    for (k, nombre) in [("five_hour", "5h"), ("seven_day", "7d")] {
        let l = &d["rate_limits"][k];
        v.extend(l["used_percentage"].as_f64().map(|p| format!("{nombre} {p:.0}%{}", reinicio(l, ahora, es))));
    }
    if v.is_empty() { "Claudito".into() } else { v.join(" · ") }
}

pub fn guardar(datos: &Path, d: &Value) {
    // Lo que dejaron otras que Claude Code paró a medias.
    for f in fs::read_dir(datos).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with(".statusline-")) {
        if f.metadata().and_then(|m| m.modified()).is_ok_and(|m| m.elapsed().is_ok_and(|e| e > Duration::from_secs(60))) {
            let _ = fs::remove_file(f.path());
        }
    }
    let _ = rutas::escribir(&datos.join("statusline.json"), ".statusline-", &d.to_string());
}

pub fn correr() {
    let mut t = String::new();
    let _ = std::io::stdin().read_to_string(&mut t);
    let Some(mut d) = serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok().filter(Value::is_object) else { return println!("Claudito") };
    let ahora = hora::ahora();
    println!("{}", texto(&d, ahora, en_espanol()));
    d["_saved"] = ahora.into();
    debug_assert!(num(&d["_saved"]) > 0.0);
    guardar(&rutas::datos(), &d);
}
