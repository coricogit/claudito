//! Cuánto trabaja el procesador.
use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};

#[derive(Default)]
pub struct Cpu(Option<(u64, u64)>);

impl Cpu {
    /// En %, desde la última vez que se preguntó. La primera, None.
    pub fn uso(&mut self) -> Option<f64> {
        let n = |f: FILETIME| u64::from(f.dwHighDateTime) << 32 | u64::from(f.dwLowDateTime);
        let (mut libre, mut nucleo, mut usuario) = Default::default();
        if unsafe { GetSystemTimes(&mut libre, &mut nucleo, &mut usuario) } == 0 {
            return None;
        }
        let (libre, todo) = (n(libre), n(nucleo) + n(usuario)); // el del núcleo ya cuenta el libre
        let (l, t) = self.0.replace((libre, todo)).filter(|a| todo > a.1)?;
        Some((100.0 * (1.0 - libre.saturating_sub(l) as f64 / (todo - t) as f64)).clamp(0.0, 100.0))
    }
}
