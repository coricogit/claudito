//! La estación donde vives y las fechas especiales, para la ropa. Una fecha especial gana a la estación mientras dura.
use comun::{hora, registro};

pub const ESTACIONES: [&str; 4] = ["spring", "summer", "autumn", "winter"];
type Fecha = (&'static str, (u16, u16), (u16, u16), &'static str);
/// En los solapes ganan las primeras: nombre, primer día, último día y países (vacío, todos). De diciembre a enero da la vuelta.
const FECHAS: [Fecha; 5] = [
    ("valentine", (2, 13), (2, 14), ""),
    ("patrias", (9, 13), (9, 16), "MX"),
    ("halloween", (10, 24), (10, 31), ""),
    ("muertos", (11, 1), (11, 2), "MX GT SV HN NI BO EC PE"),
    ("christmas", (12, 1), (1, 6), ""), // hasta los Reyes
];
pub const FIESTAS: [&str; 5] = [FECHAS[0].0, FECHAS[1].0, FECHAS[2].0, FECHAS[3].0, FECHAS[4].0];
/// Los países con (casi) toda su gente al sur del ecuador.
const SUR: &str = "AO AR AU BI BO BR BW CD CG CL FJ ID KM LS MG MU MW MZ NA NC NZ PE PF PG PY RE RW SB SC SZ TL TO TZ UY VU WS ZA ZM ZW";

fn en(lista: &str, pais: &str) -> bool {
    lista.split(' ').any(|p| p.eq_ignore_ascii_case(pais))
}

pub fn estacion(dia: (u16, u16), pais: &str) -> &'static str {
    let i = match dia {
        d if !((3, 20)..(12, 21)).contains(&d) => 3,
        d if d < (6, 21) => 0,
        d if d < (9, 22) => 1,
        _ => 2,
    };
    ESTACIONES[if en(SUR, pais) { (i + 2) % 4 } else { i }]
}

pub fn fiesta(dia: (u16, u16), pais: &str) -> Option<&'static str> {
    FECHAS.iter().find(|f| (f.3.is_empty() || en(f.3, pais)) && if f.1 <= f.2 { (f.1..=f.2).contains(&dia) } else { dia >= f.1 || dia <= f.2 }).map(|f| f.0)
}

/// Lo que toca hoy: la fecha especial, si la hay y se quiere, o la estación.
pub fn de_hoy(con_fiestas: bool) -> &'static str {
    let l = hora::local(hora::ahora());
    let pais = registro::texto(r"Control Panel\International\Geo", "Name").unwrap_or_default();
    let d = (l.mes, l.dia);
    fiesta(d, &pais).filter(|_| con_fiestas).unwrap_or_else(|| estacion(d, &pais))
}
