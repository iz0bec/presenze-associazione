// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Archivio dello stato nella NVS dell'ESP32 (spazio «presenze»): configurazione, chiavi, coda e impostazioni del dispositivo.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::sync::Mutex;

use esp_idf_svc::nvs::{EspNvs, EspNvsPartition, NvsDefault};
use ga_api::{Archivio, Errore};

pub struct Nvs {
    nvs: Mutex<EspNvs<NvsDefault>>,
}

impl Nvs {
    pub fn nuova(partizione: EspNvsPartition<NvsDefault>) -> anyhow::Result<Self> {
        Ok(Self { nvs: Mutex::new(EspNvs::new(partizione, "presenze", true)?) })
    }

    pub fn testo(&self, nome: &str) -> Option<String> {
        self.leggi(nome).and_then(|b| String::from_utf8(b).ok())
    }

    pub fn imposta(&self, nome: &str, valore: &str) -> Result<(), Errore> {
        self.scrivi(nome, valore.as_bytes())
    }

    pub fn cancella_tutto(&self) {
        let n = self.nvs.lock().unwrap();
        for k in ["config", "chiavi", "coda", "wifi_ssid", "wifi_pass", "postazione", "ca_pem"] {
            let _ = n.remove(k);
        }
    }
}

impl Archivio for Nvs {
    fn leggi(&self, nome: &str) -> Option<Vec<u8>> {
        let n = self.nvs.lock().ok()?;
        let lunghezza = n.blob_len(nome).ok()??;
        let mut buf = vec![0u8; lunghezza];
        n.get_blob(nome, &mut buf).ok()?.map(|b| b.to_vec())
    }

    fn scrivi(&self, nome: &str, dati: &[u8]) -> Result<(), Errore> {
        self.nvs
            .lock()
            .map_err(|_| Errore("NVS occupata".into()))?
            .set_blob(nome, dati)
            .map_err(|e| Errore(format!("Memoria del dispositivo: {e}")))
    }
}
