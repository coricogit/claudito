//! La hora local, sin más biblioteca que la de Windows.
use std::time::{SystemTime, UNIX_EPOCH};
use windows_sys::Win32::{Foundation::SYSTEMTIME, System::Time::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Local {
    pub ano: u16,
    pub mes: u16,
    pub dia: u16,
    /// 0 es lunes.
    pub semana: usize,
    pub hora: u16,
    pub minuto: u16,
    pub segundo: u16,
}

impl Local {
    pub fn fecha(&self) -> (u16, u16, u16) {
        (self.ano, self.mes, self.dia)
    }

    pub fn hhmm(&self) -> String {
        format!("{:02}:{:02}", self.hora, self.minuto)
    }
}

/// Segundos desde 1970.
pub fn ahora() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs_f64()
}

pub fn local(t: f64) -> Local {
    let (dias, s) = ((t.max(0.0) as i64) / 86400, (t.max(0.0) as i64) % 86400);
    let (a, m, d) = de_dias(dias);
    let utc = SYSTEMTIME { wYear: a as u16, wMonth: m as u16, wDay: d as u16, wHour: (s / 3600) as u16, wMinute: (s / 60 % 60) as u16, wSecond: (s % 60) as u16, ..Default::default() };
    let mut l = SYSTEMTIME::default();
    unsafe { SystemTimeToTzSpecificLocalTimeEx(std::ptr::null(), &utc, &mut l) };
    let semana = (a_dias(l.wYear.into(), l.wMonth.into(), l.wDay.into()) + 3).rem_euclid(7) as usize; // 1970 empezó en jueves
    Local { ano: l.wYear, mes: l.wMonth, dia: l.wDay, semana, hora: l.wHour, minuto: l.wMinute, segundo: l.wSecond }
}

/// Días desde 1970 de una fecha (calendario civil de Howard Hinnant).
pub fn a_dias(a: i64, m: i64, d: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let de_era = a.rem_euclid(400);
    let de_ano = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    era * 146_097 + de_era * 365 + de_era / 4 - de_era / 100 + de_ano - 719_468
}

fn de_dias(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let de = z.rem_euclid(146_097);
    let ano = (de - de / 1460 + de / 36_524 - de / 146_096) / 365;
    let dia = de - (365 * ano + ano / 4 - ano / 100);
    let mp = (5 * dia + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (ano + era * 400 + i64::from(m <= 2), m, dia - (153 * mp + 2) / 5 + 1)
}

/// «2026-12-15T07:08», en un lugar a `desfase` segundos de UTC.
pub fn de_texto(s: &str, desfase: f64) -> Option<f64> {
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let dias = a_dias(n(0..4)?, n(5..7)?, n(8..10)?);
    Some((dias * 86400 + n(11..13)? * 3600 + n(14..16)? * 60) as f64 - desfase)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        for d in (-1000..40000).step_by(37) {
            let (a, m, x) = de_dias(d);
            assert_eq!(a_dias(a, m, x), d);
        }
        assert_eq!(a_dias(2026, 12, 15), 20802);
        assert_eq!(de_texto("2026-12-15T07:08", -21600.0), Some(20802.0 * 86400.0 + 13.0 * 3600.0 + 480.0));
        assert_eq!(de_texto("mal", 0.0), None);
        let l = local(1_797_300_000.0); // 2026-12-15 en UTC
        assert_eq!((l.ano, l.mes), (2026, 12));
        assert_eq!(l.semana, usize::from(l.dia) % 7); // el 1 de diciembre de 2026 fue martes
    }
}
