//! El menú de la bandeja. Se describe una vez: con el aspecto de Windows sale el de Windows y, con el de Omarchy, el propio.
use comun::bandeja::Linea;

#[derive(Clone, Debug)]
pub enum Que { Hacer(usize), Mas(Vec<Renglon>), Nada }

#[derive(Clone, Debug)]
pub struct Renglon { pub texto: String, pub valor: String, pub glifo: &'static str, pub que: Que, /// `None` si no es de los que se marcan.
    pub puesto: Option<bool>, /// Con una raya encima.
    pub raya: bool }

impl Renglon {
    fn de(glifo: &'static str, texto: &str, que: Que) -> Self {
        Self { texto: texto.to_owned(), valor: String::new(), glifo, que, puesto: None, raya: false }
    }

    pub fn hace(n: usize, glifo: &'static str, texto: &str) -> Self {
        Self::de(glifo, texto, Que::Hacer(n))
    }

    pub fn mas(glifo: &'static str, texto: &str, dentro: Vec<Self>) -> Self {
        Self::de(glifo, texto, Que::Mas(dentro))
    }

    /// Solo se lee.
    pub fn dato(texto: &str) -> Self {
        Self::de("", texto, Que::Nada)
    }

    pub fn valor(self, v: impl Into<String>) -> Self {
        Self { valor: v.into(), ..self }
    }

    pub fn puesto(self, si: bool) -> Self {
        Self { puesto: Some(si), ..self }
    }

    pub fn raya(self) -> Self {
        Self { raya: true, ..self }
    }
}

/// Para el menú de Windows.
pub fn lineas(v: &[Renglon]) -> Vec<Linea> {
    let mut r = vec![];
    for x in v {
        if x.raya {
            r.push(Linea::Raya);
        }
        // Lo que va tras el tabulador, Windows lo pone a la derecha. En los que abren otro no lo hace.
        let t = match (&x.que, x.valor.is_empty()) {
            (_, true) => x.texto.clone(),
            (Que::Mas(_), _) => format!("{}: {}", x.texto, x.valor),
            _ => format!("{}\t{}", x.texto, x.valor),
        }.replace('&', "&&");
        r.push(match (&x.que, x.puesto) {
            (Que::Mas(d), _) => Linea::Mas(t, lineas(d)),
            (Que::Nada, _) => Linea::Dato(t),
            (Que::Hacer(n), Some(si)) => Linea::Marca(*n, t, si),
            (Que::Hacer(n), None) => Linea::Opcion(*n, t),
        });
    }
    r
}

/// El menú propio, con la `VentanaMenu` de `ui/menu.slint` de cada app.
// `crate::VentanaMenu` es la de cada app, a propósito.
#[allow(clippy::crate_in_macro_def)]
#[macro_export]
macro_rules! menu_propio {
    () => {
        pub struct MenuPropio { pub w: $crate::Propio<crate::VentanaMenu>, marco: $crate::Panel, pila: std::cell::RefCell<Vec<(String, Vec<$crate::menu::Renglon>)>> }

        impl MenuPropio {
            pub fn nuevo() -> std::rc::Rc<Self> {
                std::rc::Rc::new(Self { w: Default::default(), marco: Default::default(), pila: Default::default() })
            }

            /// `al_elegir` recibe el número del renglón.
            pub fn abrir(self: &std::rc::Rc<Self>, icono: slint::Image, titulo: &str, estado: &str, filas: Vec<$crate::menu::Renglon>, a: comun::tema::Aspecto, al_elegir: impl Fn(usize) + 'static) {
                use slint::ComponentHandle;
                self.cerrar();
                // Solo se crea si hace falta: con el aspecto de Windows, nunca.
                let w = self.w.get_or_init(|| crate::VentanaMenu::new().expect("el menú"));
                if $crate::asa(w.window()).is_none() {
                    // Con el programa ya en marcha, la ventana no existe hasta la siguiente vuelta: se espera a que esté para medirla y ponerla en su sitio.
                    w.window().set_position(slint::PhysicalPosition::new(-20000, -20000));
                    if w.show().is_err() {
                        return;
                    }
                    let (yo, titulo, estado) = (std::rc::Rc::downgrade(self), titulo.to_owned(), estado.to_owned());
                    slint::Timer::single_shot(std::time::Duration::from_millis(30), move || if let Some(m) = yo.upgrade() { m.abrir(icono, &titulo, &estado, filas, a, al_elegir) });
                    return;
                }
                $crate::vestir!(w, crate::Tema, a);
                w.set_icono(icono);
                w.set_titulo(titulo.into());
                w.set_estado(estado.into());
                *self.pila.borrow_mut() = vec![(String::new(), filas)];
                self.poner();
                let yo = std::rc::Rc::downgrade(self);
                w.on_usar(move |i| {
                    let Some(m) = yo.upgrade() else { return };
                    let r = m.pila.borrow().last().and_then(|p| p.1.get(usize::try_from(i).ok()?).cloned());
                    match r.map(|r| (r.que, r.texto)) {
                        Some(($crate::menu::Que::Mas(d), t)) => {
                            m.pila.borrow_mut().push((t, d));
                            m.poner();
                        }
                        Some(($crate::menu::Que::Hacer(n), _)) => {
                            m.cerrar();
                            al_elegir(n);
                        }
                        _ => {}
                    }
                });
                let yo = std::rc::Rc::downgrade(self);
                w.on_volver(move || if let Some(m) = yo.upgrade() {
                    if m.pila.borrow().len() > 1 {
                        m.pila.borrow_mut().pop();
                    }
                    m.poner();
                });
                let yo = std::rc::Rc::downgrade(self);
                w.on_cerrar(move || if let Some(m) = yo.upgrade() { m.cerrar() });
                let yo = std::rc::Rc::downgrade(self);
                self.marco.abrir(w.window(), || {
                    $crate::vestir_panel(w.window(), a);
                    self.medir();
                }, move || if let Some(m) = yo.upgrade() { m.cerrar() });
                w.invoke_al_principio();
            }

            fn poner(&self) {
                let Some(w) = self.w.get() else { return };
                let p = self.pila.borrow();
                let Some((nombre, filas)) = p.last() else { return };
                w.set_dentro(nombre.as_str().into());
                w.set_elegida(-1);
                w.set_filas(renglones(filas));
                w.set_alto_filas($crate::menu::alto(filas));
                w.invoke_al_principio();
                drop(p);
                self.medir();
            }

            fn medir(&self) {
                use slint::ComponentHandle;
                if let Some(w) = self.w.get() {
                    self.marco.medir(w.window(), w.get_ancho(), w.get_alto());
                }
            }

            pub fn cerrar(&self) {
                use slint::ComponentHandle;
                if let Some(w) = self.w.get() {
                    self.marco.cerrar(w.window());
                }
            }
        }

        pub fn renglones(v: &[$crate::menu::Renglon]) -> slint::ModelRc<crate::RenglonMenu> {
            slint::ModelRc::new(slint::VecModel::from(v.iter().map(|x| crate::RenglonMenu {
                texto: x.texto.as_str().into(), valor: x.valor.as_str().into(), glifo: x.glifo.into(), mas: matches!(x.que, $crate::menu::Que::Mas(_)),
                raya: x.raya, puesto: x.puesto == Some(true), mudo: matches!(x.que, $crate::menu::Que::Nada),
            }).collect::<Vec<_>>()))
        }
    };
}

/// Lo que ocupan, con sus rayas.
pub fn alto(v: &[Renglon]) -> f32 {
    v.iter().map(|x| if x.raya { 51.0 } else { 40.0 }).sum()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_mismo_menu_vale_para_windows() {
        let v = [
            Renglon::mas("", "DPI", vec![Renglon::hace(3, "", "800").puesto(true)]).valor("800"),
            Renglon::hace(1, "", "Luces").valor("Sí"),
            Renglon::hace(0, "", "Tom & Jerry").raya(),
        ];
        let l = lineas(&v);
        assert!(matches!(&l[0], Linea::Mas(t, d) if t == "DPI: 800" && matches!(d[..], [Linea::Marca(3, _, true)])));
        assert!(matches!(&l[1], Linea::Opcion(1, t) if t == "Luces\tSí"));
        assert!(matches!((&l[2], &l[3]), (Linea::Raya, Linea::Opcion(0, t)) if t == "Tom && Jerry"));
        assert!((alto(&v) - 131.0).abs() < 0.01);
    }
}
