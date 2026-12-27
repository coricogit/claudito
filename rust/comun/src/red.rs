//! Pedir cosas por HTTPS, con los certificados de Windows.
use std::{io::Read, time::Duration};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fallo { Estado(u16), SinRed }

pub struct Red(ureq::Agent);

impl Red {
    /// `quien` es el nombre de la app, sin nada del usuario.
    pub fn nueva(quien: &str, segundos: u64) -> Self {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        Self(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(segundos))).user_agent(quien).https_only(true).tls_config(tls).build().into())
    }

    /// None sin red, con error o si pasa de `max` bytes.
    pub fn pedir(&self, url: &str, campos: &[(&str, &str)], max: u64) -> Option<Vec<u8>> {
        let mut r = self.0.get(url).query_pairs(campos.iter().copied()).header("Accept", "application/json, */*").call().ok()?;
        let mut v = vec![];
        r.body_mut().as_reader().take(max + 1).read_to_end(&mut v).ok()?;
        (v.len() as u64 <= max).then_some(v)
    }

    /// Con esas cabeceras, y con el motivo si falla.
    pub fn pedir_con(&self, url: &str, cabeceras: &[(&str, &str)], max: u64) -> Result<Vec<u8>, Fallo> {
        let mut r = cabeceras.iter().fold(self.0.get(url), |r, c| r.header(c.0, c.1)).call().map_err(|e| match e {
            ureq::Error::StatusCode(n) => Fallo::Estado(n),
            _ => Fallo::SinRed,
        })?;
        let mut v = vec![];
        r.body_mut().as_reader().take(max).read_to_end(&mut v).map_err(|_| Fallo::SinRed)?;
        Ok(v)
    }

    pub fn texto(&self, url: &str, campos: &[(&str, &str)]) -> Option<String> {
        String::from_utf8(self.pedir(url, campos, 2 << 20)?).ok()
    }
}
