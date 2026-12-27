//! Los límites del plan preguntados a Anthropic, para cuando ninguna línea de estado los da: la pestaña Code de la app de escritorio no la usa. Se pregunta en el
//! mismo sitio que /usage de Claude Code y con el inicio de sesión que él guarda.
//! Ese inicio de sesión solo se lee. Nunca se renueva uno caducado: eso le cambiaría la llave a Claude Code y lo dejaría fuera.
use crate::{limites::{Limite, Limites}, num, rutas, txt, uso::epoca};
use comun::red::{Fallo, Red};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const URL: &str = "https://api.anthropic.com/api/oauth/usage";
/// Con la línea de estado así de vieja, se pregunta a Anthropic; y no más a menudo que esto.
pub const VIEJA: f64 = 300.0;
const CADA: f64 = 300.0;
const TRAS_FALLO: f64 = 900.0;
/// Fallos seguidos antes de decir por qué los límites son viejos.
const FALLOS: u64 = 3;

/// La llave de Claude Code, si la hay y no ha caducado.
pub fn llave(ruta: &Path, ahora: f64) -> Option<String> {
    let v = comun::archivos::json_de(ruta);
    let o = &v["claudeAiOauth"];
    let vale = o["expiresAt"].as_f64().is_none_or(|e| e / 1000.0 > ahora + 60.0);
    o["accessToken"].as_str().filter(|t| !t.is_empty() && vale).map(str::to_owned)
}

pub fn de_respuesta(v: &Value) -> Limites {
    let uno = |k: &str| v[k]["utilization"].as_f64().map(|pct| Limite { pct, reinicio: epoca(txt(&v[k]["resets_at"])) });
    Limites { cinco: uno("five_hour"), semana: uno("seven_day") }
}

fn preguntar(llave: &str) -> Result<Value, &'static str> {
    let b = Red::nueva("claudito", 10).pedir_con(URL, &[("Authorization", &format!("Bearer {llave}")), ("anthropic-beta", "oauth-2025-04-20"), ("Content-Type", "application/json")], 1 << 20).map_err(|f| match f {
        Fallo::Estado(401 | 403) => "signin",
        Fallo::Estado(_) => "server",
        Fallo::SinRed => "offline",
    })?;
    serde_json::from_slice(&b).map_err(|_| "answer")
}

/// Por qué no hay límites nuevos: signin, server, answer u offline; y desde cuándo.
#[derive(Clone, Debug, PartialEq)]
pub struct Problema { pub que: String, pub desde: f64 }

/// Recuerda la respuesta en el disco: al volver a abrir no se pregunta otra vez.
pub struct Plan { ruta: PathBuf, pub guardado: Value }

fn a_json(l: Limites) -> Value {
    let uno = |l: Limite| json!({"percent": l.pct, "resetsAt": l.reinicio});
    let mut v = json!({});
    for (k, l) in [("five_hour", l.cinco), ("seven_day", l.semana)] {
        if let Some(l) = l {
            v[k] = uno(l);
        }
    }
    v
}

fn de_json(v: &Value) -> Limites {
    let uno = |k: &str| v[k]["percent"].as_f64().map(|pct| Limite { pct, reinicio: v[k]["resetsAt"].as_f64() });
    Limites { cinco: uno("five_hour"), semana: uno("seven_day") }
}

impl Plan {
    pub fn en(ruta: PathBuf) -> Self {
        let guardado = Some(comun::archivos::json_de(&ruta)).filter(Value::is_object).unwrap_or_else(|| json!({}));
        Self { ruta, guardado }
    }

    /// Los límites y cuándo se leyeron, preguntando otra vez si toca.
    pub fn ultimos(&mut self, ahora: f64) -> Option<(Limites, f64)> {
        self.ultimos_con(ahora, |a| llave(&rutas::de_claude().join(".credentials.json"), a), preguntar)
    }

    pub fn ultimos_con(&mut self, ahora: f64, llave: impl Fn(f64) -> Option<String>, preguntar: impl Fn(&str) -> Result<Value, &'static str>) -> Option<(Limites, f64)> {
        let g = &mut self.guardado;
        let espera = if g["failed"] == true { TRAS_FALLO } else { CADA };
        if ahora - num(&g["tried"]) >= espera {
            if let Some(k) = llave(ahora) {
                g["tried"] = ahora.into();
                match preguntar(&k) {
                    Ok(v) => {
                        g["failed"] = false.into();
                        g["limits"] = a_json(de_respuesta(&v)); // vacío en los planes sin estos límites
                        g["at"] = ahora.into();
                        g["failures"] = 0.into();
                        if let Some(o) = g.as_object_mut() {
                            o.shift_remove("problem");
                        }
                    }
                    Err(que) => {
                        g["failed"] = true.into();
                        g["failures"] = (g["failures"].as_u64().unwrap_or(0) + 1).into();
                        let desde = g["problem"]["since"].as_f64().unwrap_or(ahora);
                        g["problem"] = json!({"kind": que, "since": desde});
                    }
                }
                let _ = rutas::escribir(&self.ruta, ".plan-", &self.guardado.to_string());
            }
        }
        let l = de_json(&self.guardado["limits"]);
        l.hay().then(|| (l, num(&self.guardado["at"])))
    }

    pub fn problema(&self) -> Option<Problema> {
        let g = &self.guardado;
        (g["failures"].as_u64().unwrap_or(0) >= FALLOS && g["problem"].is_object()).then(|| Problema { que: txt(&g["problem"]["kind"]).into(), desde: num(&g["problem"]["since"]) })
    }
}

/// Los límites que se enseñan.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leidos { pub limites: Limites, pub cuando: Option<f64>, pub de_anthropic: bool }

/// Los de la línea de estado, o los de Anthropic si aquellos faltan o son más viejos.
pub fn juntar(propios: Limites, guardada: Option<f64>, de_anthropic: Option<(Limites, f64)>, ahora: f64) -> Leidos {
    match de_anthropic {
        Some((limites, en)) if !propios.hay() || guardada.is_none_or(|g| ahora - g > VIEJA && en > g) => Leidos { limites, cuando: Some(en), de_anthropic: true },
        _ => Leidos { limites: propios, cuando: guardada, de_anthropic: false },
    }
}

/// ¿Hace falta preguntarlos?
pub fn faltan(propios: Limites, guardada: Option<f64>, ahora: f64) -> bool {
    !propios.hay() || guardada.is_none_or(|g| ahora - g > VIEJA)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn l(p: f64) -> Limites {
        Limites { cinco: Some(Limite { pct: p, reinicio: None }), semana: None }
    }

    #[test]
    fn valen_los_mas_nuevos() {
        let cual = |propios, g, otros| {
            let r = juntar(propios, g, otros, 1000.0);
            (r.limites.cinco.map(|l| l.pct), r.cuando, r.de_anthropic)
        };
        assert_eq!(cual(l(1.0), Some(900.0), Some((l(2.0), 990.0))), (Some(1.0), Some(900.0), false));
        assert_eq!(cual(l(1.0), Some(600.0), Some((l(2.0), 990.0))), (Some(2.0), Some(990.0), true));
        assert_eq!(cual(l(1.0), Some(600.0), Some((l(2.0), 500.0))), (Some(1.0), Some(600.0), false));
        assert_eq!(cual(Limites::default(), Some(999.0), Some((l(2.0), 500.0))), (Some(2.0), Some(500.0), true));
        assert_eq!(cual(Limites::default(), None, None), (None, None, false));
        assert!(faltan(l(1.0), Some(600.0), 1000.0) && !faltan(l(1.0), Some(900.0), 1000.0) && faltan(Limites::default(), Some(999.0), 1000.0));
    }

    #[test]
    fn se_pregunta_lo_justo() {
        let ruta = std::env::temp_dir().join(format!("claudito-plan-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&ruta);
        let bien = |_: &str| Ok(json!({"five_hour": {"utilization": 12, "resets_at": "2026-12-26T09:49:59.5+00:00"}, "seven_day": null}));
        let mal = |_: &str| Err("signin");
        let nunca = |_: &str| -> Result<Value, &'static str> { panic!("no tocaba preguntar") };
        let k = |_| Some("k".to_owned());
        let mut p = Plan::en(ruta.clone());
        assert_eq!(p.ultimos_con(1000.0, |_| None, nunca), None);
        assert_eq!(p.ultimos_con(1000.0, k, bien).map(|x| (x.0.cinco.unwrap().pct, x.1)), Some((12.0, 1000.0)));
        // Al volver a abrir, tampoco: está en el disco.
        let mut p = Plan::en(ruta.clone());
        assert!(p.ultimos_con(1200.0, k, nunca).is_some());
        for i in 0..3 {
            assert!(p.problema().is_none());
            assert_eq!(p.ultimos_con(1300.0 + 900.0 * f64::from(i), k, mal).map(|x| x.1), Some(1000.0));
        }
        assert_eq!(p.problema(), Some(Problema { que: "signin".into(), desde: 1300.0 }));
        p.ultimos_con(9000.0, k, bien);
        assert!(p.problema().is_none());
        std::fs::remove_file(&ruta).unwrap();
    }

    #[test]
    fn la_llave_caducada_no_se_usa() {
        let ruta = std::env::temp_dir().join(format!("claudito-llave-{}.json", std::process::id()));
        std::fs::write(&ruta, json!({"claudeAiOauth": {"accessToken": "x", "expiresAt": 2_000_000}}).to_string()).unwrap();
        assert_eq!(llave(&ruta, 1000.0).as_deref(), Some("x"));
        assert_eq!(llave(&ruta, 1950.0), None);
        std::fs::remove_file(&ruta).unwrap();
        assert_eq!(llave(&ruta, 0.0), None);
    }
}
