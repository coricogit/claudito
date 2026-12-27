//! La app: mira qué hace Claude Code, se lo da a la escena, y lleva el icono de la bandeja, el panel de uso, los avisos y las actualizaciones.
use crate::{escena::{Aspecto, Escena, Pide}, icono::{self, Cara, Humor}, letrero, tecla::Tecla, textos::*, trabajo::{Trabajo, Uso}, ventana, vista::{self, Elegido, Marcha, Tinta}, Datos, Panel};
use claudito_nucleo::{actividad::{self, Avisador, Campanas, Que, Seguidor, Vista}, ajustes::Ajustes, colores, dia::{self, Diario}, foco, instalar, limites::{self, Aviso, Muestra}, pantalla::{DeWindows, Tapado, Ventanas}, renueva, respuestas, rutas, sonidos, temporada};
use comun::{actualizar::Version, archivos, bandeja::*, hora::ahora, tema, ventana as win};
use marco::menu::Renglon;
use serde_json::json;
use slint::{ComponentHandle, Timer, TimerMode};
use std::{cell::{Cell, RefCell}, collections::HashMap, fs, path::PathBuf, rc::Rc, sync::atomic::{AtomicBool, Ordering}, time::{Duration, Instant}};
use windows_sys::Win32::{Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONEAREST}, Foundation::POINT};

const TAMANOS: [(&str, i32); 3] = [("small", 2), ("medium", 3), ("large", 4)];
const WEB: &str = "https://claude.ai/settings/usage";
/// Con una actualización lista, cuántas miradas seguidas (cada 15 s) tiene que estar todo tranquilo.
const TRANQUILAS: u32 = 4;

marco::menu_propio!();

/// Lo que hace cada línea del menú.
#[derive(Clone, Debug, PartialEq)]
pub enum Accion { Uso, Tamano(&'static str), Piel(&'static str), Rotulo(&'static str), Ropa(&'static str), Cambia(&'static str, bool), Contestar(bool), Arranque(bool), Salir }

struct Lo {
    uso: Uso,
    marcha: Marcha,
    muestras: Vec<Muestra>,
    diario: Diario,
    vista: Vista,
    vistas: HashMap<String, Vista>,
    letrero: letrero::Letrero,
    ropa: (String, String),
    piel: colores::Piel,
    elegido: Elegido,
    publicado: String,
    icono: Option<(Cara, String)>,
    seguidor: Seguidor,
    avisador: Avisador,
    campanas: Campanas,
    acciones: Vec<Accion>,
}

pub struct App {
    escena: Rc<Escena>,
    panel: Panel,
    marco: marco::Panel,
    menu_suyo: Rc<MenuPropio>,
    bandeja: RefCell<Option<Bandeja>>,
    ajustes: Ajustes,
    datos: PathBuf,
    trabajo: Trabajo,
    lo: RefCell<Lo>,
    tapado: RefCell<Tapado>,
    esta_tapado: Cell<bool>,
    callado: Cell<bool>,
    aspecto: Cell<tema::Aspecto>,
    tinta: Cell<Option<Tinta>>,
    tecla: RefCell<Option<Tecla>>,
    de_aviso: RefCell<String>,
    menu_en: Cell<Option<Instant>>,
    diario_en: Cell<f64>,
    diario_sucio: Cell<bool>,
    lista: RefCell<Option<renueva::Lista>>,
    tranquilas: Cell<u32>,
    relojes: [Timer; 9],
}

thread_local! { static APP: RefCell<Option<Rc<App>>> = const { RefCell::new(None) }; }

fn luego(f: impl FnOnce(&Rc<App>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        let app = APP.with_borrow(Clone::clone);
        if let Some(a) = app {
            f(&a);
        }
    });
}

pub fn apuntar(texto: &str) {
    archivos::apuntar(&rutas::datos().join("claudito.log"), "claudito", texto);
}

fn de_desarrollo() -> bool {
    std::env::current_exe().is_ok_and(|e| e.components().any(|c| c.as_os_str() == "target"))
}

/// La carpeta de una copia instalada: solo esas se actualizan.
fn instalada() -> Option<PathBuf> {
    let d = std::env::current_exe().ok()?.parent()?.to_owned();
    (!de_desarrollo() && d.join("unins000.exe").is_file()).then_some(d)
}

fn version() -> Version {
    Version::de_etiqueta(concat!("v", env!("CARGO_PKG_VERSION"))).expect("versión")
}

/// Una copia de prueba (CLAUDITO_PROFILE) va al lado de la buena.
fn nombre_de(que: &str) -> String {
    format!("Claudito.{que}{}", std::env::var("CLAUDITO_PROFILE").unwrap_or_default())
}

pub fn cerrar_la_abierta() {
    if win::llamar(&nombre_de("Quit")) {
        win::libre(&nombre_de("SingleInstance"), 10_000);
    }
}

/// app.lock dice quién es el Claudito abierto, como en la versión de Python: así no hay dos, y el gancho de los permisos sabe si hay quien conteste.
struct Cerrojo(PathBuf);

impl Cerrojo {
    fn nuevo() -> Option<Self> {
        let d = rutas::datos();
        let _ = fs::create_dir_all(&d);
        if respuestas::claudito_abierto(&d) {
            return None;
        }
        let ruta = d.join("app.lock");
        let _ = fs::write(&ruta, format!("{}\nClaudito\n\n", std::process::id()));
        Some(Self(ruta))
    }
}

impl Drop for Cerrojo {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub fn correr() {
    let ensenar = || luego(|a| {
        a.ajustes.poner_si("visible", true);
        a.a_la_vista();
        a.abrir();
    });
    let Some(_unica) = win::Unica::nueva(&nombre_de("SingleInstance"), &nombre_de("Show"), 0, ensenar) else { return };
    let Some(_cerrojo) = Cerrojo::nuevo() else {
        // La versión de Python sigue abierta.
        return ventana::decir("Claudito", t("already"));
    };
    let app = App::nueva();
    APP.set(Some(app.clone()));
    win::escuchar(&nombre_de("Quit"), || drop(slint::quit_event_loop()));
    app.empezar();
    let _ = slint::run_event_loop_until_quit();
    app.guardar_dia();
    app.bandeja.take(); // que no se quede el icono
    app.tecla.take();
    APP.take();
}

/// Claudito, para saber en qué pantalla está: su ventana es más grande que él.
struct Conmigo { yo: isize, punto: (i32, i32) }

impl Ventanas for Conmigo {
    fn delante(&self) -> isize {
        DeWindows.delante()
    }
    fn pantalla(&self, h: isize) -> isize {
        if h == self.yo { unsafe { MonitorFromPoint(POINT { x: self.punto.0, y: self.punto.1 }, MONITOR_DEFAULTTONEAREST) as isize } } else { DeWindows.pantalla(h) }
    }
    fn completa(&self, h: isize) -> bool {
        DeWindows.completa(h)
    }
    fn juego(&self, h: isize) -> bool {
        DeWindows.juego(h)
    }
}

/// Lo que el menú necesita saber, además de los ajustes. Lo que es `None` no sale.
pub struct DelMenu { /// En Omarchy es estrecho.
    pub corto: bool, pub uso: String, pub contesta: Option<bool>, pub arranca: Option<bool>, pub renueva: bool }

pub fn renglones_de(ajustes: &Ajustes, x: &DelMenu) -> (Vec<Renglon>, Vec<Accion>) {
    let acciones = RefCell::new(vec![]);
    let si = |k: &str| ajustes.si(k, de_fabrica(k));
    let nombre = |k: &str| Some(t(&format!("corto.{k}"))).filter(|s| x.corto && !s.is_empty()).unwrap_or(t(k));
    let una = |a: Accion, glifo, texto: &str| {
        acciones.borrow_mut().push(a);
        Renglon::hace(acciones.borrow().len() - 1, glifo, texto)
    };
    let marca = |k: &'static str| una(Accion::Cambia(k, !si(k)), "", nombre(nombre_del_menu(k))).puesto(si(k));
    let varias = |que: fn(&'static str) -> Accion, claves: &[&'static str], elegida: &str| claves.iter().map(|k| una(que(k), "", nombre(k)).puesto(elegida == *k)).collect::<Vec<_>>();
    let texto = |k: &str, defecto: &str| Some(ajustes.texto(k)).filter(|s| !s.is_empty()).unwrap_or(defecto.into());
    let (tamano, piel, rotulo, estacion) = (texto("size", "medium"), texto("skin", "coral"), texto("caption", "bubble"), texto("season", "auto"));

    let mut rotulos = varias(Accion::Rotulo, &["bubble", "classic"], &rotulo);
    rotulos.push(marca("captionAuto").raya());
    let hoy = t(temporada::de_hoy(si("wearHolidays"))).to_lowercase();
    let mut ropas = vec![una(Accion::Ropa("auto"), "", &con("auto", &[&hoy])).puesto(estacion == "auto")];
    for grupo in [&temporada::ESTACIONES[..], &temporada::FIESTAS[..], &["none"]] {
        ropas.extend(varias(Accion::Ropa, grupo, &estacion).into_iter().enumerate().map(|(i, r)| if i == 0 { r.raya() } else { r }));
    }
    ropas.extend([marca("wearHat").raya(), marca("wearOutfit"), marca("wearHolidays")]);
    let aspecto = vec![
        Renglon::mas("", t("size"), varias(Accion::Tamano, &TAMANOS.map(|x| x.0), &tamano)).valor(t(&tamano)),
        Renglon::mas("", t("skin"), varias(Accion::Piel, &colores::NOMBRES, &piel)).valor(nombre(&piel)),
        Renglon::mas("", t("caption"), rotulos),
        Renglon::mas("", t("season"), ropas),
        marca("onTop").raya(),
        marca("gravity"),
    ];
    let avisos = vec![marca("notifyWaiting"), marca("notifyDone"), marca("notifyLimit"), marca("sounds").raya()];
    let esconderse = vec![marca("hideFull"), marca("hideGames"), marca("respectQuiet")];
    let mut mas = vec![marca("askLimits"), marca("hotkey")];
    mas.extend(x.arranca.map(|s| una(Accion::Arranque(!s), "", t("autostart")).puesto(s)));
    if x.renueva {
        mas.push(marca("autoUpdate"));
    }
    mas.push(Renglon::dato(concat!("Claudito ", env!("CARGO_PKG_VERSION"))).raya());

    let mut v = vec![una(Accion::Uso, "\u{E9D9}", nombre("usage")).valor(&*x.uso), Renglon { glifo: "\u{E7B3}", ..marca("visible") }];
    v.extend(x.contesta.map(|s| una(Accion::Contestar(!s), "\u{E8D7}", nombre("answer")).puesto(s)));
    v.extend([
        Renglon::mas("\u{E790}", t("look"), aspecto).raya(),
        Renglon::mas("\u{EA8F}", t("notify"), avisos),
        Renglon::mas("\u{ED1A}", t("hide"), esconderse),
        Renglon::mas("\u{E712}", t("more"), mas),
        una(Accion::Salir, "\u{E7E8}", t("quit")).raya(),
    ]);
    (v, acciones.into_inner())
}

impl App {
    fn nueva() -> Rc<Self> {
        let (ajustes, datos, a) = (Ajustes::default(), rutas::datos(), ahora());
        let mut diario = Diario::de_json(&archivos::json_de(&datos.join("today.json")));
        diario.abiertas.clear(); // lo que hubiera al cerrar ya se acabó
        let lo = Lo {
            uso: Uso::default(), marcha: Marcha::default(), muestras: limites::muestras_de(&archivos::json_de(&datos.join("limits.json"))), diario, vista: Vista::default(), vistas: HashMap::new(), letrero: letrero::Letrero::default(),
            ropa: Default::default(), piel: colores::CORAL, elegido: Elegido::default(), publicado: String::new(), icono: None, seguidor: Seguidor::default(), avisador: Avisador::nuevo(a), campanas: Campanas::nuevas(a), acciones: vec![],
        };
        Rc::new(Self {
            escena: Escena::nueva(Aspecto::default(), |p| luego(move |a| a.de_la_escena(p))),
            panel: Panel::new().expect("el panel"),
            marco: marco::Panel::default(),
            menu_suyo: MenuPropio::nuevo(),
            bandeja: RefCell::default(),
            trabajo: Trabajo::nuevo(|u| luego(move |a| a.con_el_uso(u))),
            ajustes, datos,
            lo: RefCell::new(lo),
            tapado: RefCell::default(),
            esta_tapado: Cell::default(),
            callado: Cell::default(),
            aspecto: Cell::new(tema::leer_con_barra()),
            tinta: Cell::default(),
            tecla: RefCell::default(),
            de_aviso: RefCell::default(),
            menu_en: Cell::default(),
            diario_en: Cell::default(),
            diario_sucio: Cell::default(),
            lista: RefCell::default(),
            tranquilas: Cell::default(),
            relojes: Default::default(),
        })
    }

    fn si(&self, k: &str) -> bool {
        self.ajustes.si(k, de_fabrica(k))
    }

    fn cada(self: &Rc<Self>, cual: usize, modo: TimerMode, ms: u64, f: impl Fn(&Rc<Self>) + 'static) {
        let a = Rc::downgrade(self);
        self.relojes[cual].start(modo, Duration::from_millis(ms), move || if let Some(a) = a.upgrade() { f(&a) });
    }

    fn empezar(self: &Rc<Self>) {
        // El menú va aparte, para que Claudito no se pare mientras está abierto.
        *self.bandeja.borrow_mut() = Some(Bandeja::nueva("Claudito", Vec::new, |q| luego(move |a| a.de_la_bandeja(q))));
        vista::preparar(&self.panel);
        self.escuchar();
        self.vestir();
        let pantallas = ventana::pantallas();
        let asp = self.como_es();
        let guardado = self.ajustes.entero("x").zip(self.ajustes.entero("y")).and_then(|s| Escena::de_guardado(&asp, s, &pantallas));
        self.escena.aspecto(asp.clone());
        self.escena.poner_en(guardado.unwrap_or_else(|| Escena::sitio_de_fabrica(&asp, &pantallas)));
        let a = self.clone();
        let _ = slint::spawn_local(async move {
            let Some(h) = ventana::crear(a.escena.w.window()).await else { return apuntar("no se pudo crear la ventana") };
            a.escena.lista(h);
            a.mirar();
            a.a_la_vista();
        });
        self.callado.set(self.si("respectQuiet") && foco::silencio());
        if self.si("hotkey") {
            self.poner_tecla();
        }
        self.cada(0, TimerMode::Repeated, 500, Self::mirar);
        self.cada(1, TimerMode::Repeated, 60_000, |a| a.vestir());
        self.pedir_uso(30_000);
        self.cada(3, TimerMode::Repeated, 1000, Self::mirar_pantalla);
        self.cada(4, TimerMode::Repeated, 2000, Self::mirar_silencio);
        if instalada().is_some() {
            self.cada(5, TimerMode::SingleShot, 60_000, Self::buscar_version);
            let antes = self.ajustes.texto("version");
            self.ajustes.poner("version", env!("CARGO_PKG_VERSION"));
            if !antes.is_empty() && antes != env!("CARGO_PKG_VERSION") {
                self.avisar(t("toastUpdated"), &con("toastUpdatedText", &[env!("CARGO_PKG_VERSION")]), Humor::Feliz, false);
            }
        }
    }

    fn escuchar(self: &Rc<Self>) {
        let d = self.panel.global::<Datos>();
        macro_rules! al {
            ($de:expr, $que:ident, |$a:ident $(, $x:ident)*| $hacer:expr) => {{
                let app = Rc::downgrade(self);
                $de.$que(move |$($x),*| if let Some($a) = app.upgrade() { $hacer; });
            }};
        }
        al!(d, on_elegir_periodo, |a, i| {
            a.lo.borrow_mut().elegido.periodo = i as usize;
            a.pintar_panel()
        });
        al!(d, on_correo_pulsado, |a| {
            {
                let e = &mut a.lo.borrow_mut().elegido;
                e.con_correo = !e.con_correo;
            }
            a.pintar_panel()
        });
        al!(d, on_actualizar, |a| a.trabajo.pedir(a.si("askLimits")));
        al!(d, on_en_la_web, |a| {
            let _ = std::process::Command::new("explorer.exe").arg(WEB).spawn();
            a.esconder()
        });
        al!(self.panel, on_cerrar, |a| a.esconder());
        al!(self.panel, on_alto_nuevo, |a| a.medir());
    }

    // ---------- Lo que hace Claude Code ----------

    fn mirar(self: &Rc<Self>) {
        let texto = match fs::read(self.datos.join("state.json")) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(_) => return, // el gancho lo está cambiando: a la siguiente
        };
        let (a, registro) = (ahora(), actividad::registro());
        let lo = &mut *self.lo.borrow_mut();
        let Some((v, vistas)) = lo.seguidor.mirar(&texto, registro.as_ref(), a) else { return };
        let peticion = if respuestas::puesto(&self.datos) { respuestas::actual(&self.datos, &v, &vistas, a) } else { None };
        let limite = lo.uso.leidos.limites.a_dia(a).peor();
        lo.letrero = letrero::hacer(&v, limite, peticion.as_ref(), a);
        let (otras, mas) = actividad::grupo(&vistas, &v);
        let (avisos, sonidos) = (lo.avisador.mirar(&vistas, a), lo.campanas.mirar(&vistas));
        let abierto = !lo.diario.abiertas.is_empty();
        lo.diario.seguir(a, vistas.iter().map(|(k, v)| (&**k, &*v.modo, &*v.proyecto)));
        if abierto || !lo.diario.abiertas.is_empty() {
            self.diario_sucio.set(true);
        }
        let toca = self.diario_sucio.get() && a - self.diario_en.get() >= 20.0;
        self.escena.poner(&v, lo.letrero.clone(), limite.map(|l| l.pct), otras, mas, peticion);
        lo.vista = v;
        lo.vistas = vistas;
        self.publicar(lo);
        self.pintar_icono(lo);
        if toca {
            self.guardar_dia_de(lo, a);
        }
        for q in sonidos {
            if self.si("sounds") && !self.callado.get() {
                sonidos::sonar(q);
            }
        }
        for (q, v, segundos) in avisos {
            self.contar(q, &v, segundos);
        }
    }

    /// view.json: lo que hace Claude Code, para la luz del teclado y la mini pantalla.
    fn publicar(&self, lo: &mut Lo) {
        let v = &lo.vista;
        let s = json!({"mode": v.modo, "tool": v.herramienta, "project": v.proyecto, "ts": v.ts, "limitWarn": self.ajustes.numero("limitWarned")}).to_string();
        if s != lo.publicado {
            let _ = rutas::escribir(&self.datos.join("view.json"), ".view-", &s);
            lo.publicado = s;
        }
    }

    fn guardar_dia_de(&self, lo: &Lo, a: f64) {
        let _ = rutas::escribir(&self.datos.join("today.json"), ".today-", &lo.diario.a_json().to_string());
        self.diario_en.set(a);
        self.diario_sucio.set(false);
    }

    fn guardar_dia(&self) {
        self.guardar_dia_de(&self.lo.borrow(), ahora());
    }

    fn de_la_escena(self: &Rc<Self>, p: Pide) {
        match p {
            Pide::Responder(id, si) => {
                if let Err(e) = respuestas::responder(&self.datos, &id, si) {
                    apuntar(&format!("no se pudo contestar: {e}"));
                }
                self.mirar();
            }
            Pide::Ir(sesion) => self.ir_a(&sesion),
            Pide::Menu => self.menu(),
            Pide::Guardar => {
                let (x, y) = self.escena.guardado(&ventana::pantallas());
                self.ajustes.poner_entero("x", x);
                self.ajustes.poner_entero("y", y);
            }
        }
    }

    fn ir_a(&self, sesion: &str) {
        let pid = self.lo.borrow().vistas.get(sesion).map_or(0, |v| v.pid);
        if pid != 0 {
            foco::traer(pid);
        }
    }

    // ---------- A la vista, o no ----------

    fn a_la_vista(&self) {
        self.escena.ver(self.si("visible") && !self.esta_tapado.get() && !self.callado.get());
    }

    fn mirar_pantalla(self: &Rc<Self>) {
        let (x, y) = self.escena.ancla();
        let yo = Conmigo { yo: -1, punto: (x, y - 10) };
        let t = self.si("visible") && self.tapado.borrow_mut().mirar(&yo, -1, self.si("hideFull"), self.si("hideGames"));
        if self.esta_tapado.replace(t) != t {
            self.a_la_vista();
        }
    }

    fn mirar_silencio(self: &Rc<Self>) {
        let c = self.si("respectQuiet") && foco::silencio();
        if self.callado.replace(c) != c {
            self.a_la_vista();
        }
    }

    // ---------- El aspecto ----------

    fn como_es(&self) -> Aspecto {
        let tamano = self.ajustes.texto("size");
        let lo = self.lo.borrow();
        Aspecto {
            tamano: TAMANOS.iter().find(|t| t.0 == tamano).map_or(3, |t| t.1), bocadillo: self.ajustes.texto("caption") != "classic", callado: self.si("captionAuto"), encima: self.si("onTop"), gravedad: self.si("gravity"),
            gorro: lo.ropa.0.clone(), traje: lo.ropa.1.clone(), piel: lo.piel,
        }
    }

    /// Se mira cada minuto: cambian la estación, la fecha y el color de Windows.
    fn vestir(&self) {
        let elegida = self.ajustes.texto("season");
        let nombre = match &*elegida {
            "none" => "",
            e if temporada::ESTACIONES.contains(&e) || temporada::FIESTAS.contains(&e) => e,
            _ => temporada::de_hoy(self.si("wearHolidays")),
        };
        let si = |k: &str| if self.si(k) { nombre.to_owned() } else { String::new() };
        {
            let lo = &mut *self.lo.borrow_mut();
            lo.ropa = (si("wearHat"), si("wearOutfit"));
            lo.piel = colores::de(&self.ajustes.texto("skin"), self.aspecto.get().enfasis);
            marco::vestir!(&self.escena.w, crate::Tema, self.aspecto.get());
            self.tinta.set(Some(vista::vestir(&self.panel, self.aspecto.get(), lo.piel.frente)));
            self.pintar_icono(lo);
        }
        self.escena.aspecto(self.como_es());
        self.pintar_panel();
    }

    fn cara(lo: &Lo, humor: Humor, llama: bool) -> Cara {
        Cara { humor, gorro: lo.ropa.0.clone(), traje: lo.ropa.1.clone(), piel: lo.piel, llama, parpadea: false }
    }

    fn pintar_icono(&self, lo: &mut Lo) {
        let (a, modo) = (ahora(), &*lo.letrero.modo);
        let humor = Humor::de(modo, lo.marcha.limites.apurado());
        let mut v = vec![if lo.letrero.frase.is_empty() { "Claudito".into() } else { format!("Claudito: {}", lo.letrero.frase) }];
        if let Some(hoy) = lo.uso.totales.dias.last() {
            v.push(con("tipToday", &[&tokens(hoy.1.salen as f64)]));
        }
        let l = lo.uso.leidos.limites.a_dia(a);
        if l.hay() {
            v.push(con("tipLimits", &[&l.texto(|r| hora(r, a))]));
        }
        if let Some(p) = lo.marcha.se_acaba().filter(|p| p.en > a) {
            v.push(con("tipForecast", &[&hora(p.en, a)]));
        }
        let nuevo = (Self::cara(lo, humor, modo == "waiting"), limites::encajar(&v, 127));
        if lo.icono.as_ref() != Some(&nuevo) {
            if let Some(b) = &*self.bandeja.borrow() {
                b.cambiar(&nuevo.1, &icono::de_bandeja(&nuevo.0));
            }
            let d = self.panel.global::<Datos>();
            let cara = Cara { llama: false, ..nuevo.0.clone() };
            d.set_cara(icono::imagen(&icono::puntos(&cara)));
            d.set_icono(icono::grande(&cara));
            d.set_haciendo(lo.letrero.frase.as_str().into());
            lo.icono = Some(nuevo);
        }
    }

    // ---------- El uso ----------

    fn pedir_uso(self: &Rc<Self>, cada: u64) {
        self.trabajo.pedir(self.si("askLimits"));
        self.cada(2, TimerMode::Repeated, cada, |a| a.trabajo.pedir(a.si("askLimits")));
    }

    fn con_el_uso(self: &Rc<Self>, u: Uso) {
        let a = ahora();
        let avisos = {
            let lo = &mut *self.lo.borrow_mut();
            let l = u.leidos.limites.a_dia(a);
            if let Some(c) = l.cinco {
                let antes = lo.muestras.clone();
                limites::apuntar(&mut lo.muestras, a, c);
                if lo.muestras != antes {
                    let _ = rutas::escribir(&self.datos.join("limits.json"), ".limits-", &limites::muestras_a(&lo.muestras).to_string());
                }
            }
            lo.marcha = Marcha::nueva(l, &lo.muestras, a);
            lo.uso = u;
            [l.cinco.and_then(|c| limites::aviso_de_cinco(&lo.muestras, a, c, self.ajustes.numero("limitWarned"))), l.semana.and_then(|s| limites::aviso_de_semana(s, a, self.ajustes.numero("weekWarned")))]
        };
        for x in avisos.into_iter().flatten() {
            self.avisar_del_plan(x, a);
        }
        let lo = &mut *self.lo.borrow_mut();
        self.publicar(lo);
        self.pintar_icono(lo);
        self.pintar_panel_con(lo);
    }

    fn pintar_panel(&self) {
        self.pintar_panel_con(&self.lo.borrow());
    }

    fn pintar_panel_con(&self, lo: &Lo) {
        let (Some(t), true) = (self.tinta.get(), self.panel.window().is_visible()) else { return };
        let a = ahora();
        // Hoy: lo que vio Claudito, o lo que cuentan las conversaciones si es más (estuvo cerrado un rato).
        let visto = dia::resumen(&lo.diario, a);
        let hoy = if lo.uso.hoy.segundos > visto.segundos { &lo.uso.hoy } else { &visto };
        vista::pintar(&self.panel, &lo.uso, &Marcha::nueva(lo.uso.leidos.limites, &lo.muestras, a), hoy, lo.elegido, a, &t);
    }

    fn abrir(self: &Rc<Self>) {
        if self.panel.window().is_visible() {
            return;
        }
        self.panel.set_dentro(false);
        self.lo.borrow_mut().elegido.con_correo = false;
        let preparar = || {
            marco::vestir_panel(self.panel.window(), self.aspecto.get());
            self.pintar_panel();
            self.panel.invoke_al_principio();
            self.medir();
            self.panel.set_dentro(true);
        };
        let a = Rc::downgrade(self);
        self.marco.abrir(self.panel.window(), preparar, move || if let Some(a) = a.upgrade() { a.esconder() });
        self.pedir_uso(5000);
        self.cada(6, TimerMode::Repeated, 5000, |a| a.pintar_panel());
    }

    fn medir(&self) {
        self.marco.medir(self.panel.window(), 420.0, self.panel.get_alto().min(if self.aspecto.get().omarchy.is_some() { 900.0 } else { 720.0 }));
    }

    fn esconder(self: &Rc<Self>) {
        if self.marco.cerrar(self.panel.window()) {
            self.relojes[6].stop();
            self.cada(2, TimerMode::Repeated, 30_000, |a| a.trabajo.pedir(a.si("askLimits")));
        }
    }

    // ---------- Los avisos ----------

    fn avisar(self: &Rc<Self>, titulo: &str, texto: &str, humor: Humor, llama: bool) {
        let cara = Self::cara(&self.lo.borrow(), humor, llama);
        self.avisar_con(titulo, texto, &cara);
    }

    fn avisar_con(self: &Rc<Self>, titulo: &str, texto: &str, cara: &Cara) {
        if let Some(b) = &*self.bandeja.borrow() {
            b.aviso_con(titulo, texto, &icono::de_bandeja(cara));
        }
        self.cada(7, TimerMode::SingleShot, 5000, |a| if let Some(b) = &*a.bandeja.borrow() { b.quitar_aviso() });
    }

    /// Se llama con `lo` prestado: la cara se pide luego.
    fn contar(self: &Rc<Self>, q: Que, v: &Vista, segundos: f64) {
        if !self.si(if q == Que::Espera { "notifyWaiting" } else { "notifyDone" }) || self.callado.get() {
            return;
        }
        let (mut titulo, texto, humor) = if q == Que::Espera {
            let que = [&*v.herramienta, &*v.detalle].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(": ");
            (t("toastWaiting").to_owned(), if v.detalle.is_empty() { t("toastWaitingText").into() } else { que }, Humor::Preocupado)
        } else {
            (t("toastDone").to_owned(), con("toastDoneText", &[&dura_justa(segundos)]), Humor::Feliz)
        };
        if !v.proyecto.is_empty() {
            titulo += &format!(" · {}", v.proyecto);
        }
        v.sesion.clone_into(&mut self.de_aviso.borrow_mut());
        luego(move |a| a.avisar(&titulo, &texto, humor, q == Que::Espera));
    }

    fn avisar_del_plan(self: &Rc<Self>, x: Aviso, a: f64) {
        let n = |x: f64| format!("{x:.0}");
        let (clave, reinicio, titulo, texto) = match x {
            Aviso::Cinco { pct, en, reinicio } => {
                let r = hora(reinicio, a);
                ("limitWarned", reinicio, t("toastLimit"), en.map_or_else(|| con("toastLimitPct", &[&n(pct), &r]), |e| con("toastLimitPace", &[&hora(e, a), &r])))
            }
            Aviso::Semana { pct, adelanto, por_dia, reinicio } => ("weekWarned", reinicio, t("toastWeek"), con("toastWeekText", &[&n(pct), &n(adelanto), &hora(reinicio, a), &n(por_dia)])),
        };
        self.ajustes.poner(clave, &reinicio.to_string());
        if self.si("notifyLimit") && !self.callado.get() {
            self.de_aviso.borrow_mut().clear();
            self.avisar(titulo, &texto, Humor::Preocupado, false);
        }
    }

    // ---------- La bandeja y el menú ----------

    fn de_la_bandeja(self: &Rc<Self>, s: Suceso) {
        match s {
            Suceso::Clic => if self.marco.toca_abrir(self.panel.window()) { self.abrir() } else { self.esconder() },
            Suceso::ClicMedio => self.hacer(&Accion::Cambia("visible", !self.si("visible"))),
            Suceso::ClicDerecho => self.menu(),
            Suceso::Aviso => {
                let s = self.de_aviso.borrow().clone();
                self.ir_a(&s);
            }
            Suceso::Tema => {
                let nuevo = tema::leer_con_barra();
                if self.aspecto.replace(nuevo) != nuevo {
                    self.vestir();
                    marco::vestir_panel(self.panel.window(), nuevo);
                    self.medir();
                }
            }
            Suceso::FinDeSesion => self.guardar_dia(),
            _ => {}
        }
    }

    fn renglones(&self) -> (Vec<Renglon>, Vec<Accion>) {
        let a = ahora();
        // Una copia de desarrollo no toca el arranque ni los ganchos de quien la prueba.
        let suya = !de_desarrollo() || std::env::var_os("CLAUDE_CONFIG_DIR").is_some();
        renglones_de(&self.ajustes, &DelMenu {
            corto: self.aspecto.get().omarchy.is_some(),
            uso: self.lo.borrow().uso.leidos.limites.a_dia(a).peor().map(|l| tanto(Some(l.pct))).unwrap_or_default(),
            contesta: suya.then(|| respuestas::puesto(&self.datos) && instalar::con_respuestas(&instalar::ajustes_de_claude())),
            arranca: (!de_desarrollo()).then(instalar::arranca),
            renueva: instalada().is_some(),
        })
    }

    fn menu(self: &Rc<Self>) {
        let (filas, acciones) = self.renglones();
        self.lo.borrow_mut().acciones = acciones;
        self.menu_en.set(Some(Instant::now()));
        let elegir = |n: usize| luego(move |a| {
            let que = a.lo.borrow().acciones.get(n).cloned();
            a.menu_en.set(None);
            if let Some(q) = que {
                a.hacer(&q);
            }
        });
        let aspecto = self.aspecto.get();
        if aspecto.omarchy.is_some() {
            self.esconder();
            let frase = self.lo.borrow().letrero.frase.clone();
            return self.menu_suyo.abrir(self.panel.get_icono(), "Claudito", &frase, filas, aspecto, elegir);
        }
        let (x, y) = win::raton();
        let (area, _) = win::pantalla_de(x, y);
        let s = Sitio { x, y, encima: y > (area.top + area.bottom) / 2, hacia: if x > (area.left + area.right) / 2 { -1 } else { 1 } };
        menu(marco::menu::lineas(&filas), s, elegir);
    }

    fn hacer(self: &Rc<Self>, que: &Accion) {
        let poner = |k: &str, v: &str| {
            self.ajustes.poner(k, v);
            self.vestir();
        };
        match *que {
            Accion::Uso => self.abrir(),
            Accion::Tamano(x) => poner("size", x),
            Accion::Piel(x) => poner("skin", x),
            Accion::Rotulo(x) => poner("caption", x),
            Accion::Ropa(x) => poner("season", x),
            Accion::Salir => drop(slint::quit_event_loop()),
            Accion::Arranque(si) => instalar::poner_arranque(si),
            Accion::Contestar(si) => {
                if let Err(e) = instalar::poner_respuesta(si, &instalar::ajustes_de_claude(), &instalar::programa(), &self.datos) {
                    apuntar(&format!("no se pudo cambiar settings.json: {e}"));
                }
                self.mirar();
            }
            Accion::Cambia(k, si) => {
                self.ajustes.poner_si(k, si);
                match k {
                    "visible" => {
                        self.mirar_pantalla();
                        self.a_la_vista();
                    }
                    "askLimits" => self.trabajo.pedir(si),
                    "hideFull" | "hideGames" => self.mirar_pantalla(),
                    "respectQuiet" => self.mirar_silencio(),
                    "hotkey" if si => if !self.poner_tecla() { self.avisar("Claudito", t("hotkeyTaken"), Humor::Preocupado, false) },
                    "hotkey" => drop(self.tecla.take()),
                    "autoUpdate" if si => self.buscar_version(),
                    "autoUpdate" => drop(self.lista.take()),
                    _ => self.vestir(),
                }
            }
        }
    }

    fn poner_tecla(&self) -> bool {
        self.tecla.take();
        let t = Tecla::nueva(|| luego(|a| a.hacer(&Accion::Cambia("visible", !a.si("visible")))));
        let bien = t.is_some();
        self.tecla.replace(t);
        bien
    }

    // ---------- Las actualizaciones ----------

    /// Al poco de abrir y luego cada seis horas.
    fn buscar_version(self: &Rc<Self>) {
        self.cada(5, TimerMode::SingleShot, 6 * 3_600_000, Self::buscar_version);
        if !self.si("autoUpdate") || instalada().is_none() || self.lista.borrow().is_some() {
            return;
        }
        static BAJANDO: AtomicBool = AtomicBool::new(false);
        if BAJANDO.swap(true, Ordering::AcqRel) {
            return;
        }
        let (intentos, hoy, carpeta) = (self.ajustes.texto("updateTries"), dia::fecha(ahora()), self.datos.join("update"));
        std::thread::spawn(move || {
            let r = renueva::bajar(version(), &carpeta, |v| renueva::intentos(&intentos, v, &hoy) >= renueva::INTENTOS);
            BAJANDO.store(false, Ordering::Release);
            match r {
                Ok(Some(l)) => luego(|a| {
                    a.tranquilas.set(0);
                    a.lista.replace(Some(l));
                    a.cada(8, TimerMode::Repeated, 15_000, Self::renovar_si_toca);
                }),
                Ok(None) => {}
                Err(e) => apuntar(&e),
            }
        });
    }

    /// ¿Nadie echaría de menos a Claudito unos segundos? Claude Code también tiene que descansar: sus ganchos usan los archivos que se cambian.
    fn tranquilo(&self) -> bool {
        matches!(&*self.lo.borrow().letrero.modo, "idle" | "sleep") && !self.esta_tapado.get() && !self.escena.arrastrando() && !self.panel.window().is_visible() && self.menu_en.get().is_none_or(|m| m.elapsed() > Duration::from_secs(60))
    }

    fn renovar_si_toca(self: &Rc<Self>) {
        self.tranquilas.set(if self.tranquilo() { self.tranquilas.get() + 1 } else { 0 });
        if self.tranquilas.get() < TRANQUILAS {
            return;
        }
        self.relojes[8].stop();
        let (Some(l), Some(d)) = (self.lista.take(), instalada()) else { return };
        // Se cuenta antes de probar: lo que sigue puede cerrar esta app.
        self.ajustes.poner("updateTries", &renueva::uno_mas(&self.ajustes.texto("updateTries"), l.version, &dia::fecha(ahora())));
        match renueva::poner(&l, &d, &self.datos.join("update.log")) {
            Ok(mut p) => self.cada(8, TimerMode::SingleShot, 1000, {
                let p = RefCell::new(Some(p.try_wait().is_ok_and(|x| x.is_none()).then_some(p)).flatten());
                move |_| if p.borrow_mut().take().is_some_and(|mut p| matches!(p.try_wait(), Ok(None))) { drop(slint::quit_event_loop()) }
            }),
            Err(e) => apuntar(&format!("no se pudo actualizar: {e}")),
        }
    }
}

fn de_fabrica(k: &str) -> bool {
    !matches!(k, "gravity" | "sounds" | "captionAuto")
}

fn nombre_del_menu(k: &'static str) -> &'static str {
    match k {
        "visible" => "show",
        "autoUpdate" => "update",
        k => k,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use marco::menu::Que;

    fn aplanar<'a>(v: &'a [Renglon], a: &mut Vec<&'a Renglon>) {
        for r in v {
            if let Que::Mas(d) = &r.que { aplanar(d, a) } else { a.push(r) }
        }
    }

    #[test]
    fn el_menu_lleva_todo_y_cada_cosa_a_lo_suyo() {
        for corto in [false, true] {
            let (v, acciones) = renglones_de(&Ajustes::default(), &DelMenu { corto, uso: "61 %".into(), contesta: Some(true), arranca: Some(false), renueva: true });
            let mut filas = vec![];
            aplanar(&v, &mut filas);
            let numeros: std::collections::BTreeSet<usize> = filas.iter().filter_map(|r| if let Que::Hacer(n) = r.que { Some(n) } else { None }).collect();
            assert_eq!(numeros, (0..acciones.len()).collect());
            assert!(filas.iter().all(|r| !r.texto.is_empty()));
            let de = |a: &Accion| filas.iter().find(|r| matches!(r.que, Que::Hacer(n) if acciones[n] == *a));
            assert_eq!(de(&Accion::Contestar(false)).and_then(|r| r.puesto), Some(true));
            assert_eq!(de(&Accion::Arranque(true)).and_then(|r| r.puesto), Some(false));
            for k in ["visible", "askLimits", "onTop", "hideFull", "hideGames", "respectQuiet", "gravity", "hotkey", "notifyWaiting", "notifyDone", "notifyLimit", "sounds", "captionAuto", "autoUpdate", "wearHat", "wearOutfit", "wearHolidays"] {
                assert_eq!(acciones.iter().filter(|a| matches!(a, Accion::Cambia(x, _) if *x == k)).count(), 1, "{k}");
            }
        }
    }
}
