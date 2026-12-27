//! Lo poco que se lee y se guarda en HKEY_CURRENT_USER.
use crate::ventana::ancho;
use std::ptr::null_mut;
use windows_sys::Win32::System::Registry::*;

pub fn numero(clave: &str, nombre: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, ancho(clave).as_ptr(), ancho(nombre).as_ptr(), RRF_RT_REG_DWORD, null_mut(), (&raw mut v).cast(), &mut n)
    };
    (r == 0).then_some(v)
}

pub fn texto(clave: &str, nombre: &str) -> Option<String> {
    let mut b = vec![0u16; 2048];
    let mut n = (b.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, ancho(clave).as_ptr(), ancho(nombre).as_ptr(), RRF_RT_REG_SZ, null_mut(), b.as_mut_ptr().cast(), &mut n)
    };
    (r == 0).then(|| String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}

pub fn bytes(clave: &str, nombre: &str) -> Option<Vec<u8>> {
    let mut b = vec![0u8; 8192];
    let mut n = b.len() as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, ancho(clave).as_ptr(), ancho(nombre).as_ptr(), RRF_RT_REG_BINARY, null_mut(), b.as_mut_ptr().cast(), &mut n)
    };
    b.truncate(n as usize);
    (r == 0).then_some(b)
}

fn poner(clave: &str, nombre: &str, tipo: REG_VALUE_TYPE, datos: &[u8]) -> bool {
    let r = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, ancho(clave).as_ptr(), ancho(nombre).as_ptr(), tipo, datos.as_ptr().cast(), datos.len() as u32)
    };
    r == 0
}

pub fn poner_numero(clave: &str, nombre: &str, v: u32) -> bool {
    poner(clave, nombre, REG_DWORD, &v.to_le_bytes())
}

pub fn poner_texto(clave: &str, nombre: &str, v: &str) -> bool {
    let b: Vec<u8> = ancho(v).iter().flat_map(|c| c.to_le_bytes()).collect();
    poner(clave, nombre, REG_SZ, &b)
}

pub fn quitar(clave: &str, nombre: &str) {
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, ancho(clave).as_ptr(), ancho(nombre).as_ptr()) };
}

/// La clave entera, con lo que lleve dentro.
pub fn quitar_clave(clave: &str) {
    unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, ancho(clave).as_ptr()) };
}

const ARRANQUE: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Iniciar con Windows: el valor `nombre` de la clave Run.
pub fn arranca(nombre: &str) -> bool {
    texto(ARRANQUE, nombre).is_some()
}

/// `orden` es lo que se ejecuta al entrar, o None para que no arranque.
pub fn poner_arranque(nombre: &str, orden: Option<&str>) {
    match orden {
        Some(o) => drop(poner_texto(ARRANQUE, nombre, o)),
        None => quitar(ARRANQUE, nombre),
    }
}
