//! Lo que dice Claudito: su frase, las líneas de debajo y lo que pide.
use crate::textos::*;
use claudito_nucleo::{actividad::Vista, limites::Limite, respuestas::Peticion};

pub fn descansa(m: &str) -> bool {
    matches!(m, "idle" | "sleep" | "done")
}

/// Todo lo que se escribe a su alrededor.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Letrero {
    /// El modo que se enseña: sin plan que gastar, duerme hasta que se reinicie.
    pub modo: String,
    pub frase: String,
    pub debajo: Vec<String>,
    /// La orden, el archivo o la búsqueda por la que espera.
    pub pide: String,
    /// Se puede contestar desde aquí.
    pub contestar: bool,
    /// El resumen de lo hecho, en un cartel de madera.
    pub resumen: bool,
    pub sin_plan: bool,
}

fn etiqueta(v: &Vista) -> String {
    let d = &*v.detalle;
    let con_o_sin = |k: &str| if d.is_empty() { t(&format!("di.{k}Plain")).into() } else { con(&format!("di.{k}"), &[d]) };
    match &*v.modo {
        m @ ("build" | "terminal" | "search" | "explore" | "lead" | "create") => con_o_sin(m),
        "work" if v.herramienta.is_empty() => t("di.workPlain").into(),
        "work" => con("di.work", &[&v.herramienta]),
        "waiting" => espera(v),
        m @ ("wake" | "thinking" | "plan" | "compact" | "oops" | "done" | "idle") => t(&format!("di.{m}")).into(),
        _ => t("di.sleep").into(),
    }
}

/// Si espera un permiso, qué quiere hacer; si no, solo que te necesita.
fn espera(v: &Vista) -> String {
    if v.detalle.is_empty() || v.herramienta.is_empty() {
        return t("di.waiting").into();
    }
    let k = match &*v.vuelve {
        "build" => "di.askBuild",
        "terminal" => "di.askTerminal",
        "search" => "di.askSearch",
        "explore" => "di.askExplore",
        "lead" => "di.askLead",
        "create" => "di.askCreate",
        _ => return con("di.askTool", &[&v.herramienta]),
    };
    t(k).into()
}

pub fn hacer(v: &Vista, limite: Option<Limite>, peticion: Option<&Peticion>, ahora: f64) -> Letrero {
    let vuelve = limite.filter(|l| l.pct >= 100.0).and_then(|l| l.reinicio).filter(|r| *r > ahora);
    let sin_plan = vuelve.is_some();
    if let Some(r) = vuelve.filter(|_| descansa(&v.modo)) {
        return Letrero { modo: "sleep".into(), frase: t("di.limitReached").into(), debajo: vec![con("di.backAt", &[&hora(r, r)])], sin_plan, ..Default::default() };
    }
    let c = v.cuentas;
    let resumen = v.modo == "done" && c.hay();
    let contestar = v.modo == "waiting" && peticion.is_some();
    let pide = match peticion {
        Some(p) if contestar => p.texto.clone(),
        _ if v.modo == "waiting" && !v.herramienta.is_empty() => v.detalle.clone(),
        _ => String::new(),
    };
    let frase = if resumen && v.turno > 0.0 { con("di.doneIn", &[&dura(v.ts - v.turno, false)]) } else { etiqueta(v) };
    let mut debajo = vec![];
    if resumen {
        let n = |x: u64| x.to_string();
        if c.archivos + c.mas + c.menos > 0 {
            debajo.push(con(if c.archivos == 1 { "di.summaryFile" } else { "di.summaryLines" }, &[&n(c.mas), &n(c.menos), &n(c.archivos)]));
        }
        if c.ordenes + c.errores > 0 {
            debajo.push(con("di.summaryCmds", &[&n(c.ordenes), &n(c.errores)]));
        }
    } else if !v.proyecto.is_empty() && v.modo != "sleep" && pide.is_empty() {
        // Con lo que pide a la vista no cabe más: el proyecto lo dice el aviso.
        debajo.push(if v.agentes.len() > 1 { format!("{} · {}", v.proyecto, con("di.agents", &[&v.agentes.len().to_string()])) } else { v.proyecto.clone() });
        let todas = v.tareas.1.min(60);
        if todas > 1 && !descansa(&v.modo) && v.modo != "wake" {
            debajo.push(con("di.tasks", &[&(v.tareas.0 + 1).min(todas).to_string(), &todas.to_string()]));
        }
    }
    Letrero { modo: v.modo.clone(), frase, debajo, pide, contestar, resumen, sin_plan }
}

/// Lo que solo se enseña, no lo que se aprueba: si es largo, sin su parte del medio.
pub fn recortar(s: &str, max: usize) -> String {
    let n = s.chars().count();
    if n <= max {
        return s.into();
    }
    let a = max.saturating_sub(1).div_ceil(2);
    let b = max.saturating_sub(1) / 2;
    s.chars().take(a).chain(['…']).chain(s.chars().skip(n - b)).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use claudito_nucleo::actividad::Cuentas;

    fn vista(modo: &str) -> Vista {
        Vista { modo: modo.into(), proyecto: "app".into(), ts: 200.0, turno: 100.0, ..Default::default() }
    }

    #[test]
    fn cada_modo_dice_algo() {
        for m in ["wake", "thinking", "build", "terminal", "search", "explore", "lead", "plan", "create", "work", "compact", "waiting", "oops", "done", "idle", "sleep"] {
            for d in ["", "algo"] {
                let l = hacer(&Vista { detalle: d.into(), herramienta: d.into(), ..vista(m) }, None, None, 0.0);
                assert!(!l.frase.is_empty() && l.modo == m, "{m}");
            }
        }
    }

    #[test]
    fn el_permiso_se_ensena_entero() {
        let v = Vista { herramienta: "Bash".into(), detalle: "corto".into(), vuelve: "terminal".into(), ..vista("waiting") };
        let p = Peticion { id: "1".into(), herramienta: "Bash".into(), texto: "x".repeat(500) };
        let l = hacer(&v, None, Some(&p), 0.0);
        assert!(l.contestar && l.pide == p.texto && l.debajo.is_empty() && l.frase == t("di.askTerminal"));
        assert_eq!(hacer(&v, None, None, 0.0).pide, "corto");
        assert!(!hacer(&vista("build"), None, Some(&p), 0.0).contestar);
    }

    #[test]
    fn el_resumen_y_las_tareas() {
        let c = Cuentas { mas: 3, menos: 1, archivos: 1, ordenes: 2, errores: 0 };
        let l = hacer(&Vista { cuentas: c, ..vista("done") }, None, None, 0.0);
        assert!(l.resumen && l.frase == con("di.doneIn", &["1 min"]) && l.debajo.len() == 2);
        let l = hacer(&Vista { tareas: (3, 7), ..vista("build") }, None, None, 0.0);
        assert_eq!(l.debajo, ["app".to_owned(), con("di.tasks", &["4", "7"])]);
        assert_eq!(hacer(&Vista { tareas: (3, 7), ..vista("idle") }, None, None, 0.0).debajo.len(), 1);
    }

    #[test]
    fn sin_plan_duerme() {
        let l = Some(Limite { pct: 100.0, reinicio: Some(500.0) });
        assert_eq!(hacer(&vista("idle"), l, None, 100.0).modo, "sleep");
        let trabajando = hacer(&vista("build"), l, None, 100.0);
        assert!(trabajando.modo == "build" && trabajando.sin_plan);
        assert!(!hacer(&vista("idle"), l, None, 600.0).sin_plan);
    }

    #[test]
    fn se_recorta_por_el_medio() {
        assert_eq!(recortar("abcdefghij", 7), "abc…hij");
        assert_eq!(recortar("ñandú", 5), "ñandú");
    }
}
