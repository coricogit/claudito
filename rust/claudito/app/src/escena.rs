//! La ventana de Claudito: dónde está, quién se ve y cada fotograma. Él no se mueve cuando otros van y vienen: la ventana sobra por todos los lados y solo se
//! recorta lo que hay en ella.
use crate::{icono::imagen, letrero::{descansa, recortar, Letrero}, muneco::{self, elastico, gorro_de, Gorro, Pose}, textos::t, ventana::{self, Pantalla}, Muneco, Vecino};
use claudito_nucleo::{actividad::{Agente, Vista}, colores::{Piel, CORAL}, gravedad::{self, Cae, Caida}, pantalla::Caja, respuestas::Peticion};
use comun::{tema::Color, ventana as win};
use slint::{ComponentHandle, Image, Model, ModelRc, Timer, TimerMode, VecModel};
use std::{cell::{Cell, RefCell}, collections::hash_map::RandomState, hash::BuildHasher, rc::{Rc, Weak}, time::{Duration, Instant}};
use windows_sys::Win32::Foundation::HWND;

/// Lo que cabe por encima de la cabeza: un permiso de 500 letras en 12 líneas, entero.
const SITIO: f32 = 440.0;
const AIRE: f32 = 24.0;
const LATIDO: u32 = 100; // milisegundos por fotograma
const RECIENTE: Duration = Duration::from_secs(6);
/// Una petición nueva no se puede contestar al momento: el clic podía ser para la anterior.
const ASENTARSE: Duration = Duration::from_millis(700);
const AL_LADO: usize = 3;
/// Lo que cabe de lo que pide, cuando solo se enseña.
const LETRAS: usize = 33;

pub fn a_color(c: Color) -> slint::Color {
    slint::Color::from_rgb_u8(c.0, c.1, c.2)
}

/// De cero a uno.
fn azar() -> f64 {
    RandomState::new().hash_one(0) as f64 / u64::MAX as f64
}

/// Lo que la escena le pide a la app.
#[derive(Clone, Debug, PartialEq)]
pub enum Pide { Responder(String, bool), Ir(String), Menu, Guardar }

/// Cómo quiere verlo quien lo usa.
#[derive(Clone, Debug, PartialEq)]
pub struct Aspecto { pub tamano: i32, pub bocadillo: bool, pub callado: bool, pub encima: bool, pub gravedad: bool, pub gorro: String, pub traje: String, pub piel: Piel }

impl Default for Aspecto {
    fn default() -> Self {
        Self { tamano: 3, bocadillo: true, callado: false, encima: true, gravedad: false, gorro: String::new(), traje: String::new(), piel: CORAL }
    }
}

/// Uno de los que se ven.
struct Personaje { gorro: Gorro, pose: Pose, dibujada: Option<Pose>, lleva: u32, abre: Instant, dibujo: Image }

impl Personaje {
    fn nuevo(modo: &str, gorro: &str) -> Self {
        Self { gorro: Gorro::de(gorro), pose: Pose { modo: modo.into(), ..Default::default() }, dibujada: None, lleva: 0, abre: Instant::now() + Duration::from_secs(4), dibujo: Image::default() }
    }

    /// De cuántos en cuántos fotogramas: quieto se dibuja menos.
    fn paso(&self) -> u32 {
        match &*self.pose.modo {
            _ if self.gorro.cambiando() => 1,
            "sleep" => 5,
            "idle" => 2,
            _ => 1,
        }
    }

    fn latir(&mut self, n: u32) {
        self.lleva += n;
        if self.lleva >= self.paso() {
            self.pose.cuadro = self.pose.cuadro.wrapping_add(self.lleva) % 2_000_000_000;
            self.lleva = 0;
        }
        self.gorro.paso(f64::from(n * LATIDO));
        let ahora = Instant::now();
        self.pose.parpadea = !self.pose.parpadea && ahora >= self.abre;
        if self.pose.parpadea {
            self.abre = ahora + Duration::from_secs_f64(3.0 + azar() * 2.5);
        }
    }

    /// true si cambió el dibujo.
    fn pintar(&mut self, cambia: impl FnOnce(&mut Pose)) -> bool {
        self.gorro.puesto.clone_into(&mut self.pose.gorro);
        self.pose.alza = self.gorro.alza;
        cambia(&mut self.pose);
        let nuevo = self.dibujada.as_ref() != Some(&self.pose);
        if nuevo {
            self.dibujo = imagen(&muneco::dibujar(&self.pose));
            self.dibujada = Some(self.pose.clone());
        }
        nuevo
    }
}

/// Dónde estaban el ratón y él al apretar, y si ya se movió.
type Arrastre = ((i32, i32), (i32, i32), bool);

struct Estado {
    asp: Aspecto,
    /// Dónde está él, en puntos de la pantalla: el medio, y el borde de abajo de su cuadrícula.
    ancla: (i32, i32),
    escala: f32,
    el: Personaje,
    /// El de su trabajo, que conserva mientras espera.
    gorro: String,
    vista: Vista,
    letrero: Letrero,
    limite: Option<f64>,
    otras: Vec<(Vista, Personaje)>,
    agentes: Vec<(String, Personaje)>,
    peticion: Option<Peticion>,
    contestada: String,
    lista: bool,
    con_raton: bool,
    hablo: Instant,
    arrastre: Option<Arrastre>,
    cayendo: bool,
    sentado: bool,
    asiento: Option<(isize, Option<Caja>)>,
    caida: Option<Caida>,
}

#[derive(Default)]
struct Relojes { late: Timer, cada: Cell<u32>, toque: Timer, cae: Timer, sigue: Timer, listo: Timer, calla: Timer }

pub struct Escena {
    pub w: Muneco,
    asa: Cell<usize>,
    a_la_vista: Cell<bool>,
    e: RefCell<Estado>,
    vecinos: Rc<VecModel<Vecino>>,
    chicos: Rc<VecModel<Image>>,
    r: Relojes,
    pide: Box<dyn Fn(Pide)>,
}

/// Las medidas de ahora, en puntos de la pantalla.
struct Medidas { p: i32, pc: i32, pm: i32, x0: i32, y0: i32, ancho: i32, alto: i32, medio: i32 }

fn medidas(a: &Aspecto, e: f32) -> Medidas {
    let px = |l: f32| (l * e).ceil() as i32;
    let punto = |n: i32| ((n as f32 * e).round() as i32).max(1);
    let (p, pc, pm) = (punto(a.tamano), punto((a.tamano - 1).max(1)), punto(((f64::from(a.tamano) * 0.6).round() as i32).max(1)));
    let medio = (60 * p).max(px(240.0)) / 2;
    let x0 = AL_LADO as i32 * (44 * pc + 32 * pm) + px(56.0) + 16 * pc.max(pm) + medio + px(AIRE);
    let (techo, abajo) = if a.bocadillo { (px(SITIO), px(AIRE)) } else { (px(AIRE), px(SITIO)) };
    Medidas { p, pc, pm, x0, y0: techo + 50 * p, ancho: x0 + medio + px(AIRE), alto: techo + 50 * p + abajo, medio }
}

impl Escena {
    pub fn nueva(asp: Aspecto, pide: impl Fn(Pide) + 'static) -> Rc<Self> {
        let w = Muneco::new().expect("Claudito");
        let (vecinos, chicos) = (Rc::<VecModel<Vecino>>::default(), Rc::<VecModel<Image>>::default());
        w.set_otras(ModelRc::from(vecinos.clone()));
        w.set_agentes(ModelRc::from(chicos.clone()));
        w.set_si(t("di.answerAllow").into());
        w.set_no(t("di.answerDeny").into());
        let e = Estado {
            asp, ancla: (0, 0), escala: 0.0, el: Personaje::nuevo("sleep", ""), gorro: "nightcap".into(), vista: Vista::default(), letrero: Letrero::default(), limite: None, otras: vec![], agentes: vec![], peticion: None,
            contestada: String::new(), lista: false, con_raton: false, hablo: Instant::now(), arrastre: None, cayendo: false, sentado: false, asiento: None, caida: None,
        };
        let s = Rc::new(Self { w, asa: Cell::new(0), a_la_vista: Cell::new(false), e: RefCell::new(e), vecinos, chicos, r: Relojes::default(), pide: Box::new(pide) });
        s.escuchar();
        s
    }

    fn escuchar(self: &Rc<Self>) {
        macro_rules! al {
            ($que:ident, |$s:ident $(, $x:ident)*| $hacer:expr) => {{
                let s: Weak<Self> = Rc::downgrade(self);
                self.w.$que(move |$($x),*| if let Some($s) = s.upgrade() { $hacer; });
            }};
        }
        al!(on_responder, |s, si| s.responder(si));
        al!(on_otra, |s, i| {
            let id = s.e.borrow().otras.get(i as usize).map(|o| o.0.sesion.clone());
            if let Some(id) = id {
                (s.pide)(Pide::Ir(id));
            }
        });
        al!(on_apretar, |s| {
            let e = &mut *s.e.borrow_mut();
            e.arrastre = Some((win::raton(), e.ancla, false));
        });
        al!(on_mover, |s| s.arrastrar());
        al!(on_soltar, |s| s.soltar());
        al!(on_derecho, |s| (s.pide)(Pide::Menu));
        al!(on_medidas, |s| s.recortar());
        al!(on_encima_cambia, |s, si| {
            s.e.borrow_mut().con_raton = si;
            s.pintar();
            s.letrero()
        });
    }

    fn cada(self: &Rc<Self>, r: &Timer, modo: TimerMode, ms: u64, f: impl Fn(&Rc<Self>) + 'static) {
        let s = Rc::downgrade(self);
        r.start(modo, Duration::from_millis(ms), move || if let Some(s) = s.upgrade() { f(&s) });
    }

    /// La ventana ya existe para Windows.
    pub fn lista(self: &Rc<Self>, h: HWND) {
        self.asa.set(h as usize);
        self.colocar();
        self.acomodar();
    }

    fn asa(&self) -> Option<HWND> {
        Some(self.asa.get()).filter(|h| *h != 0).map(|h| h as HWND)
    }

    // ---------- Dónde ----------

    pub fn ancla(&self) -> (i32, i32) {
        self.e.borrow().ancla
    }

    pub fn poner_en(&self, ancla: (i32, i32)) {
        self.e.borrow_mut().ancla = ancla;
        self.colocar();
    }

    /// Lo que guardan los ajustes: la esquina de arriba a la izquierda de su hueco, en puntos lógicos, sin nadie al lado.
    pub fn guardado(&self, v: &[Pantalla]) -> (i32, i32) {
        let e = self.e.borrow();
        let p = pantalla_de(v, e.ancla);
        let m = medidas(&e.asp, p.escala as f32);
        p.a_logico((e.ancla.0 - m.medio, e.ancla.1 - 50 * m.p - (alto_de_arriba(&e.asp) * p.escala) as i32))
    }

    /// Y al revés. None si cae fuera de todas las pantallas.
    pub fn de_guardado(asp: &Aspecto, (x, y): (i32, i32), v: &[Pantalla]) -> Option<(i32, i32)> {
        v.iter().find_map(|p| {
            let m = medidas(asp, p.escala as f32);
            let (x, y) = p.a_fisico((x, y));
            let ancla = (x + m.medio, y + (alto_de_arriba(asp) * p.escala) as i32 + 50 * m.p);
            p.tiene((ancla.0, ancla.1 - 25 * m.p)).then_some(ancla)
        })
    }

    /// Abajo a la derecha de la pantalla principal.
    pub fn sitio_de_fabrica(asp: &Aspecto, v: &[Pantalla]) -> (i32, i32) {
        v.first().map_or((400, 400), |p| {
            let m = medidas(asp, p.escala as f32);
            let hueco = (28.0 * p.escala) as i32;
            (p.area[2] - m.medio - hueco, p.area[3] - hueco)
        })
    }

    fn colocar(&self) {
        let Some(h) = self.asa() else { return };
        let mut e = self.e.borrow_mut();
        let escala = self.w.window().scale_factor();
        let m = medidas(&e.asp, escala);
        e.escala = escala;
        let (x, y) = (e.ancla.0 - m.x0, e.ancla.1 - m.y0);
        drop(e);
        self.repartir(&m, escala);
        ventana::poner(self.w.window(), h, [x, y, x + m.ancho, y + m.alto]);
        self.recortar();
    }

    fn repartir(&self, m: &Medidas, escala: f32) {
        let l = |n: i32| n as f32 / escala;
        self.w.set_p(l(m.p));
        self.w.set_pc(l(m.pc));
        self.w.set_pm(l(m.pm));
        self.w.set_centro(l(m.x0));
        self.w.set_suelo(l(m.y0));
    }

    /// Sin ventana de Windows: para las muestras. Devuelve lo que mide, en puntos lógicos.
    #[cfg(feature = "muestra")]
    pub fn sin_ventana(&self, escala: f32, latidos: u32) -> (f32, f32) {
        self.a_la_vista.set(true);
        let m = medidas(&self.e.borrow().asp, escala);
        self.repartir(&m, escala);
        {
            let e = &mut *self.e.borrow_mut();
            e.lista = true;
            for _ in 0..latidos {
                e.el.latir(1);
                e.otras.iter_mut().for_each(|o| o.1.latir(1));
                e.agentes.iter_mut().for_each(|a| a.1.latir(1));
            }
        }
        self.pintar();
        self.letrero();
        (m.ancho as f32 / escala, m.alto as f32 / escala)
    }

    /// Solo se ve y recibe el ratón donde hay algo.
    fn recortar(&self) {
        let Some(h) = self.asa() else { return };
        let Ok(e) = self.e.try_borrow() else { return };
        let k = self.w.window().scale_factor();
        let m = medidas(&e.asp, k);
        let px = |l: f32| (l * k).round() as i32;
        let mut v = vec![[m.x0 - 33 * m.p, m.y0 - 53 * m.p, m.x0 + 33 * m.p, m.y0 + 3 * m.p]];
        if !e.otras.is_empty() || !e.agentes.is_empty() {
            let izquierda = m.x0 - m.medio - px(self.w.get_a_la_izquierda()) - 16 * m.pc.max(m.pm);
            v.push([izquierda, m.y0 - 50 * m.pc.max(m.pm), m.x0, m.y0 + px(17.0)]);
        }
        if self.w.get_hay_letrero() {
            let (x, y) = (px(self.w.get_letrero_x()), px(self.w.get_letrero_y()));
            v.push([x - 1, y - 1, x + px(self.w.get_letrero_ancho()) + 1, y + px(self.w.get_letrero_alto()) + 1]);
        }
        ventana::recortar(h, &v);
    }

    /// Los de al lado no se salen de la pantalla.
    fn acomodar(&self) {
        let (x, y) = self.ancla();
        let k = self.w.window().scale_factor();
        let medio = medidas(&self.e.borrow().asp, k).medio;
        let area = win::pantalla_de(x, y - 10).0;
        let de = medio + (self.w.get_a_la_izquierda() * k) as i32;
        let nueva = x.min(area.right - medio).max(area.left + de);
        if nueva != x && self.w.get_a_la_izquierda() > 0.0 {
            self.poner_en((nueva, y));
        }
    }

    // ---------- Qué se ve ----------

    pub fn se_ve(&self) -> bool {
        self.a_la_vista.get()
    }

    pub fn ver(self: &Rc<Self>, si: bool) {
        let Some(h) = self.asa() else { return };
        if self.a_la_vista.replace(si) == si {
            return;
        }
        if si {
            self.colocar();
            self.pintar();
            self.letrero();
            ventana::ver(h, true);
            ventana::encima(h, self.e.borrow().asp.encima);
            self.latir_a_su_paso();
            self.caer();
        } else {
            ventana::ver(h, false);
            self.r.late.stop();
            self.r.cada.set(0);
            self.parar_gravedad();
        }
    }

    pub fn aspecto(self: &Rc<Self>, a: Aspecto) {
        let antes = std::mem::replace(&mut self.e.borrow_mut().asp, a.clone());
        if antes == a {
            return;
        }
        if let Some(h) = self.asa().filter(|_| antes.encima != a.encima) {
            ventana::encima(h, a.encima);
        }
        self.gorros();
        self.colocar();
        self.pintar();
        self.letrero();
        if a.gravedad != antes.gravedad || a.tamano != antes.tamano {
            self.parar_gravedad();
            self.caer();
        }
    }

    /// Lo que pasa ahora. `otras` y `mas`: las sesiones que van al lado.
    pub fn poner(self: &Rc<Self>, vista: &Vista, letrero: Letrero, limite: Option<f64>, otras: Vec<Vista>, mas: usize, peticion: Option<Peticion>) {
        {
            let e = &mut *self.e.borrow_mut();
            let (antes, otra) = (std::mem::replace(&mut e.vista, vista.clone()), vista.sesion != e.vista.sesion);
            if otra || antes.modo != vista.modo {
                match &*vista.modo {
                    // Al esperar conserva el gorro de lo que hacía; si descansaba, el de lo que hará.
                    "waiting" if descansa(&antes.modo) || antes.modo == "wake" || otra => e.gorro = gorro_de(vuelve(vista)).into(),
                    "waiting" | "oops" => {}
                    m => e.gorro = gorro_de(m).into(),
                }
            }
            if e.letrero.frase != letrero.frase {
                e.hablo = Instant::now();
                self.cada(&self.r.calla, TimerMode::SingleShot, RECIENTE.as_millis() as u64 + 50, |s| s.letrero());
            }
            e.el.pose.modo.clone_from(&letrero.modo);
            e.letrero = letrero;
            e.limite = limite;
            juntar(&mut e.otras, otras, |v| &v.sesion);
            for (v, p) in &mut e.otras {
                p.pose.modo.clone_from(&v.modo);
            }
            let mut quedan = std::mem::take(&mut e.agentes);
            e.agentes = vista.agentes.iter().take(AL_LADO).map(|a: &Agente| {
                let g = if a.modo == "oops" { "" } else { gorro_de(&a.modo) };
                let mut x = quedan.iter().position(|q| q.0 == a.id).map(|i| quedan.remove(i)).unwrap_or_else(|| (a.id.clone(), Personaje::nuevo(&a.modo, g)));
                x.1.pose.modo.clone_from(&a.modo);
                x.1.gorro.quiere(g);
                x
            }).collect();
            let nueva = peticion.filter(|p| p.id != e.contestada);
            if nueva.as_ref().map(|p| &p.id) != e.peticion.as_ref().map(|p| &p.id) {
                e.lista = false;
                if nueva.is_some() {
                    self.cada(&self.r.listo, TimerMode::SingleShot, ASENTARSE.as_millis() as u64, |s| {
                        s.e.borrow_mut().lista = true;
                        s.letrero();
                    });
                }
            }
            e.peticion = nueva;
        }
        self.gorros();
        let antes = self.w.get_a_la_izquierda();
        self.w.set_mas_otras(mas as i32);
        self.w.set_mas_agentes(vista.agentes.len().saturating_sub(AL_LADO) as i32);
        self.pintar();
        self.letrero();
        if self.w.get_a_la_izquierda() != antes {
            self.recortar();
            self.acomodar();
        }
        self.latir_a_su_paso();
    }

    fn gorros(&self) {
        let e = &mut *self.e.borrow_mut();
        let de_estacion = e.asp.gorro.clone();
        // Dormido lleva el gorro de dormir, salvo que vaya vestido para la ocasión.
        let suyo = if e.letrero.modo == "sleep" { if de_estacion.is_empty() { "nightcap" } else { "" } } else { &e.gorro };
        let puesto = if suyo.is_empty() { &de_estacion } else { suyo };
        e.el.gorro.quiere(puesto);
        for (v, p) in &mut e.otras {
            let g = match &*v.modo {
                "waiting" => gorro_de(vuelve(v)),
                "oops" => "",
                m => gorro_de(m),
            };
            p.gorro.quiere(if g.is_empty() { &de_estacion } else { g });
        }
    }

    fn pintar(&self) {
        if !self.se_ve() {
            return;
        }
        let e = &mut *self.e.borrow_mut();
        let Aspecto { traje, piel, .. } = &e.asp;
        let limite = e.limite.filter(|p| *p >= 80.0 || e.con_raton);
        let (cayendo, sentado) = (e.cayendo, e.sentado);
        let ropa = |p: &mut Pose| {
            traje.clone_into(&mut p.traje);
            p.piel = *piel;
        };
        if e.el.pintar(|p| {
            ropa(p);
            (p.limite, p.cayendo, p.sentado) = (limite, cayendo, sentado);
        }) {
            self.w.set_dibujo(e.el.dibujo.clone());
        }
        let v: Vec<_> = e.otras.iter_mut().map(|(v, p)| {
            p.pintar(ropa);
            Vecino { dibujo: p.dibujo.clone(), proyecto: if v.proyecto.is_empty() { "?" } else { &v.proyecto }.into(), espera: v.modo == "waiting" }
        }).collect();
        igualar(&self.vecinos, v);
        let v: Vec<_> = e.agentes.iter_mut().map(|(_, p)| {
            p.pintar(|x| x.piel = *piel);
            p.dibujo.clone()
        }).collect();
        igualar(&self.chicos, v);
    }

    fn letrero(&self) {
        let e = self.e.borrow();
        let l = &e.letrero;
        let ver = !e.asp.callado || e.con_raton || e.hablo.elapsed() < RECIENTE || matches!(&*e.vista.modo, "waiting" | "done" | "oops") || l.sin_plan;
        let contestar = l.contestar && e.peticion.is_some();
        self.w.set_bocadillo(e.asp.bocadillo);
        self.w.set_frase(l.frase.as_str().into());
        self.w.set_debajo(l.debajo.join(if e.asp.bocadillo { "\n" } else { " · " }).into());
        self.w.set_pide(if contestar { l.pide.clone() } else { recortar(&l.pide, LETRAS) }.into());
        self.w.set_resumen(l.resumen);
        self.w.set_contestar(contestar);
        self.w.set_listo(contestar && e.lista);
        self.w.set_con_letrero(ver);
        drop(e);
        self.recortar();
    }

    fn responder(&self, si: bool) {
        let id = {
            let e = &mut *self.e.borrow_mut();
            let Some(p) = e.peticion.take_if(|_| e.lista) else { return };
            e.lista = false;
            e.contestada.clone_from(&p.id);
            p.id
        };
        self.letrero();
        (self.pide)(Pide::Responder(id, si));
    }

    // ---------- El latido ----------

    fn latir_a_su_paso(self: &Rc<Self>) {
        if !self.se_ve() {
            return;
        }
        let paso = {
            let e = self.e.borrow();
            let otros = e.otras.iter().map(|o| &o.1).chain(e.agentes.iter().map(|a| &a.1));
            otros.chain([&e.el]).map(Personaje::paso).min().unwrap_or(1)
        };
        if self.r.cada.replace(paso) != paso {
            self.cada(&self.r.late, TimerMode::Repeated, u64::from(paso * LATIDO), move |s| s.latir(paso));
        }
    }

    fn latir(self: &Rc<Self>, n: u32) {
        let cambio_de_pantalla = {
            let e = &mut *self.e.borrow_mut();
            e.el.latir(n);
            e.otras.iter_mut().for_each(|o| o.1.latir(n));
            e.agentes.iter_mut().for_each(|a| a.1.latir(n));
            e.escala != self.w.window().scale_factor()
        };
        if cambio_de_pantalla {
            self.colocar();
        }
        self.pintar();
        self.latir_a_su_paso();
    }

    // ---------- El ratón ----------

    pub fn arrastrando(&self) -> bool {
        self.e.borrow().arrastre.is_some_and(|a| a.2)
    }

    fn arrastrar(self: &Rc<Self>) {
        let Some((raton, desde, mut movido)) = self.e.borrow().arrastre else { return };
        let ahora = win::raton();
        let (dx, dy) = (ahora.0 - raton.0, ahora.1 - raton.1);
        if !movido && (dx.abs() + dy.abs()) as f32 > 4.0 * self.w.window().scale_factor() {
            movido = true;
            self.e.borrow_mut().arrastre = Some((raton, desde, true));
            self.parar_gravedad();
        }
        if movido {
            self.poner_en((desde.0 + dx, desde.1 + dy));
        }
    }

    fn soltar(self: &Rc<Self>) {
        let Some((.., movido)) = self.e.borrow_mut().arrastre.take() else { return };
        if movido {
            (self.pide)(Pide::Guardar);
            return self.caer();
        }
        let empezo = Instant::now();
        self.cada(&self.r.toque, TimerMode::Repeated, 16, move |s| {
            let ms = empezo.elapsed().as_secs_f64() * 1000.0;
            let t = (ms / 120.0).min(1.0);
            let k = if ms < 120.0 { 1.0 + 0.12 * (1.0 - (1.0 - t).powi(2)) } else { 1.12 - 0.12 * elastico((ms - 120.0) / 380.0) };
            s.w.set_aumento(if ms >= 500.0 { 1.0 } else { k as f32 });
            if ms >= 500.0 {
                s.r.toque.stop();
            }
        });
        let v = self.e.borrow().vista.clone();
        if matches!(&*v.modo, "waiting" | "done") {
            (self.pide)(Pide::Ir(v.sesion));
        }
    }

    // ---------- La gravedad ----------

    fn parar_gravedad(&self) {
        self.r.cae.stop();
        self.r.sigue.stop();
        let e = &mut *self.e.borrow_mut();
        (e.asiento, e.caida, e.cayendo, e.sentado) = (None, None, false, false);
    }

    /// (x, asiento, pies, área de trabajo, un punto lógico).
    fn cuerpo(&self) -> (i32, i32, i32, Caja, f64) {
        let e = self.e.borrow();
        let k = self.w.window().scale_factor();
        let (p, (x, y)) = (medidas(&e.asp, k).p, e.ancla);
        let r = win::pantalla_de(x, y - 10 * p).0;
        (x, y - (50 - muneco::ASIENTO) * p, y - (50 - muneco::PIES) * p, [r.left, r.top, r.right, r.bottom], f64::from(k))
    }

    /// Cae desde donde está: a la ventana que tenga debajo o a la barra de tareas.
    pub fn caer(self: &Rc<Self>) {
        if !self.e.borrow().asp.gravedad || self.arrastrando() || !self.se_ve() {
            return;
        }
        let (x, asiento, pies, area, k) = self.cuerpo();
        let (borde, h) = gravedad::aterrizaje(&gravedad::ventanas(), x, asiento, area[3]);
        let (cuanto, h) = match h.filter(|_| borde > area[1]) {
            Some(h) => (borde - asiento, Some(h)),
            None => (area[3] - pies, None),
        };
        let y = self.ancla().1;
        {
            let e = &mut *self.e.borrow_mut();
            e.asiento = h.map(|h| (h, None));
            e.sentado = false;
            e.caida = Some(Caida::nueva(f64::from(y) / k, f64::from(y + cuanto) / k));
            e.cayendo = f64::from(cuanto) > k;
        }
        if f64::from(cuanto) <= k {
            return self.aterrizar(y + cuanto);
        }
        self.cada(&self.r.cae, TimerMode::Repeated, 16, move |s| {
            let Some(mut c) = s.e.borrow().caida else { return s.r.cae.stop() };
            let que = c.paso(0.016);
            let y = (c.y * k).round() as i32;
            s.e.borrow_mut().caida = Some(c);
            match que {
                Cae::Cayendo => {}
                Cae::Bota => s.e.borrow_mut().cayendo = false,
                Cae::Llega => return s.aterrizar(y),
            }
            let x = s.ancla().0;
            s.poner_en((x, y));
        });
    }

    fn aterrizar(self: &Rc<Self>, y: i32) {
        self.r.cae.stop();
        let x = self.ancla().0;
        self.poner_en((x, y));
        {
            let e = &mut *self.e.borrow_mut();
            (e.caida, e.cayendo) = (None, false);
            e.asiento = e.asiento.and_then(|(h, _)| Some((h, Some(gravedad::sigue(&gravedad::ventanas(), h, x)?))));
            e.sentado = e.asiento.is_some();
        }
        self.pintar();
        (self.pide)(Pide::Guardar);
        self.cada(&self.r.sigue, TimerMode::Repeated, 200, |s| s.seguir());
    }

    /// En una ventana, va con ella o cae si se quita. En la barra, vuelve a caer si la barra se mueve o cambia la pantalla.
    fn seguir(self: &Rc<Self>) {
        if self.arrastrando() || self.e.borrow().caida.is_some() {
            return;
        }
        let (x, _, pies, area, k) = self.cuerpo();
        let asiento = self.e.borrow().asiento;
        let Some((h, antes)) = asiento else {
            if f64::from((area[3] - pies).abs()) > 2.0 * k {
                self.caer();
            }
            return;
        };
        match gravedad::sigue(&gravedad::ventanas(), h, x) {
            Some(r) if r[1] > area[1] => {
                self.e.borrow_mut().asiento = Some((h, Some(r)));
                if let Some(a) = antes.filter(|a| *a != r) {
                    let (x, y) = self.ancla();
                    self.poner_en((x + r[0] - a[0], y + r[1] - a[1]));
                }
            }
            // Se cerró, se minimizó, se maximizó o la taparon.
            _ => self.caer(),
        }
    }
}

fn vuelve(v: &Vista) -> &str {
    if v.vuelve.is_empty() { "thinking" } else { &v.vuelve }
}

/// Lo que la versión de Python reservaba para el bocadillo, que va en el sitio guardado.
fn alto_de_arriba(a: &Aspecto) -> f64 {
    if a.bocadillo { 72.0 } else { 0.0 }
}

fn pantalla_de(v: &[Pantalla], p: (i32, i32)) -> Pantalla {
    v.iter().find(|x| x.tiene((p.0, p.1 - 1))).or(v.first()).copied().unwrap_or(Pantalla { toda: [0; 4], area: [0; 4], escala: 1.0, principal: true })
}

/// Las que siguen conservan su dibujo.
fn juntar(v: &mut Vec<(Vista, Personaje)>, nuevas: Vec<Vista>, clave: impl Fn(&Vista) -> &String) {
    let mut quedan = std::mem::take(v);
    *v = nuevas.into_iter().map(|n| {
        let p = quedan.iter().position(|q| clave(&q.0) == clave(&n)).map(|i| quedan.remove(i).1);
        let p = p.unwrap_or_else(|| Personaje::nuevo(&n.modo, ""));
        (n, p)
    }).collect();
}

/// Cambia solo lo que cambia: lo que ya estaba no vuelve a aparecer.
fn igualar<T: Clone + PartialEq + 'static>(m: &VecModel<T>, v: Vec<T>) {
    while m.row_count() > v.len() {
        m.remove(m.row_count() - 1);
    }
    for (i, x) in v.into_iter().enumerate() {
        match m.row_data(i) {
            None => m.push(x),
            Some(y) if y != x => m.set_row_data(i, x),
            _ => {}
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_sitio_guardado_va_y_vuelve() {
        let v = [Pantalla { toda: [0, 0, 2560, 1440], area: [0, 0, 2560, 1392], escala: 1.25, principal: true }, Pantalla { toda: [2560, 0, 4480, 1080], area: [2560, 0, 4480, 1040], escala: 1.0, principal: false }];
        for (tamano, bocadillo) in [(2, true), (3, false), (4, true)] {
            let a = Aspecto { tamano, bocadillo, ..Default::default() };
            for s in [(1700, 627), (2700, 500)] {
                let (x, y) = Escena::de_guardado(&a, s, &v).unwrap();
                let p = pantalla_de(&v, (x, y));
                let m = medidas(&a, p.escala as f32);
                let (x, y) = p.a_logico((x - m.medio, y - 50 * m.p - (alto_de_arriba(&a) * p.escala) as i32));
                assert!((x - s.0).abs() <= 1 && (y - s.1).abs() <= 1, "{s:?} {x} {y}");
            }
            assert_eq!(Escena::de_guardado(&a, (9000, 100), &v), None);
            let (x, y) = Escena::sitio_de_fabrica(&a, &v);
            assert!(v[0].tiene((x, y)));
        }
    }

    #[test]
    fn se_vuelve_a_dibujar_al_latir() {
        let mut p = Personaje::nuevo("thinking", "propeller");
        assert!(p.pintar(|_| {}) && !p.pintar(|_| {}));
        p.latir(1);
        assert!(p.pintar(|_| {}));
    }

    #[test]
    fn cabe_un_permiso_entero() {
        // 12 líneas y 500 letras, a unas 33 por línea y 14 puntos cada una, con el marco, la frase y los botones.
        let lineas = 12 + 500 / 33;
        assert!((lineas * 14 + 75) as f32 <= SITIO + 20.0);
    }
}
