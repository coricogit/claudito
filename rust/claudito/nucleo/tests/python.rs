//! Lo mismo que la versión de Python, caso a caso (`ref/hacer.py`).
use claudito_nucleo::{actividad::*, colores, dia, diferencias, gancho::{self, Entorno}, gravedad, instalar, limites::*, linea, renueva, respuestas, sonidos, temporada, uso};
use comun::{actualizar::{sha256, App, Version}, tema::Color};
use serde_json::{json, Value};
use std::{collections::HashMap, path::Path, sync::LazyLock};

static REF: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("ref/python.json")).unwrap());

fn v(k: &'static str) -> &'static Vec<Value> {
    REF[k].as_array().unwrap()
}
fn t(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

/// Iguales aunque uno escriba 3 y otro 3.0.
fn igual(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => (a.as_f64().unwrap() - b.as_f64().unwrap()).abs() < 1e-4,
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| igual(a, b)),
        (Value::Object(a), Value::Object(b)) => a.len() == b.len() && a.iter().all(|(k, x)| b.get(k).is_some_and(|y| igual(x, y))),
        _ => a == b,
    }
}
#[track_caller]
fn son(a: &Value, b: &Value, que: &str) {
    assert!(igual(a, b), "{que}\n  rust   {a}\n  python {b}");
}

#[test]
fn el_gancho() {
    for (i, sec) in v("gancho").iter().enumerate() {
        let mut e = Value::Null;
        for (j, p) in sec.as_array().unwrap().iter().enumerate() {
            gancho::aplicar(&mut e, &p[1], n(&p[0]), &Entorno { casa: Path::new(r"C:\Users\nadie"), proyecto: None });
            // Sin ningún suceso que apuntar, Python no llega a crear el archivo.
            if !p[2].is_null() {
                son(&e, &p[2], &format!("{i}.{j} {}", p[1]));
            }
        }
    }
}

fn a_json(v: &Vista) -> Value {
    let c = &v.cuentas;
    json!({
        "mode": v.modo, "tool": v.herramienta, "detail": v.detalle, "project": v.proyecto, "ts": v.ts, "turn": v.turno, "session": v.sesion, "desktop": v.escritorio, "pid": v.pid, "resume": v.vuelve,
        "agents": v.agentes.iter().map(|a| json!({"id": a.id, "mode": a.modo, "detail": a.detalle, "type": a.tipo, "ts": a.ts})).collect::<Vec<_>>(),
        "stats": if c.hay() { json!({"add": c.mas, "del": c.menos, "files": c.archivos, "cmds": c.ordenes, "errs": c.errores}) } else { json!({}) },
        "tasks": if v.tareas.1 > 0 { json!({"done": v.tareas.0, "total": v.tareas.1}) } else { json!({}) },
    })
}

#[test]
fn lo_que_se_ensena() {
    for (i, sec) in v("seguidor").iter().enumerate() {
        let (mut s, mut a, mut c) = (Seguidor::default(), Avisador::nuevo(1797700000.0 - 10.0), Campanas::nuevas(1797700000.0 - 10.0));
        for (j, p) in sec.as_array().unwrap().iter().enumerate() {
            let reg: Option<Registro> = p[1].as_object().map(|r| r.iter().map(|(k, x)| (k.clone(), Viva {
                estado: t(&x["status"]).into(), desde: n(&x["since"]), escritorio: x["desktop"] == true, pid: n(&x["pid"]) as u32, proyecto: t(&x["project"]).into(), nombre: t(&x["name"]).into(),
            })).collect());
            let ahora = n(&p[2]);
            let (una, todas) = s.mirar(t(&p[0]), reg.as_ref(), ahora).unwrap();
            let q = format!("{i}.{j}");
            son(&Value::Object(todas.iter().map(|(k, v)| (k.clone(), a_json(v))).collect()), &p[4], &q);
            // Con empate de urgencia y hora puede elegir otra: el orden de las que solo están en el registro no es fijo.
            if una.sesion == t(&p[3]["session"]) {
                son(&a_json(&una), &p[3], &q);
            }
            assert_eq!((una.ts, &*una.modo), (n(&p[3]["ts"]), t(&p[3]["mode"])), "{q}");
            let (otras, mas) = grupo(&todas, &una);
            assert_eq!((otras.len(), mas as u64), (p[5].as_array().unwrap().len(), p[6].as_u64().unwrap()), "{q}");
            let mut avisos: Vec<Value> = a.mirar(&todas, ahora).into_iter().map(|(q, v, s)| json!([if q == Que::Acaba { "done" } else { "waiting" }, v.sesion, s])).collect();
            avisos.sort_by_key(|a| (t(&a[0]).to_owned(), t(&a[1]).to_owned()));
            son(&avisos.into(), &p[7], &q);
            son(&c.mirar(&todas).into_iter().map(|q| if q == Que::Acaba { "done" } else { "waiting" }).collect(), &p[8], &q);
        }
    }
    assert!(Seguidor::default().mirar("{\"a\"", None, 0.0).is_none());
}

#[test]
fn las_lineas_cambiadas() {
    for c in v("lineas") {
        let r = diferencias::cambiadas(t(&c[0]), t(&c[1]));
        assert_eq!((r.0 as u64, r.1 as u64), (c[2].as_u64().unwrap(), c[3].as_u64().unwrap()), "{c}");
    }
}

fn aviso(a: Option<Aviso>) -> Value {
    match a {
        None => Value::Null,
        Some(Aviso::Cinco { pct, en, reinicio }) => json!({"pct": pct, "at": en, "resetsAt": reinicio}),
        Some(Aviso::Semana { pct, adelanto, por_dia, reinicio }) => json!({"pct": pct, "ahead": adelanto, "perDay": por_dia, "resetsAt": reinicio}),
    }
}

#[test]
fn los_limites() {
    for c in v("limites") {
        let (mut m, ahora, l) = (muestras_de(&c[0]), n(&c[1]), Limite { pct: n(&c[2]), reinicio: c[3].as_f64() });
        son(&json!(pronostico(&m, ahora, l).map(|p| json!({"at": p.en, "beforeReset": p.antes, "perHour": p.por_hora}))), &c[5], "pronóstico");
        son(&aviso(aviso_de_cinco(&m, ahora, l, n(&c[7]))), &c[6], "aviso de 5 h");
        son(&json!(ritmo(l, ahora).map(|p| json!({"expected": p.esperado, "ahead": p.adelanto, "perDay": p.por_dia, "daysLeft": p.dias}))), &c[8], "ritmo");
        son(&aviso(aviso_de_semana(l, ahora, n(&c[10]))), &c[9], "aviso de la semana");
        apuntar(&mut m, ahora, l);
        son(&muestras_a(&m), &c[4], "muestras");
    }
    for c in v("limites_texto") {
        let uno = |k: &str| c[0][k].as_object().map(|l| Limite { pct: n(&l["percent"]), reinicio: l["resetsAt"].as_f64() });
        let l = Limites { cinco: uno("five_hour"), semana: uno("seven_day") }.a_dia(1797700000.0);
        assert_eq!(l.texto(|_| "HH".into()), t(&c[1]));
        assert_eq!(l.apurado(), c[2] == true);
        son(&l.peor().map_or(json!({}), |p| json!({"pct": p.pct, "resetsAt": p.reinicio})), &c[3], "el peor");
    }
    for c in v("encajar") {
        let lineas: Vec<String> = c[0].as_array().unwrap().iter().map(|x| t(x).into()).collect();
        assert_eq!(encajar(&lineas, 127), t(&c[1]));
    }
}

fn resumen(r: &dia::Resumen) -> Value {
    json!({"spans": r.tramos.iter().map(|t| json!({"start": t.de, "end": t.a, "mode": t.modo, "project": t.proyecto})).collect::<Vec<_>>(), "totals": r.totales.iter().map(|(m, s)| (m.clone(), json!(s))).collect::<serde_json::Map<_, _>>(), "seconds": r.segundos})
}

#[test]
fn el_dia() {
    for c in v("dia") {
        let mut d = dia::Diario::default();
        for p in c[0].as_array().unwrap() {
            d.seguir(n(&p[0]), p[1].as_array().unwrap().iter().map(|x| (t(&x[0]), t(&x[1]), t(&x[2]))));
        }
        son(&d.a_json(), &c[1], "diario");
        son(&resumen(&dia::resumen(&d, n(&c[3]))), &c[2], "resumen");
        assert_eq!(dia::Diario::de_json(&d.a_json()).tramos, d.tramos);
    }
    for c in v("medianoche") {
        assert_eq!(dia::medianoche(n(&c[0])), n(&c[1]), "{c}");
        assert_eq!(dia::fecha(n(&c[0])), t(&c[2]));
    }
}

#[test]
fn el_uso() {
    let (r, mut proyectos) = (v("uso"), uso::Proyectos::default());
    let leidas: Vec<uso::Conversacion> = r[0].as_array().unwrap().iter().map(|x| uso::leer_conversacion(t(x), &mut proyectos)).collect();
    let tk = |x: &uso::Tokens| json!({"in": x.entran, "out": x.salen, "cacheW": x.a_cache, "cacheR": x.de_cache, "msgs": x.mensajes});
    for (c, p) in leidas.iter().zip(r[1].as_array().unwrap()) {
        let mut dias = json!({});
        for (d, y, m, x) in &c.dias {
            dias[d][y][m] = tk(x);
        }
        son(&dias, &p["days"], "días");
        for (id, a, b) in &c.sesiones {
            son(&json!([a, b]), &json!([p["sessions"][id]["first"], p["sessions"][id]["last"]]), "sesión");
        }
        assert_eq!(c.sesiones.len(), p["sessions"].as_object().unwrap().len());
    }
    let (s, p) = (uso::totales(&leidas.iter().collect::<Vec<_>>(), n(&r[3])), &r[2]);
    let con = |x: &uso::Tokens, k: &str, y: Value| {
        let mut o = tk(x);
        o[k] = y;
        o
    };
    for (i, k) in ["today", "week", "month"].into_iter().enumerate() {
        son(&con(&s.periodos[i].0, "sessions", s.periodos[i].1.into()), &p["periods"][k], k);
    }
    son(&s.dias.iter().map(|d| con(&d.1, "day", d.0.clone().into())).collect(), &p["daily"], "por día");
    son(&s.proyectos.iter().map(|d| con(&d.1, "name", d.0.clone().into())).collect(), &p["projects"], "proyectos");
    son(&s.modelos.iter().map(|d| con(&d.1, "name", d.0.clone().into())).collect(), &p["models"], "modelos");
    assert_eq!(s.desde, t(&p["dataSince"]));
    let a = &p["activity"];
    son(&s.calendario.iter().map(|d| json!([d.0, d.1])).collect(), &a["calendar"].as_array().unwrap().iter().map(|d| json!([d["day"], d["out"]])).collect(), "calendario");
    son(&json!([s.racha, s.mejor]), &json!([a["streak"], a["best"]]), "racha");
    son(&s.logros.iter().map(|l| json!({"id": l.id, "value": l.valor, "goal": l.meta, "got": l.conseguido()})).collect(), &a["achievements"], "logros");
}

#[test]
fn hoy_segun_las_conversaciones() {
    let d = std::env::temp_dir().join(format!("claudito-hoy-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let ahora = n(&v("uso")[3]);
    let rutas: Vec<_> = v("uso")[0].as_array().unwrap().iter().enumerate().map(|(i, x)| {
        let r = d.join(format!("{i}.jsonl"));
        std::fs::write(&r, t(x)).unwrap();
        r
    }).collect();
    let mut p = uso::Proyectos::default();
    let hoy = dia::Conversaciones::default().hoy(&rutas, ahora, |c| p.de(c));
    std::fs::remove_dir_all(&d).unwrap();
    let orden = |x: &Value| {
        let mut x = x.as_array().unwrap().clone();
        x.sort_by_key(|s| s.to_string());
        Value::from(x)
    };
    son(&orden(&hoy.a_json()["spans"]), &orden(&REF["hoy"]["spans"]), "tramos de hoy");
}

#[test]
fn las_horas() {
    for c in v("epoca") {
        son(&json!(uso::epoca(t(&c[0]))), &c[1], t(&c[0]));
    }
    for c in v("linea") {
        assert_eq!(linea::texto(&c[0], 1797700000.0, true), t(&c[1]));
    }
}

#[test]
fn la_ropa_y_los_colores() {
    for c in v("ropa") {
        let d = (n(&c[0]) as u16, n(&c[1]) as u16);
        assert_eq!((temporada::estacion(d, t(&c[2])), temporada::fiesta(d, t(&c[2])).unwrap_or("")), (t(&c[3]), t(&c[4])), "{c}");
    }
    for (k, p) in REF["pieles"].as_object().unwrap() {
        let x = colores::de(k, Color::hex(0x0078D4));
        let h = |c: Color| format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2);
        son(&json!({"front": h(x.frente), "side": h(x.lado), "top": h(x.arriba), "bottom": h(x.abajo)}), p, k);
    }
    for (k, q) in [("done", Que::Acaba), ("waiting", Que::Espera)] {
        assert_eq!(sha256(&sonidos::wav(q)), t(&REF["sonidos"][k]));
    }
}

#[test]
fn la_gravedad() {
    for c in v("gravedad") {
        let w: gravedad::Ventanas = c[0].as_array().unwrap().iter().map(|x| (n(&x[0]) as isize, [0, 1, 2, 3].map(|i| n(&x[1][i]) as i32))).collect();
        let (x, pies) = (n(&c[1]) as i32, n(&c[2]) as i32);
        let (y, h) = gravedad::aterrizaje(&w, x, pies, 1032);
        son(&json!([y, h]), &json!([c[3], c[4]]), "aterriza");
        son(&json!(gravedad::sigue(&w, 2, x)), &c[5], "sigue");
    }
}

#[test]
fn lo_que_se_puede_aprobar() {
    for c in v("preguntas") {
        assert_eq!(respuestas::pregunta(t(&c[0]), &c[1]).map_or(Value::Null, Value::from), c[2], "{c}");
    }
}

#[test]
fn las_versiones() {
    for c in v("versiones") {
        let r = renueva::mas_nueva(t(&c[0]), Version(1, 7, 0)).map(|n| json!([n.version.to_string(), n.url, n.sha256, n.firma]));
        assert_eq!(json!(r), c[1], "{}", c[0]);
    }
    assert_eq!(App { nombre: "Claudito", archivo: "" }.texto_firmado(Version(2, 0, 0), &"ab".repeat(32)), t(&REF["firmado"]).as_bytes());
    let u = renueva::uno_mas("", Version(2, 0, 0), "2026-12-15");
    assert_eq!(u, "2.0.0:1:2026-12-15");
    assert_eq!(renueva::uno_mas(&u, Version(2, 0, 0), "2026-12-15"), "2.0.0:2:2026-12-15");
    assert_eq!((renueva::intentos(&u, Version(2, 0, 0), "2026-12-16"), renueva::intentos(&u, Version(2, 0, 1), "2026-12-15")), (0, 0));
}

#[test]
fn los_ajustes_de_claude_code() {
    let d = std::env::temp_dir().join(format!("claudito-ajustes-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let (r, cc) = (d.join("settings.json"), Path::new(r"C:\x y\claudito-cc.exe"));
    for c in v("conectar") {
        let con = |f: &dyn Fn()| {
            std::fs::write(&r, c[0].to_string()).unwrap();
            f();
            serde_json::from_str::<Value>(&std::fs::read_to_string(&r).unwrap()).unwrap()
        };
        let de = |x: &Value| serde_json::from_str::<Value>(t(x)).unwrap();
        assert_eq!(con(&|| assert!(instalar::conectar(&r, cc).unwrap())), de(&c[1]));
        assert_eq!(con(&|| instalar::desconectar(&r).unwrap()), de(&c[2]));
        assert_eq!(con(&|| instalar::poner_respuesta(true, &r, cc, &d).unwrap()), de(&c[3]));
        assert!(respuestas::puesto(&d) && instalar::con_respuestas(&r));
        assert_eq!(con(&|| instalar::poner_respuesta(false, &r, cc, &d).unwrap()), de(&c[4]));
        assert!(!respuestas::puesto(&d));
    }
    // La segunda vez no hay nada que cambiar; y lo que no se entiende, no se toca.
    std::fs::write(&r, "{}").unwrap();
    assert!(instalar::conectar(&r, cc).unwrap() && !instalar::conectar(&r, cc).unwrap());
    for malo in ["{roto", "[]", r#"{"hooks": {"Stop": 3}}"#] {
        std::fs::write(&r, malo).unwrap();
        assert!(instalar::conectar(&r, cc).is_err());
        assert_eq!(std::fs::read_to_string(&r).unwrap(), malo);
    }
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn las_vistas_por_sesion() {
    let vista = |m: &str, s: &str| Vista { modo: m.into(), sesion: s.into(), ..Default::default() };
    let d = std::env::temp_dir().join(format!("claudito-ask-{}", std::process::id()));
    std::fs::create_dir_all(d.join("ask")).unwrap();
    let id = "0123456789abcdef".repeat(2);
    let pedir = || std::fs::write(d.join("ask").join(format!("{id}.json")), json!({"session": "s", "tool": "Bash", "text": "ls", "ts": 100.0}).to_string()).unwrap();
    pedir();
    let espera = HashMap::from([("s".to_owned(), vista("waiting", "s"))]);
    let p = respuestas::actual(&d, &espera["s"], &espera, 101.0).unwrap();
    assert_eq!((&*p.id, &*p.texto), (&*id, "ls"));
    assert!(respuestas::actual(&d, &vista("waiting", "otra"), &espera, 101.0).is_none(), "solo la de la sesión que se ve");
    assert!(respuestas::responder(&d, &id, true).unwrap() && respuestas::actual(&d, &espera["s"], &espera, 101.0).is_none());
    assert!(!respuestas::responder(&d, "../../malo", true).unwrap());
    // Contestada en la terminal: se quita, pero no al momento.
    pedir();
    std::fs::remove_file(d.join("ask").join(format!("{id}.answer"))).unwrap();
    let ya = HashMap::from([("s".to_owned(), vista("terminal", "s"))]);
    assert!(respuestas::actual(&d, &ya["s"], &ya, 101.0).is_none() && d.join("ask").join(format!("{id}.json")).exists());
    assert!(respuestas::actual(&d, &ya["s"], &ya, 103.0).is_none() && !d.join("ask").join(format!("{id}.json")).exists());
    std::fs::remove_dir_all(&d).unwrap();
}
