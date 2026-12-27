//! Baja la versión nueva y la pone en el sitio de esta. Windows deja cambiar de nombre un .exe abierto: el viejo pasa a
//! «.old» y la siguiente vez que se abre la app se borra.
use crate::actualizar::{sha256, App, Version, CLAVES};
use crate::red::Red;
use std::{fs, path::Path, path::PathBuf, process::Command};

const MAX_EXE: u64 = 400 << 20;

/// Cómo fue la búsqueda. `NoVale`: hay una más nueva, pero no llegó entera o su firma no es buena.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hallazgo { SinRed, AlDia, Lista, NoVale }

pub struct Renovador {
    pub app: App,
    pub ultima: &'static str,
    pub actual: Version,
    exe: PathBuf,
}

fn con(exe: &Path, final_: &str) -> PathBuf {
    let mut s = exe.as_os_str().to_owned();
    s.push(final_);
    s.into()
}

impl Renovador {
    /// Solo se renueva una copia instalada con su nombre, no las de desarrollo.
    pub fn nuevo(app: App, ultima: &'static str, actual: Version) -> Option<Self> {
        let exe = std::env::current_exe().ok()?;
        let suyo = exe.file_name()?.to_str()?.eq_ignore_ascii_case(app.archivo);
        (suyo && !exe.components().any(|c| c.as_os_str() == "target")).then_some(Self { app, ultima, actual, exe })
    }

    pub fn limpiar(&self) {
        for f in [".old", ".new"] {
            let _ = fs::remove_file(con(&self.exe, f));
        }
    }

    /// true si hay una versión nueva, firmada y lista para poner. Sin red, simplemente «ahora no».
    pub fn bajar(&self) -> bool {
        self.buscar() == Hallazgo::Lista
    }

    pub fn buscar(&self) -> Hallazgo {
        let red = Red::nueva(&format!("{}/{}", self.app.archivo.trim_end_matches(".exe"), self.actual), 300);
        let Some(ultima) = red.texto(self.ultima, &[]) else { return Hallazgo::SinRed };
        let Some(p) = self.app.mas_nueva(&ultima, self.actual) else { return Hallazgo::AlDia };
        let nueva = || {
            let firma = red.texto(&p.url_firma, &[])?;
            let exe = red.pedir(&p.url, &[], MAX_EXE)?;
            self.app.firma_buena(&firma, p.version, &sha256(&exe), &CLAVES).then_some(exe)
        };
        if nueva().is_some_and(|exe| fs::write(con(&self.exe, ".new"), exe).is_ok()) { Hallazgo::Lista } else { Hallazgo::NoVale }
    }

    /// Cambia el .exe y abre el nuevo. Si algo falla, todo queda como estaba.
    pub fn poner(&self) -> bool {
        cambiar(&self.exe) && {
            let bien = Command::new(&self.exe).args(["--updated", "--minimized"]).spawn().is_ok();
            if !bien {
                let _ = fs::rename(&self.exe, con(&self.exe, ".new"));
                let _ = fs::rename(con(&self.exe, ".old"), &self.exe);
            }
            bien
        }
    }
}

fn cambiar(exe: &Path) -> bool {
    let (viejo, nuevo) = (con(exe, ".old"), con(exe, ".new"));
    let _ = fs::remove_file(&viejo);
    if !nuevo.exists() || fs::rename(exe, &viejo).is_err() {
        return false;
    }
    if fs::rename(&nuevo, exe).is_err() {
        let _ = fs::rename(&viejo, exe);
        return false;
    }
    true
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cambia_el_exe_o_lo_deja_igual() {
        let exe = std::env::temp_dir().join(format!("corico-rust-{}.exe", std::process::id()));
        fs::write(&exe, "viejo").unwrap();
        assert!(!cambiar(&exe), "sin nada nuevo");
        assert_eq!(fs::read_to_string(&exe).unwrap(), "viejo");
        fs::write(con(&exe, ".new"), "nuevo").unwrap();
        assert!(cambiar(&exe));
        assert_eq!(fs::read_to_string(&exe).unwrap(), "nuevo");
        assert_eq!(fs::read_to_string(con(&exe, ".old")).unwrap(), "viejo");
        for f in ["", ".old"] {
            fs::remove_file(con(&exe, f)).unwrap();
        }
    }

    /// Pregunta de verdad a GitHub: ./c.sh test -p comun -- --ignored
    #[test]
    #[ignore = "usa la red"]
    fn encuentra_la_publicada() {
        let exe = std::env::temp_dir().join(format!("corico-rust-red-{}.exe", std::process::id()));
        let r = |actual| Renovador {
            app: App { nombre: "Corico Mouse", archivo: "CoricoMouse.exe" },
            ultima: "https://api.github.com/repos/coricogit/corico-mouse/releases/latest",
            actual,
            exe: exe.clone(),
        };
        assert!(!r(Version(999, 0, 0)).bajar());
        assert!(r(Version(0, 1, 0)).bajar(), "la publicada tiene una firma que vale");
        assert!(fs::read(con(&exe, ".new")).unwrap().starts_with(b"MZ"));
        r(Version(0, 0, 0)).limpiar();
    }
}
