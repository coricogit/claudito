//! Las actualizaciones de una copia instalada. Se baja el instalador de la versión nueva y se ejecuta sin preguntar solo si va firmado con una de nuestras claves:
//! quien entrara en la cuenta de GitHub podría publicar una versión, pero no firmarla. Es el mismo instalador que bajan las copias de la versión de Python.
use comun::{actualizar::{sha256, App, Version, CLAVES}, red::Red};
use serde_json::Value;
use std::{fs, io, path::{Path, PathBuf}, process::{Child, Command, Stdio}};

const ULTIMA: &str = "https://api.github.com/repos/coricogit/claudito/releases/latest";
const DESCARGAS: &str = "https://github.com/coricogit/claudito/releases/download/";
const APP: App = App { nombre: "Claudito", archivo: "" };
const MAX: u64 = 300_000_000;
/// Al día: una que falla se deja hasta mañana.
pub const INTENTOS: u32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nueva { pub version: Version, pub url: String, pub sha256: String, pub firma: String }

/// Lo que dice GitHub, o None si no hay nada más nuevo de lo que fiarse: sin firma no cuenta.
pub fn mas_nueva(json: &str, actual: Version) -> Option<Nueva> {
    let v: Value = serde_json::from_str(json).ok()?;
    if v["draft"] == true || v["prerelease"] == true {
        return None;
    }
    let etiqueta = v["tag_name"].as_str()?;
    let version = Version::de_etiqueta(etiqueta).filter(|x| *x > actual)?;
    let nombre = format!("Claudito-Setup-{}.exe", &etiqueta[1..]);
    let archivo = |n: &str| v["assets"].as_array()?.iter().find(|a| a["name"] == *n && a["browser_download_url"] == format!("{DESCARGAS}{etiqueta}/{n}")).cloned();
    let (exe, firma) = (archivo(&nombre)?, archivo(&format!("{nombre}.sig"))?);
    let suma = exe["digest"].as_str()?.strip_prefix("sha256:").filter(|s| s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))?;
    Some(Nueva { version, url: exe["browser_download_url"].as_str()?.into(), sha256: suma.into(), firma: firma["browser_download_url"].as_str()?.into() })
}

/// ¿Vale su firma?
pub fn firmada(n: &Nueva, sig: &str, claves: &[&str]) -> bool {
    APP.firma_buena(sig, n.version, &n.sha256, claves)
}

/// Un instalador bajado y comprobado.
#[derive(Clone, Debug)]
pub struct Lista { pub version: Version, ruta: PathBuf, sha256: String }

/// None sin red o si no hay nada nuevo; Err si lo que hay no es de fiar.
pub fn bajar(actual: Version, carpeta: &Path, saltar: impl Fn(Version) -> bool) -> Result<Option<Lista>, String> {
    let red = Red::nueva("Claudito", 900);
    let Some(t) = red.texto(ULTIMA, &[]) else { return Ok(None) };
    let Some(n) = mas_nueva(&t, actual).filter(|n| !saltar(n.version)) else {
        let _ = fs::remove_dir_all(carpeta); // el instalador de la última vez
        return Ok(None);
    };
    let Some(sig) = red.texto(&n.firma, &[]) else { return Ok(None) };
    if !firmada(&n, &sig, &CLAVES) {
        return Err(format!("el instalador de la {} no va firmado con una clave de las nuestras", n.version));
    }
    let ruta = carpeta.join(format!("Claudito-Setup-{}.exe", n.version));
    if fs::read(&ruta).map_or(true, |b| sha256(&b) != n.sha256) {
        let Some(b) = red.pedir(&n.url, &[], MAX) else { return Ok(None) };
        if sha256(&b) != n.sha256 {
            return Err(format!("el instalador de la {} no es el que anuncia GitHub", n.version));
        }
        comun::archivos::escribir(&ruta, b).map_err(|e| e.to_string())?;
    }
    Ok(Some(Lista { version: n.version, ruta, sha256: n.sha256 }))
}

/// Lo abre: cierra este Claudito, pone el nuevo y lo abre.
pub fn poner(l: &Lista, instalado: &Path, apuntes: &Path) -> io::Result<Child> {
    if sha256(&fs::read(&l.ruta)?) != l.sha256 {
        return Err(io::Error::other("el instalador bajado ha cambiado")); // puede llevar horas ahí
    }
    let con = |k: &str, r: &Path| format!("/{k}={}", r.display());
    Command::new(&l.ruta).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/UPDATE=1", &con("DIR", instalado), &con("LOG", apuntes)])
        .current_dir(l.ruta.parent().unwrap_or(instalado)).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
}

/// Cuántas veces se intentó hoy, con el texto de los ajustes: «1.2.3:1:2026-12-15».
pub fn intentos(guardado: &str, v: Version, hoy: &str) -> u32 {
    let p: Vec<&str> = guardado.split(':').collect();
    if p.len() == 3 && p[0] == v.to_string() && p[2] == hoy { p[1].parse().unwrap_or(0) } else { 0 }
}

pub fn uno_mas(guardado: &str, v: Version, hoy: &str) -> String {
    format!("{v}:{}:{hoy}", intentos(guardado, v, hoy) + 1)
}
