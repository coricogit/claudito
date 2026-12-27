//! Las carpetas de Claudito y de Claude Code, y los nombres de los proyectos.
use comun::archivos;
use std::{fs, io, path::{Component, Path, PathBuf}, sync::atomic::{AtomicU32, Ordering}, thread::sleep, time::Duration};

/// %LOCALAPPDATA%\claudito. CLAUDITO_DIR la cambia, para las pruebas.
pub fn datos() -> PathBuf {
    std::env::var_os("CLAUDITO_DIR").filter(|d| !d.is_empty()).map_or_else(|| comun::ventana::datos_locales().join("claudito"), PathBuf::from)
}

pub fn casa() -> PathBuf {
    std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default()
}

/// La carpeta de Claude Code: ~/.claude, o la que diga CLAUDE_CONFIG_DIR.
pub fn de_claude() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()).map_or_else(|| casa().join(".claude"), PathBuf::from)
}

/// Como `archivos::escribir`, con un temporal propio: varios procesos pueden escribir el mismo a la vez.
pub fn escribir(ruta: &Path, prefijo: &str, datos: &str) -> io::Result<()> {
    static N: AtomicU32 = AtomicU32::new(0);
    let carpeta = ruta.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(carpeta)?;
    let tmp = carpeta.join(format!("{prefijo}{}-{}.tmp", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
    fs::write(&tmp, datos)?;
    let mut r = fs::rename(&tmp, ruta);
    for _ in 0..40 {
        match &r {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => sleep(Duration::from_millis(25)), // otro lo está leyendo
            _ => break,
        }
        r = fs::rename(&tmp, ruta);
    }
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

/// Sin «.», «..» ni barras de más.
pub fn normal(p: &str) -> PathBuf {
    let mut v = PathBuf::new();
    for c in Path::new(&p.replace('/', "\\")).components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => drop(v.pop()),
            c => v.push(c),
        }
    }
    v
}

pub fn misma(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().trim_end_matches('\\').eq_ignore_ascii_case(b.to_string_lossy().trim_end_matches('\\'))
}

/// El último nombre de una ruta, o la ruta entera si no tiene.
pub fn nombre(p: &Path) -> String {
    p.file_name().map_or_else(|| p.to_string_lossy().into_owned(), |n| n.to_string_lossy().into_owned())
}

/// Lo que va detrás de la última barra, de cualquiera de las dos.
pub fn cola(p: &str) -> &str {
    p.rsplit(['/', '\\']).next().unwrap_or("")
}

/// El repositorio de un «worktree» de git, si `d` lo es: su .git es un archivo que dice «gitdir: <repo>/.git/worktrees/<nombre>». La app de escritorio
/// abre cada sesión en uno, con un nombre inventado: el proyecto sigue siendo el repositorio.
pub fn repo_principal(d: &Path) -> Option<PathBuf> {
    let git = d.join(".git");
    if !git.is_file() {
        return None;
    }
    let t = archivos::leer(&git)?;
    let destino = t.lines().next()?.trim().strip_prefix("gitdir:")?.trim();
    let destino = normal(&d.join(destino).to_string_lossy());
    let padre = destino.parent()?;
    (padre.file_name()? == "worktrees").then(|| padre.parent()?.parent().map(Path::to_owned))?
}

/// La carpeta con .git que contiene a `d`, o ella misma.
pub fn raiz_git(d: &Path) -> Option<&Path> {
    d.ancestors().find(|a| a.join(".git").exists())
}
