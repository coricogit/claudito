//! Claudito y su panel dibujados en memoria, con datos de mentira: `--muestra <carpeta>`.
use crate::{escena::{Aspecto, Escena}, icono::{self, Cara, Humor}, letrero, trabajo::Uso, vista::{self, Elegido, Marcha}, Datos, Panel};
use claudito_nucleo::{actividad::{Agente, Cuentas, Vista}, colores, dia::{Diario, Tramo}, limites::{Limite, Limites}, plan::{Leidos, Problema}, respuestas::Peticion, uso::{Cuenta, Logro, Sesion, Tokens, Totales}};
use comun::{hora::ahora, tema::{self, Color, Omarchy}};
use slint::ComponentHandle;
use std::path::Path;

fn v(modo: &str, herramienta: &str, detalle: &str, proyecto: &str) -> Vista {
    Vista { modo: modo.into(), herramienta: herramienta.into(), detalle: detalle.into(), proyecto: proyecto.into(), sesion: proyecto.into(), ts: 100.0, turno: 1.0, ..Default::default() }
}

fn escenas(carpeta: &Path, camara: &marco::muestra::Camara, aspecto: tema::Aspecto, delante: &str) {
    let espera = Vista { vuelve: "terminal".into(), ..v("waiting", "Bash", "Ver los cambios", "corico-rust") };
    let larga = "git log --oneline --graph --all\n".repeat(11) + &"x".repeat(140);
    let a = |id: &str, m: &str| Agente { id: id.into(), modo: m.into(), ..Default::default() };
    #[allow(clippy::type_complexity)]
    let casos: Vec<(&str, Vista, Vec<Vista>, usize, Option<&str>, Option<f64>, Aspecto, f32)> = vec![
        ("editando", Vista { tareas: (3, 7), ..v("build", "Edit", "escena.rs", "corico-rust") }, vec![], 0, None, None, Aspecto { gorro: "christmas".into(), traje: "christmas".into(), ..Default::default() }, 1.0),
        ("grupo", Vista { agentes: vec![a("1", "search"), a("2", "terminal"), a("3", "explore"), a("4", "build")], ..v("lead", "Agent", "buscar los usos", "corico-rust") }, vec![Vista { vuelve: "build".into(), ..v("waiting", "", "", "minipantalla") }, v("thinking", "", "", "web"), v("idle", "", "", "notas")], 2, None, Some(85.0), Aspecto { piel: colores::de("kanagawa", Color::hex(0)), ..Default::default() }, 1.0),
        ("permiso", espera.clone(), vec![], 0, Some("git diff --stat HEAD~3 -- claudito/app/src && ./c.sh test -p claudito-nucleo"), None, Aspecto::default(), 1.0),
        ("permiso-largo", espera.clone(), vec![], 0, Some(&larga), None, Aspecto { tamano: 2, ..Default::default() }, 1.25),
        ("permiso-clasico", espera, vec![], 0, Some("git diff --stat HEAD~3"), None, Aspecto { bocadillo: false, ..Default::default() }, 1.0),
        ("resumen", Vista { cuentas: Cuentas { mas: 120, menos: 14, archivos: 5, ordenes: 9, errores: 1 }, ..v("done", "", "", "corico-rust") }, vec![], 0, None, None, Aspecto::default(), 1.5),
        ("clasico", v("terminal", "Bash", "compilar la app entera", "corico-rust"), vec![], 0, None, None, Aspecto { bocadillo: false, tamano: 2, ..Default::default() }, 1.0),
        ("duerme", Vista::default(), vec![], 0, None, None, Aspecto { traje: "winter".into(), gorro: "winter".into(), ..Default::default() }, 1.0),
        ("sin-plan", v("idle", "", "", "corico-rust"), vec![], 0, None, Some(100.0), Aspecto::default(), 1.0),
    ];
    for (nombre, vista, otras, mas, pide, limite, asp, escala) in casos {
        let e = Escena::nueva(asp, |_| {});
        let p = pide.map(|t| Peticion { id: "1".into(), herramienta: "Bash".into(), texto: t.into() });
        let l = letrero::hacer(&vista, limite.map(|pct| Limite { pct, reinicio: Some(9e9) }), p.as_ref(), 100.0);
        marco::vestir!(&e.w, crate::Tema, aspecto);
        e.poner(&vista, l, limite, otras, mas, p);
        e.w.show().expect("show");
        let w = camara.ultima();
        let medida = e.sin_ventana(escala, 12);
        let detras = image::RgbImage::from_fn((medida.0 * escala) as u32 + 2, (medida.1 * escala) as u32 + 2, |x, y| image::Rgb([(60 + x / 12) as u8, (90 + y / 9) as u8, 130]));
        camara.foto_de(&w, Some(&detras), &carpeta.join(format!("{delante}{nombre}.png")), escala, || medida);
    }
}

fn tk(n: u64) -> Tokens {
    Tokens { entran: n / 9, salen: n, a_cache: n * 3, de_cache: n * 40, mensajes: n / 700 }
}

fn mentira(a: f64) -> (Uso, Diario) {
    let dia = |i: usize| claudito_nucleo::dia::fecha(a - 86400.0 * i as f64);
    let cuanto = |i: usize| ((i * 7919 + 13) % 11) as u64 * 9000 * u64::from(i % 6 != 4);
    let logro = |id, valor, meta| Logro { id, valor, meta };
    let u = Uso {
        cuenta: Cuenta { correo: "alguien@example.com".into(), plan: "max".into(), hasta: Some((a * 1000.0) as i64 + 3_000_000_000) },
        sesion: Some(Sesion { cuando: Some(a - 20.0), nombre: "Pasar Claudito a Rust".into(), modelo: "Opus 5.6".into(), version: "3.1.0".into(), proyecto: "corico-rust".into(), contexto: Some(42.0), contexto_max: Some(1e6), coste: Some(12.3), ms: Some(9.6e6), ms_generando: Some(4.1e6), mas: 2310, menos: 145 }),
        leidos: Leidos { limites: Limites { cinco: Some(Limite { pct: 61.0, reinicio: Some(a + 7200.0) }), semana: Some(Limite { pct: 72.0, reinicio: Some(a + 260_000.0) }) }, cuando: Some(a - 400.0), de_anthropic: false },
        problema: Some(Problema { que: "server".into(), desde: a - 4000.0 }),
        totales: Totales {
            periodos: [(tk(84_000), 3), (tk(610_000), 14), (tk(2_300_000), 51)], dias: (0..30).rev().map(|i| (dia(i), tk(cuanto(i)))).collect(), desde: dia(11),
            proyectos: vec![("corico-rust".into(), tk(1_400_000)), ("un proyecto con un nombre larguísimo que no cabe".into(), tk(600_000)), ("notas".into(), tk(90_000))], modelos: vec![("claude-opus-5-6".into(), tk(2_000_000)), ("claude-haiku-5-5".into(), tk(300_000))],
            calendario: (0..140).rev().map(|i| (dia(i), cuanto(i))).collect(), racha: 4, mejor: 19,
            logros: vec![logro("streak7", 19.0, 7.0), logro("million", 2.3e6, 1e6), logro("sessions100", 51.0, 100.0), logro("nightOwl", 0.0, 1.0), logro("marathon", 9000.0, 10800.0)],
        },
        ..Default::default()
    };
    let mut t = a - 5.0 * 3600.0;
    let modos = ["thinking", "search", "build", "terminal", "thinking", "explore", "lead", "build", "create", "terminal"];
    let tramos = (0..30).map(|i| {
        let de = t + (i % 7) as f64 * 60.0;
        t = de + 120.0 + (i * 53 % 9) as f64 * 70.0;
        Tramo { de, a: t, modo: modos[i % 10].into(), proyecto: "corico-rust".into(), sesion: "s".into() }
    }).collect();
    (u, Diario { fecha: claudito_nucleo::dia::fecha(a), tramos, abiertas: Default::default() })
}

pub fn hacer(carpeta: &Path) {
    std::fs::create_dir_all(carpeta).expect("carpeta");
    let camara = marco::muestra::Camara::nueva();
    let a = ahora();
    let (u, diario) = mentira(a);
    let hoy = claudito_nucleo::dia::resumen(&diario, a);
    let m = Marcha::nueva(u.leidos.limites, &[(a - 1500.0, 40.0, u.leidos.limites.cinco.and_then(|c| c.reinicio)), (a - 10.0, 61.0, u.leidos.limites.cinco.and_then(|c| c.reinicio))], a);
    let o = Omarchy { fondo: Color::hex(0x1A1B26), texto: Color::hex(0xC0CAF5), tenue: Color::hex(0x8A91B0), acento: Color::hex(0x7AA2F7), bien: Color::hex(0x9ECE6A), ojo: Color::hex(0xE0AF68), mal: Color::hex(0xF7768E) };
    let omarchy = tema::Aspecto { apps_claras: false, barra_clara: false, enfasis: o.acento, omarchy: Some(o) };
    escenas(carpeta, &camara, tema::Aspecto { omarchy: None, ..omarchy }, "");
    escenas(carpeta, &camara, omarchy, "om-");
    let cara = Cara { humor: Humor::Feliz, gorro: "winter".into(), traje: "winter".into(), piel: colores::CORAL, llama: false, parpadea: false };
    for (nombre, uso, clara, pestana, escala) in [("om-panel", &u, false, 0, 1.0), ("om-actividad", &u, false, 1, 1.0), ("om-vacio", &Uso::default(), false, 0, 1.0), ("panel", &u, false, 0, 1.0), ("panel-claro", &u, true, 0, 1.0), ("actividad", &u, false, 1, 1.0), ("actividad-clara", &u, true, 1, 1.25), ("panel-vacio", &Uso::default(), false, 0, 1.0), ("actividad-vacia", &Uso::default(), true, 1, 1.0)] {
        let vacio = uso.sesion.is_none();
        let w = Panel::new().expect("panel");
        vista::preparar(&w);
        let tinta = vista::vestir(&w, if nombre.starts_with("om-") { omarchy } else { tema::Aspecto { apps_claras: clara, barra_clara: clara, omarchy: None, ..omarchy } }, colores::CORAL.frente);
        w.window().dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: escala });
        w.set_pestana(pestana);
        let (m, hoy) = if vacio { Default::default() } else { (m, hoy.clone()) };
        vista::pintar(&w, uso, &m, &hoy, Elegido { periodo: 1, con_correo: false }, a, &tinta);
        let d = w.global::<Datos>();
        d.set_haciendo("Editando escena.rs".into());
        d.set_cara(icono::imagen(&icono::puntos(&cara)));
        d.set_icono(icono::grande(&cara));
        w.set_dentro(true);
        w.show().expect("show");
        camara.foto(&carpeta.join(format!("{nombre}.png")), escala, || (420.0, w.get_alto()));
    }
    let (filas, _) = crate::app::renglones_de(&claudito_nucleo::ajustes::Ajustes::default(), &crate::app::DelMenu { corto: true, uso: "72 %".into(), contesta: Some(true), arranca: Some(true), renueva: true });
    let dentro = |v: &[marco::menu::Renglon], i: usize| if let marco::menu::Que::Mas(d) = &v[i].que { d.clone() } else { vec![] };
    let aspecto = dentro(&filas, 3);
    let menus = [("om-menu", "", filas.clone()), ("om-menu-ropa", "Ropa", dentro(&aspecto, 3)), ("om-menu-avisos", "Avisos", dentro(&filas, 4)), ("om-menu-esconderse", "Esconderse", dentro(&filas, 5)), ("om-menu-mas", "Más", dentro(&filas, 6)), ("om-menu-aspecto", "Aspecto", aspecto)];
    for (nombre, titulo, filas) in menus {
        let w = crate::VentanaMenu::new().expect("el menú");
        marco::vestir!(&w, crate::Tema, omarchy);
        w.set_icono(icono::grande(&cara));
        w.set_titulo("Claudito".into());
        w.set_estado("Editando escena.rs".into());
        w.set_dentro(titulo.into());
        w.set_filas(crate::app::renglones(&filas));
        w.set_alto_filas(marco::menu::alto(&filas));
        w.set_elegida(0);
        w.show().expect("show");
        camara.foto(&carpeta.join(format!("{nombre}.png")), 1.0, || (w.get_ancho(), w.get_alto()));
    }
}
