// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Rete dell'ESP32: Wi-Fi, ora da internet (SNTP, fuso italiano) e trasporto HTTPS con i certificati pubblici di ESP-IDF più una CA interna facoltativa.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::collections::BTreeMap;
use std::time::Duration;

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::http::client::{Configuration, EspHttpConnection};
use esp_idf_svc::http::Method;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sntp::{EspSntp, SyncStatus};
use esp_idf_svc::tls::X509;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration as WifiConfig, EspWifi};
use ga_api::{Errore, Risposta, Trasporto};

/// Intestazioni della risposta che servono al protocollo (ESP-IDF non le elenca tutte).
const INTESTAZIONI: [&str; 5] = ["content-type", "content-digest", "signature", "signature-input", "location"];

pub struct Wifi {
    pub wifi: BlockingWifi<EspWifi<'static>>,
}

impl Wifi {
    pub fn nuovo(modem: Modem<'static>, eventi: EspSystemEventLoop, nvs: EspDefaultNvsPartition) -> anyhow::Result<Self> {
        let wifi = BlockingWifi::wrap(EspWifi::new(modem, eventi.clone(), Some(nvs))?, eventi)?;
        Ok(Self { wifi })
    }

    pub fn collega(&mut self, ssid: &str, password: &str) -> anyhow::Result<()> {
        let conf = ClientConfiguration {
            ssid: ssid.try_into().map_err(|_| anyhow::anyhow!("SSID troppo lungo"))?,
            password: password.try_into().map_err(|_| anyhow::anyhow!("password troppo lunga"))?,
            auth_method: if password.is_empty() { AuthMethod::None } else { AuthMethod::WPA2Personal },
            ..Default::default()
        };
        self.wifi.set_configuration(&WifiConfig::Client(conf))?;
        if !self.wifi.is_started()? {
            self.wifi.start()?;
        }
        self.wifi.connect()?;
        self.wifi.wait_netif_up()?;
        Ok(())
    }

    pub fn collegato(&self) -> bool {
        self.wifi.is_connected().unwrap_or(false)
    }
}

/// Ora da internet con il fuso italiano (ora legale compresa).
pub fn sincronizza_ora() -> anyhow::Result<EspSntp<'static>> {
    std::env::set_var("TZ", "CET-1CEST,M3.5.0,M10.5.0/3");
    unsafe { esp_idf_svc::sys::tzset() };
    let sntp = EspSntp::new_default()?;
    for _ in 0..100 {
        if sntp.get_sync_status() == SyncStatus::Completed {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(sntp)
}

/// «HH:MM» dell'ora locale (vuoto se l'ora non è ancora sincronizzata).
pub fn ora_locale() -> String {
    let adesso = ga_api::tempo::adesso();
    if adesso < 1_700_000_000 {
        return String::new();
    }
    let mut tm: esp_idf_svc::sys::tm = unsafe { std::mem::zeroed() };
    let t: esp_idf_svc::sys::time_t = adesso as _;
    unsafe { esp_idf_svc::sys::localtime_r(&t, &mut tm) };
    format!("{:02}:{:02}", tm.tm_hour, tm.tm_min)
}

/// «sab 12/12/2026» dall'ora di sistema (vuoto finché l'ora non è sincronizzata).
pub fn data_locale() -> String {
    let adesso = ga_api::tempo::adesso();
    if adesso < 1_700_000_000 {
        return String::new();
    }
    let mut tm: esp_idf_svc::sys::tm = unsafe { std::mem::zeroed() };
    let t: esp_idf_svc::sys::time_t = adesso as _;
    unsafe { esp_idf_svc::sys::localtime_r(&t, &mut tm) };
    const GIORNI: [&str; 7] = ["dom", "lun", "mar", "mer", "gio", "ven", "sab"];
    format!(
        "{} {:02}/{:02}/{}",
        GIORNI[(tm.tm_wday.rem_euclid(7)) as usize],
        tm.tm_mday,
        tm.tm_mon + 1,
        tm.tm_year + 1900
    )
}

pub struct Https {
    ca: Option<&'static [u8]>,
}

impl Https {
    /// `ca_pem`: certificato della CA interna (se il gestionale non ha un certificato pubblico).
    pub fn nuovo(ca_pem: Option<String>) -> Self {
        let ca = ca_pem.map(|p| {
            let mut b = p.into_bytes();
            b.push(0);
            &*Box::leak(b.into_boxed_slice())
        });
        Self { ca }
    }
}

impl Trasporto for Https {
    fn esegui(&self, metodo: &str, url: &str, intestazioni: &[(String, String)], corpo: &[u8]) -> Result<Risposta, Errore> {
        let rete = |e: &dyn std::fmt::Display| Errore(format!("Gestionale non raggiungibile: {e}"));
        let config = Configuration {
            timeout: Some(Duration::from_secs(10)),
            crt_bundle_attach: if self.ca.is_none() { Some(esp_idf_svc::sys::esp_crt_bundle_attach) } else { None },
            server_certificate: self.ca.map(X509::pem_until_nul),
            buffer_size: Some(2048),
            buffer_size_tx: Some(2048),
            ..Default::default()
        };
        let mut c = EspHttpConnection::new(&config).map_err(|e| rete(&e))?;
        let lunghezza = corpo.len().to_string();
        let mut int: Vec<(&str, &str)> = intestazioni.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        if !corpo.is_empty() {
            int.push(("Content-Length", lunghezza.as_str()));
        }
        let metodo = match metodo {
            "POST" => Method::Post,
            "PUT" => Method::Put,
            "DELETE" => Method::Delete,
            _ => Method::Get,
        };
        c.initiate_request(metodo, url, &int).map_err(|e| rete(&e))?;
        if !corpo.is_empty() {
            c.write_all(corpo).map_err(|e| rete(&e))?;
        }
        c.initiate_response().map_err(|e| rete(&e))?;
        let stato = c.status();
        let mut mappa = BTreeMap::new();
        for nome in INTESTAZIONI {
            if let Some(v) = c.header(nome) {
                mappa.insert(nome.to_string(), v.to_string());
            }
        }
        let mut dati = Vec::new();
        let mut buf = [0u8; 1024];
        loop {
            let n = c.read(&mut buf).map_err(|e| rete(&e))?;
            if n == 0 || dati.len() > 256 * 1024 {
                break;
            }
            dati.extend_from_slice(&buf[..n]);
        }
        Ok(Risposta { stato, intestazioni: mappa, corpo: dati })
    }
}
