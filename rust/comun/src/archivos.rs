use crate::{hora, ventana::datos_locales};
use serde_json::{json, Value};
use std::{fs, io, io::Write, path::Path, path::PathBuf, sync::Mutex, thread::sleep, time::Duration, time::SystemTime};


/// Escribe el archivo entero o nada: primero uno temporal y luego lo cambia de nombre.
pub fn escribir(ruta: &Path, datos: impl AsRef<[u8]>) -> io::Result<()> {
    if let Some(carpeta) = ruta.parent() {
        fs::create_dir_all(carpeta)?;
    }
    let mut tmp = ruta.as_os_str().to_owned();
    tmp.push(".tmp");
    fs::write(&tmp, datos)?;
    // Falla si otro programa lo está leyendo justo ahora: se insiste un poco.
    let mut r = fs::rename(&tmp, ruta);
    for i in 1..12 {
        match &r {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => sleep(Duration::from_millis(10 * i)),
            _ => break,
        }
        r = fs::rename(&tmp, ruta);
    }
    if r.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    r
}

/// None si no está. Si justo lo están cambiando, espera un momento.
pub fn leer(ruta: &Path) -> Option<String> {
    for i in 1..6 {
        match fs::read_to_string(ruta) {
            Ok(t) => return Some(t),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => sleep(Duration::from_millis(15 * i)),
            Err(_) => return None,
        }
    }
    None
}

/// CORICO_DIR cambia la carpeta, para las pruebas.
pub fn base() -> PathBuf {
    std::env::var_os("CORICO_DIR").map_or_else(|| datos_locales().join("corico"), PathBuf::from)
}

pub fn json_de(ruta: &Path) -> Value {
    leer(ruta).and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or_default()
}

pub fn guardar_json(ruta: &Path, v: &Value) -> io::Result<()> {
    escribir(ruta, serde_json::to_string_pretty(v)?)
}

/// La fecha y el tamaño de un archivo: cambian cuando cambia.
pub type Firma = Option<(SystemTime, u64)>;

pub fn firma(ruta: &Path) -> Firma {
    let m = fs::metadata(ruta).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// Una línea en un registro, con la fecha. Empieza de cero cuando crece demasiado.
pub fn apuntar(ruta: &Path, quien: &str, texto: &str) {
    static UNO: Mutex<()> = Mutex::new(());
    let _uno = UNO.lock();
    let l = hora::local(hora::ahora());
    let grande = fs::metadata(ruta).is_ok_and(|m| m.len() > 200_000);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).write(true).append(!grande).truncate(grande).open(ruta) {
        // De una vez, para que no se quede a medias si la app se cierra.
        let _ = f.write_all(format!("{:04}-{:02}-{:02} {}:{:02} {quien}: {texto}\n", l.ano, l.mes, l.dia, l.hhmm(), l.segundo).as_bytes());
    }
}

/// ajustes.json: un campo, sin tocar los demás.
pub fn de_la_app(campo: &str) -> Value {
    json_de(&base().join("ajustes.json"))[campo].take()
}

pub fn poner_en_la_app(campo: &str, v: Option<Value>) -> io::Result<()> {
    static UNO: Mutex<()> = Mutex::new(());
    let _uno = UNO.lock();
    let ruta = base().join("ajustes.json");
    let mut todo = json_de(&ruta);
    if !todo.is_object() {
        todo = json!({});
    }
    let o = todo.as_object_mut().expect("objeto");
    match v {
        Some(v) => drop(o.insert(campo.to_owned(), v)),
        None => drop(o.shift_remove(campo)),
    }
    guardar_json(&ruta, &todo)
}
