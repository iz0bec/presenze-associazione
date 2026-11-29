// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Trasporto HTTP del desktop con ureq e TLS del sistema (vale anche un certificato interno se il computer lo considera attendibile; in più si può indicare un certificato PEM).
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

use ga_api::{Errore, Risposta, Trasporto};

pub struct Rete {
    agente: ureq::Agent,
}

impl Rete {
    pub fn nuova(ca_pem: Option<&[u8]>) -> Result<Self, Errore> {
        let mut tls = native_tls::TlsConnector::builder();
        if let Some(pem) = ca_pem {
            let ca = native_tls::Certificate::from_pem(pem)
                .map_err(|e| Errore(format!("Certificato CA non valido: {e}")))?;
            tls.add_root_certificate(ca);
        }
        let tls = tls.build().map_err(|e| Errore(format!("TLS: {e}")))?;
        let agente = ureq::AgentBuilder::new()
            .tls_connector(Arc::new(tls))
            .timeout(Duration::from_secs(8))
            .build();
        Ok(Self { agente })
    }
}

impl Trasporto for Rete {
    fn esegui(
        &self,
        metodo: &str,
        url: &str,
        intestazioni: &[(String, String)],
        corpo: &[u8],
    ) -> Result<Risposta, Errore> {
        let mut r = self.agente.request(metodo, url);
        for (k, v) in intestazioni {
            r = r.set(k, v);
        }
        let risposta = match if corpo.is_empty() {
            r.call()
        } else {
            r.send_bytes(corpo)
        } {
            Ok(x) => x,
            Err(ureq::Error::Status(_, x)) => x,
            Err(e) => return Err(Errore(format!("Gestionale non raggiungibile: {e}"))),
        };
        let stato = risposta.status();
        let intestazioni: BTreeMap<String, String> = risposta
            .headers_names()
            .into_iter()
            .filter_map(|n| risposta.header(&n).map(|v| (n.to_lowercase(), v.to_string())))
            .collect();
        let mut corpo = Vec::new();
        risposta
            .into_reader()
            .take(4 * 1024 * 1024)
            .read_to_end(&mut corpo)
            .map_err(|e| Errore(format!("Risposta interrotta: {e}")))?;
        Ok(Risposta {
            stato,
            intestazioni,
            corpo,
        })
    }
}
