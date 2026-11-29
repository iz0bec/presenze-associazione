// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Client del lettore di presenze: abbinamento con invito, prova, postazioni, letture con coda persistente e invio a lotti cifrati e idempotenti. Rete e archivio li fornisce chi usa la libreria.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::collections::BTreeMap;

use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::chiavi::{self, b64url, Chiavi};
use crate::firma::{self, Messaggio};
use crate::{errore, jwe, tempo, Errore};

pub const WELL_KNOWN: &str = "/.well-known/gestione-associazione";
pub const API: &str = "/api/v1";
pub const LOTTO: usize = 200;

/// Risposta HTTP grezza: intestazioni con il nome in minuscolo.
#[derive(Debug, Clone, Default)]
pub struct Risposta {
    pub stato: u16,
    pub intestazioni: BTreeMap<String, String>,
    pub corpo: Vec<u8>,
}

/// La rete: `reqwest`/`ureq` sul desktop, il client HTTP di ESP-IDF sul dispositivo.
/// Un errore qui significa «gestionale non raggiungibile»: le letture restano in coda.
pub trait Trasporto {
    fn esegui(
        &self,
        metodo: &str,
        url: &str,
        intestazioni: &[(String, String)],
        corpo: &[u8],
    ) -> Result<Risposta, Errore>;
}

/// Dove si conserva lo stato: file sul desktop, NVS sull'ESP32. Nomi: `config`, `chiavi`, `coda`.
/// Le chiavi sono segrete: l'archivio deve proteggerle (permessi 600, NVS cifrata).
pub trait Archivio {
    fn leggi(&self, nome: &str) -> Option<Vec<u8>>;
    fn scrivi(&self, nome: &str, dati: &[u8]) -> Result<(), Errore>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Configurazione {
    pub url: String,
    pub nome: String,
    pub istanza: String,
    #[serde(default)]
    pub consenti_http: bool,
    pub istanza_gestionale: Option<String>,
    pub nome_gestionale: Option<String>,
    pub jwks_gestionale: Option<Value>,
    pub impronta: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lettura {
    pub id_locale: String,
    pub badge: String,
    pub momento: String,
    pub verso: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub postazione: Option<String>,
}

/// Esito di una lettura, come lo restituisce il gestionale (più `in_coda` locale).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Esito {
    pub id_locale: Option<String>,
    pub esito: String,
    pub verso: Option<String>,
    pub nome: Option<String>,
    pub messaggio: Option<String>,
    pub motivo: Option<String>,
}

impl Esito {
    /// Il testo da mostrare a chi timbra.
    pub fn testo(&self) -> String {
        self.messaggio
            .clone()
            .or_else(|| self.motivo.clone())
            .unwrap_or_else(|| self.esito.replace('_', " "))
    }

    pub fn riuscita(&self) -> bool {
        matches!(self.esito.as_str(), "registrata" | "gia_ricevuta")
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Postazione {
    pub codice: String,
    pub nome: String,
    #[serde(default)]
    pub luogo: String,
    pub modo: String,
}

pub struct Lettore<T: Trasporto, A: Archivio> {
    pub trasporto: T,
    pub archivio: A,
    pub config: Configurazione,
    chiavi: Option<Chiavi>,
}

fn casuale(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    OsRng.fill_bytes(&mut b);
    b
}

fn esadecimale(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn uuid4() -> String {
    let mut b = casuale(16);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h = esadecimale(&b);
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

impl<T: Trasporto, A: Archivio> Lettore<T, A> {
    pub fn nuovo(trasporto: T, archivio: A) -> Self {
        let config = archivio
            .leggi("config")
            .and_then(|d| serde_json::from_slice(&d).ok())
            .unwrap_or_default();
        let chiavi = archivio
            .leggi("chiavi")
            .and_then(|d| serde_json::from_slice::<Value>(&d).ok())
            .and_then(|v| Chiavi::importa(&v).ok());
        Self {
            trasporto,
            archivio,
            config,
            chiavi,
        }
    }

    pub fn inizializzato(&self) -> bool {
        self.chiavi.is_some() && !self.config.url.is_empty()
    }

    pub fn abbinato(&self) -> bool {
        self.inizializzato() && self.config.jwks_gestionale.is_some()
    }

    fn salva_config(&self) -> Result<(), Errore> {
        let dati = serde_json::to_vec_pretty(&self.config).map_err(|e| Errore(e.to_string()))?;
        self.archivio.scrivi("config", &dati)
    }

    /// Crea le chiavi del lettore e ricorda l'indirizzo del gestionale.
    pub fn inizializza(&mut self, url: &str, nome: &str, consenti_http: bool) -> Result<(), Errore> {
        let url = url.trim().trim_end_matches('/');
        let ammesso = url.starts_with("https://") || (consenti_http && url.starts_with("http://"));
        if !ammesso {
            return errore("L'indirizzo deve iniziare con https:// (http:// solo per prove)");
        }
        let chiavi = Chiavi::genera();
        self.archivio
            .scrivi("chiavi", chiavi.esporta().to_string().as_bytes())?;
        self.chiavi = Some(chiavi);
        self.config = Configurazione {
            url: url.into(),
            nome: nome.trim().into(),
            istanza: uuid4(),
            consenti_http,
            ..Default::default()
        };
        self.salva_config()
    }

    fn chiavi(&self) -> Result<&Chiavi, Errore> {
        self.chiavi
            .as_ref()
            .ok_or_else(|| Errore("Lettore non inizializzato".into()))
    }

    fn base_e_percorso(&self) -> (String, String) {
        let url = &self.config.url;
        let dopo = url.find("://").map(|i| i + 3).unwrap_or(0);
        match url[dopo..].find('/') {
            Some(i) => (
                url[..dopo + i].to_string(),
                url[dopo + i..].trim_end_matches('/').to_string(),
            ),
            None => (url.clone(), String::new()),
        }
    }

    fn richiesta(
        &self,
        metodo: &str,
        percorso: &str,
        corpo: &[u8],
        tipo: &str,
        extra: &[(&str, &str)],
        destinatario: &str,
    ) -> Result<(Risposta, Messaggio), Errore> {
        let (base, prefisso) = self.base_e_percorso();
        let firmato = format!("{prefisso}{percorso}");
        let (solo, query) = firmato.split_once('?').unwrap_or((&firmato, ""));
        let mut intestazioni: Vec<(String, String)> =
            vec![("Destinatario-Istanza".into(), destinatario.into())];
        intestazioni.extend(extra.iter().map(|(k, v)| (k.to_string(), v.to_string())));
        if !corpo.is_empty() {
            intestazioni.push(("Content-Type".into(), tipo.into()));
            intestazioni.push(("Content-Digest".into(), firma::content_digest(corpo)));
        }
        let mut msg = Messaggio {
            intestazioni: intestazioni
                .iter()
                .map(|(k, v)| (k.to_lowercase(), v.clone()))
                .collect(),
            metodo: metodo.into(),
            percorso: solo.into(),
            query: query.into(),
            ..Default::default()
        };
        let chiavi = self.chiavi()?;
        let nonce = b64url(&casuale(18));
        let (ingresso, valore) = firma::firma(
            &msg,
            &firma::componenti_richiesta(!corpo.is_empty()),
            &firma::parametri_firma(&chiavi.kid_firma(), tempo::adesso(), &nonce),
            &chiavi.firma,
        )?;
        intestazioni.push(("Signature-Input".into(), ingresso.clone()));
        intestazioni.push(("Signature".into(), valore.clone()));
        msg.intestazioni.insert("signature-input".into(), ingresso);
        msg.intestazioni.insert("signature".into(), valore);
        let risposta = self
            .trasporto
            .esegui(metodo, &format!("{base}{firmato}"), &intestazioni, corpo)?;
        Ok((risposta, msg))
    }

    fn verifica(&self, r: &Risposta, jwks: &Value, richiesta: Option<Messaggio>) -> Result<(), Errore> {
        if !firma::verifica_digest(
            r.intestazioni
                .get("content-digest")
                .map(String::as_str)
                .unwrap_or(""),
            &r.corpo,
        ) {
            return errore("Risposta con Content-Digest assente o errato");
        }
        let msg = Messaggio {
            intestazioni: r.intestazioni.clone(),
            stato: Some(r.stato),
            richiesta: richiesta.map(Box::new),
            ..Default::default()
        };
        firma::verifica_risposta(&msg, |kid| chiavi::chiave_firma_in(jwks, kid), tempo::adesso())
    }

    fn json(r: &Risposta) -> Result<Value, Errore> {
        let v: Value = serde_json::from_slice(&r.corpo)
            .map_err(|_| Errore(format!("Risposta non JSON (HTTP {})", r.stato)))?;
        if r.stato >= 400 {
            let dettaglio = v["detail"].as_str().or(v["title"].as_str()).unwrap_or("");
            return errore(format!("HTTP {}: {dettaglio}", r.stato));
        }
        Ok(v)
    }

    /// Descrizione e chiavi pubbliche del gestionale, verificate fra loro.
    pub fn scopri(&self) -> Result<(Value, Value), Errore> {
        let base = &self.config.url;
        let d = self
            .trasporto
            .esegui("GET", &format!("{base}{WELL_KNOWN}"), &[], &[])?;
        let j = self
            .trasporto
            .esegui("GET", &format!("{base}{WELL_KNOWN}/jwks.json"), &[], &[])?;
        if d.stato != 200 || j.stato != 200 {
            return errore(format!("{base} non risponde come Gestione Associazione"));
        }
        let descrizione = Self::json(&d)?;
        let jwks = Self::json(&j)?;
        if !descrizione["versioni_api"]
            .as_array()
            .is_some_and(|v| v.iter().any(|x| x == "v1"))
        {
            return errore("Il gestionale non offre l'API v1");
        }
        self.verifica(&d, &jwks, None)?;
        self.verifica(&j, &jwks, None)?;
        Ok((descrizione, jwks))
    }

    /// Usa l'invito dell'amministratore; restituisce l'impronta da confrontare.
    pub fn abbina(&mut self, invito: &str) -> Result<String, Errore> {
        let (descrizione, jwks_g) = self.scopri()?;
        let istanza_g = descrizione["istanza"].as_str().unwrap_or_default().to_string();
        let corpo = json!({"istanza": self.config.istanza, "nome": self.config.nome,
                           "tipo": "integrazione", "jwks": self.chiavi()?.jwks()});
        let (r, msg) = self.richiesta(
            "POST",
            &format!("{API}/abbinamenti"),
            corpo.to_string().as_bytes(),
            "application/json",
            &[("Invito", invito.trim())],
            &istanza_g,
        )?;
        self.verifica(&r, &jwks_g, Some(msg))?;
        let esito = Self::json(&r)?;
        let impronta = chiavi::impronta_abbinamento(&self.chiavi()?.jwks(), &jwks_g);
        if esito["impronta"] != impronta.as_str() {
            return errore("L'impronta delle due parti non coincide: abbinamento interrotto");
        }
        self.config.istanza_gestionale = Some(istanza_g);
        self.config.nome_gestionale = descrizione["nome"].as_str().map(String::from);
        self.config.jwks_gestionale = Some(jwks_g);
        self.config.impronta = Some(impronta.clone());
        self.salva_config()?;
        Ok(impronta)
    }

    /// Chiamata firmata (e, se `cifra`, con corpo JWE); restituisce il JSON (decifrato).
    pub fn chiama(
        &self,
        metodo: &str,
        percorso: &str,
        corpo: Option<&Value>,
        cifra: bool,
        extra: &[(&str, &str)],
    ) -> Result<Value, Errore> {
        let jwks = self
            .config
            .jwks_gestionale
            .as_ref()
            .ok_or_else(|| Errore("Lettore non abbinato".into()))?;
        let destinatario = self.config.istanza_gestionale.clone().unwrap_or_default();
        let (dati, tipo) = match corpo {
            None => (Vec::new(), "application/json"),
            Some(v) if cifra => (
                jwe::cifra(v.to_string().as_bytes(), &chiavi::chiave_cifratura_in(jwks)?)?.into_bytes(),
                jwe::TIPO,
            ),
            Some(v) => (v.to_string().into_bytes(), "application/json"),
        };
        let (r, msg) = self.richiesta(metodo, percorso, &dati, tipo, extra, &destinatario)?;
        self.verifica(&r, jwks, Some(msg))?;
        let cifrata = r
            .intestazioni
            .get("content-type")
            .is_some_and(|t| t.starts_with(jwe::TIPO));
        if cifrata && r.stato < 400 {
            let chiavi = self.chiavi()?;
            let testo = String::from_utf8_lossy(&r.corpo).to_string();
            let chiaro = jwe::decifra(&testo, &chiavi.cifratura, &chiavi.kid_cifratura())?;
            return serde_json::from_slice(&chiaro).map_err(|_| Errore("Contenuto cifrato non JSON".into()));
        }
        Self::json(&r)
    }

    pub fn prova(&self) -> Result<Value, Errore> {
        self.chiama("POST", &format!("{API}/prova"), Some(&json!({})), false, &[])
    }

    pub fn postazioni(&self) -> Result<Vec<Postazione>, Errore> {
        let v = self.chiama("GET", &format!("{API}/presenze/postazioni"), None, false, &[])?;
        serde_json::from_value(v["postazioni"].clone()).map_err(|e| Errore(e.to_string()))
    }

    fn coda(&self) -> Vec<Lettura> {
        self.archivio
            .leggi("coda")
            .and_then(|d| serde_json::from_slice(&d).ok())
            .unwrap_or_default()
    }

    fn salva_coda(&self, coda: &[Lettura]) -> Result<(), Errore> {
        self.archivio.scrivi(
            "coda",
            &serde_json::to_vec(coda).map_err(|e| Errore(e.to_string()))?,
        )
    }

    pub fn in_coda(&self) -> usize {
        self.coda().len()
    }

    /// Mette la lettura in coda e prova subito a inviarla. `verso`: automatico, entrata, uscita;
    /// `momento`: secondi Unix (None = adesso). Se il gestionale non risponde l'esito è `in_coda`.
    pub fn leggi(
        &self,
        badge: &str,
        verso: &str,
        postazione: Option<&str>,
        momento: Option<i64>,
    ) -> Result<Esito, Errore> {
        let badge = badge.trim();
        if badge.is_empty() {
            return errore("Numero del badge vuoto");
        }
        let lettura = Lettura {
            id_locale: esadecimale(&casuale(16)),
            badge: badge.into(),
            momento: tempo::rfc3339(momento.unwrap_or_else(tempo::adesso)),
            verso: verso.into(),
            postazione: postazione.filter(|p| !p.is_empty()).map(String::from),
        };
        let id = lettura.id_locale.clone();
        let mut coda = self.coda();
        coda.push(lettura);
        self.salva_coda(&coda)?;
        match self.invia() {
            Ok(esiti) => Ok(esiti
                .into_iter()
                .find(|e| e.id_locale.as_deref() == Some(&id))
                .unwrap_or(Esito {
                    esito: "in_coda".into(),
                    ..Default::default()
                })),
            Err(e) => Ok(Esito {
                id_locale: Some(id),
                esito: "in_coda".into(),
                messaggio: Some(format!("Lettura salvata, sarà inviata appena possibile ({e})")),
                ..Default::default()
            }),
        }
    }

    /// Invia la coda a lotti; toglie le letture che hanno ricevuto un esito.
    pub fn invia(&self) -> Result<Vec<Esito>, Errore> {
        let mut tutti = Vec::new();
        loop {
            let coda = self.coda();
            if coda.is_empty() {
                return Ok(tutti);
            }
            let lotto: Vec<Lettura> = coda.iter().take(LOTTO).cloned().collect();
            let ids: String = lotto.iter().map(|l| l.id_locale.as_str()).collect();
            let chiave = esadecimale(&Sha256::digest(ids.as_bytes()))[..40].to_string();
            let risposta = self.chiama(
                "POST",
                &format!("{API}/presenze/timbrature"),
                Some(&json!({"timbrature": lotto})),
                true,
                &[("Idempotency-Key", chiave.as_str())],
            )?;
            let esiti: Vec<Esito> =
                serde_json::from_value(risposta["esiti"].clone()).map_err(|e| Errore(e.to_string()))?;
            let fatti: Vec<&str> = esiti.iter().filter_map(|e| e.id_locale.as_deref()).collect();
            let resto: Vec<Lettura> = self
                .coda()
                .into_iter()
                .filter(|l| !fatti.contains(&l.id_locale.as_str()))
                .collect();
            self.salva_coda(&resto)?;
            let pieno = lotto.len() == LOTTO;
            tutti.extend(esiti);
            if !pieno {
                return Ok(tutti);
            }
        }
    }
}
