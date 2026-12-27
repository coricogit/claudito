//! Lo que decide si una actualización es de fiar. No toca la red, así se puede probar.
//! La firma es la misma que comprueban las versiones de C# y Python: una versión en Rust firmada con las claves de
//! siempre la aceptan las copias que ya están instaladas.
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fmt;

/// Las claves públicas del dueño: la de siempre y la de reserva.
pub const CLAVES: [&str; 2] = [
    "3bcf99683ce1b276eaf0c40da8ca6a2ed5a6ac6093bb3c6e927e617a6dc7d3db",
    "b46ff1ed99c408ad2202ae0c197bd9234f5d6a20a61260cee0c37467efdab472",
];
const SITIO: &str = "https://github.com/";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

impl Version {
    /// De una etiqueta como «v1.2.3» o «v1.2».
    pub fn de_etiqueta(etiqueta: &str) -> Option<Self> {
        let partes: Vec<&str> = etiqueta.strip_prefix('v')?.split('.').collect();
        let bien = |p: &&str| !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit());
        if !(2..=3).contains(&partes.len()) || !partes.iter().all(bien) {
            return None;
        }
        let n = |i: usize| partes.get(i).map_or(Some(0), |p| p.parse().ok());
        Some(Self(n(0)?, n(1)?, n(2)?))
    }
}

/// De quién es la actualización: su nombre va en el texto firmado, así una firma no sirve para otra app.
#[derive(Clone, Copy, Debug)]
pub struct App {
    pub nombre: &'static str,
    pub archivo: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Publicada {
    pub version: Version,
    pub url: String,
    pub url_firma: String,
}

impl App {
    /// Lo que se firma: la versión y el SHA-256, para que una firma no pase a otro archivo.
    pub fn texto_firmado(&self, version: Version, sha256: &str) -> Vec<u8> {
        format!("{} update\nversion {version}\nsha256 {sha256}\n", self.nombre).into_bytes()
    }

    /// La versión más nueva en la respuesta de GitHub. Borradores, preliminares y las que vienen sin firma no cuentan.
    pub fn mas_nueva(&self, json: &str, actual: Version) -> Option<Publicada> {
        let raiz: Value = serde_json::from_str(json).ok()?;
        let si = |k: &str| raiz.get(k).and_then(Value::as_bool) == Some(true);
        if si("draft") || si("prerelease") {
            return None;
        }
        let version = Version::de_etiqueta(raiz.get("tag_name")?.as_str()?)?;
        if version <= actual {
            return None;
        }
        let firma = format!("{}.sig", self.archivo);
        let (mut url, mut url_firma) = (None, None);
        for a in raiz.get("assets")?.as_array()? {
            let campo = |k: &str| a.get(k).and_then(Value::as_str);
            let (Some(nombre), Some(u)) = (campo("name"), campo("browser_download_url")) else { continue };
            if !u.starts_with(SITIO) {
                continue;
            }
            if nombre == self.archivo {
                url = Some(u.to_owned());
            } else if nombre == firma {
                url_firma = Some(u.to_owned());
            }
        }
        Some(Publicada { version, url: url?, url_firma: url_firma? })
    }

    /// ¿El .sig firma esta versión y este SHA-256 con una de las claves?
    pub fn firma_buena(&self, sig_json: &str, version: Version, sha256: &str, claves: &[&str]) -> bool {
        let firma = serde_json::from_str::<Value>(sig_json).ok().and_then(|v| de_hex(v.get("signature")?.as_str()?));
        let Some(firma) = firma else { return false };
        let texto = self.texto_firmado(version, sha256);
        claves.iter().filter_map(|c| de_hex(c)).any(|c| verificar(&c, &texto, &firma))
    }
}

pub fn verificar(publica: &[u8], mensaje: &[u8], firma: &[u8]) -> bool {
    let (Ok(p), Ok(f)) = (<&[u8; 32]>::try_from(publica), Signature::from_slice(firma)) else { return false };
    VerifyingKey::from_bytes(p).is_ok_and(|k| k.verify_strict(mensaje, &f).is_ok())
}

pub fn sha256(datos: &[u8]) -> String {
    Sha256::digest(datos).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn de_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const APP: App = App { nombre: "Corico Mouse", archivo: "CoricoMouse.exe" };
    // RFC 8032, 7.1, prueba 1 (mensaje vacío).
    const RFC_PUBLICA: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";
    const RFC_FIRMA: &str = "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b";
    // Hechas con ed25519.py de Claudito y la clave privada 00 01 02 … 1f.
    const PUBLICA: &str = "03a107bff3ce10be1d70dd18e74bc09967e4d6309ba50d5f1ddc8664125531b8";
    const FIRMA: &str = "e4aec89f321483d0525599a5dbb2a627cc36de3e3544d8b3ea41fcd95c1f35a4e69cdee680e901ab72bc0b3996fa8edcf9a8a8750e0a72e11941954fe46a1d0c";

    fn h(s: &str) -> Vec<u8> {
        de_hex(s).unwrap()
    }

    #[test]
    fn vector_del_rfc() {
        assert!(verificar(&h(RFC_PUBLICA), b"", &h(RFC_FIRMA)));
        assert!(!verificar(&h(RFC_PUBLICA), &[1], &h(RFC_FIRMA)));
        let mut mala = h(RFC_FIRMA);
        mala[5] ^= 1;
        assert!(!verificar(&h(RFC_PUBLICA), b"", &mala));
        assert!(!verificar(&h(RFC_PUBLICA), b"", &h(RFC_FIRMA)[..63]));
    }

    #[test]
    fn no_acepta_la_segunda_forma_de_s() {
        let l = h("edd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010");
        let mut firma = h(RFC_FIRMA);
        let mut acarreo = 0u16;
        for i in 0..32 {
            let suma = u16::from(firma[32 + i]) + u16::from(l[i]) + acarreo;
            firma[32 + i] = suma as u8;
            acarreo = suma >> 8;
        }
        assert!(!verificar(&h(RFC_PUBLICA), b"", &firma));
    }

    #[test]
    fn la_firma_de_python_vale_y_no_se_mueve() {
        let ab = "ab".repeat(32);
        let sig = format!(r#"{{"version": "0.3.0", "signature": "{FIRMA}"}}"#);
        assert!(APP.firma_buena(&sig, Version(0, 3, 0), &ab, &[PUBLICA]));
        assert!(!APP.firma_buena(&sig, Version(0, 3, 1), &ab, &[PUBLICA]));
        assert!(!APP.firma_buena(&sig, Version(0, 3, 0), &"cd".repeat(32), &[PUBLICA]));
        assert!(!APP.firma_buena(&sig, Version(0, 3, 0), &ab, &CLAVES));
        let otra = App { nombre: "Claudito", ..APP };
        assert!(!otra.firma_buena(&sig, Version(0, 3, 0), &ab, &[PUBLICA]));
        for malo in ["no es json", r#"{"signature": "zz"}"#, r#"{"signature": "ñ"}"#, "{}"] {
            assert!(!APP.firma_buena(malo, Version(0, 3, 0), &ab, &[PUBLICA]), "{malo}");
        }
    }

    fn publicada(tag: &str, previa: bool, firma: bool, sitio: &str) -> String {
        let mut a = vec![format!(r#"{{"name":"CoricoMouse.exe","browser_download_url":"{sitio}x/{tag}/CoricoMouse.exe"}}"#)];
        if firma {
            a.push(format!(r#"{{"name":"CoricoMouse.exe.sig","browser_download_url":"{sitio}x/{tag}/CoricoMouse.exe.sig"}}"#));
        }
        format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":{previa},"assets":[{}]}}"#, a.join(","))
    }

    #[test]
    fn encuentra_la_mas_nueva() {
        let v = Version(0, 2, 0);
        let p = APP.mas_nueva(&publicada("v0.3.0", false, true, SITIO), v).unwrap();
        assert_eq!(p.version, Version(0, 3, 0));
        assert!(p.url.ends_with("/v0.3.0/CoricoMouse.exe") && p.url_firma.ends_with("/v0.3.0/CoricoMouse.exe.sig"));
        assert_eq!(APP.mas_nueva(&publicada("v0.3", false, true, SITIO), v).unwrap().version, Version(0, 3, 0));
        for tag in ["v0.2.0", "v0.1.9", "0.3.0", "v0.3.0-beta"] {
            assert!(APP.mas_nueva(&publicada(tag, false, true, SITIO), v).is_none(), "{tag}");
        }
        assert!(APP.mas_nueva(&publicada("v0.3.0", true, true, SITIO), v).is_none());
        assert!(APP.mas_nueva(&publicada("v0.3.0", false, false, SITIO), v).is_none());
        assert!(APP.mas_nueva(&publicada("v0.3.0", false, true, "https://example.com/"), v).is_none());
        assert!(APP.mas_nueva("[]", v).is_none() && APP.mas_nueva("{", v).is_none());
    }

    #[test]
    fn texto_y_huella() {
        assert_eq!(APP.texto_firmado(Version(1, 2, 0), "x"), b"Corico Mouse update\nversion 1.2.0\nsha256 x\n");
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
