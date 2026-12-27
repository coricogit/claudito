//! Lo que tarda (leer las conversaciones, preguntar por la cuenta y los límites), en su propio hilo.
use crate::app::apuntar;
use claudito_nucleo::{dia, plan::{self, Leidos, Plan, Problema}, rutas, uso::*};
use comun::{archivos::json_de, hora::ahora};
use std::{sync::mpsc::{channel, Sender}, thread};

/// Todo lo que sabe el panel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uso {
    pub cuenta: Cuenta,
    pub sesion: Option<Sesion>,
    pub leidos: Leidos,
    pub problema: Option<Problema>,
    pub totales: Totales,
    /// Hoy según las conversaciones, también de antes de abrir Claudito.
    pub hoy: dia::Resumen,
}

/// Cada mensaje es una vuelta; `true`, preguntando también a Anthropic.
pub struct Trabajo(Sender<bool>);

impl Trabajo {
    pub fn nuevo(al_acabar: impl Fn(Uso) + Send + 'static) -> Self {
        let (pide, pedidos) = channel::<bool>();
        thread::spawn(move || {
            let datos = rutas::datos();
            let (mut proyectos, mut archivo, mut conversaciones, mut plan) = (Proyectos::default(), Archivo::default(), dia::Conversaciones::default(), Plan::en(datos.join("plan.json")));
            while let Ok(mut preguntar) = pedidos.recv() {
                while let Ok(p) = pedidos.try_recv() {
                    preguntar = p; // las que se juntaron valen por una
                }
                let una = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let a = ahora();
                    let (sesion, propios) = de_linea(&json_de(&datos.join("statusline.json")), a, |c| proyectos.de(c)).unzip();
                    let (propios, guardada) = (propios.unwrap_or_default(), sesion.as_ref().and_then(|s| s.cuando));
                    let falta = preguntar && plan::faltan(propios, guardada, a);
                    let de_fuera = if falta { plan.ultimos(a) } else { None };
                    let r = dia::conversaciones();
                    let totales = totales(&archivo.leer(&datos, &r, &mut proyectos), a);
                    let hoy = dia::resumen(&conversaciones.hoy(&r, a, |c| proyectos.de(c)), a);
                    Uso { cuenta: cuenta(&datos, a), sesion, leidos: plan::juntar(propios, guardada, de_fuera, a), problema: if falta { plan.problema() } else { None }, totales, hoy }
                }));
                match una {
                    Ok(u) => al_acabar(u),
                    Err(_) => apuntar("el uso falló"), // y se queda con lo último bueno
                }
            }
        });
        Self(pide)
    }

    pub fn pedir(&self, preguntar: bool) {
        let _ = self.0.send(preguntar);
    }
}
