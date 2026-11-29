// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Firma dei messaggi HTTP (RFC 9421, profilo ga-v1 del gestionale): Content-Digest, base della firma, firma delle richieste, verifica delle risposte legate alla richiesta.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::collections::BTreeMap;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::sf::{self, Parametri, Valore};
use crate::{errore, Errore};

pub const ETICHETTA: &str = "ga";
pub const TAG: &str = "ga-v1";
pub const TOLLERANZA: i64 = 300;

/// Vista neutra di un messaggio HTTP; intestazioni con il nome in minuscolo.
#[derive(Debug, Clone, Default)]
pub struct Messaggio {
    pub intestazioni: BTreeMap<String, String>,
    pub metodo: String,
    pub percorso: String,
    pub query: String,
    pub stato: Option<u16>,
    pub richiesta: Option<Box<Messaggio>>,
}

pub fn content_digest(corpo: &[u8]) -> String {
    format!(
        "sha-256={}",
        sf::scrivi_elemento(&Valore::Byte(Sha256::digest(corpo).to_vec()))
    )
}

pub fn verifica_digest(intestazione: &str, corpo: &[u8]) -> bool {
    match sf::leggi_dizionario(intestazione) {
        Ok(d) => d.iter().any(|(k, (v, _))| {
            k == "sha-256" && matches!(v, Valore::Byte(b) if b.as_slice() == Sha256::digest(corpo).as_slice())
        }),
        Err(_) => false,
    }
}

fn componente(nome: &str) -> (Valore, Parametri) {
    (Valore::Stringa(nome.into()), vec![])
}

/// Componenti firmati nelle richieste (con il corpo si aggiunge content-digest).
pub fn componenti_richiesta(con_corpo: bool) -> Vec<(Valore, Parametri)> {
    let mut c: Vec<_> = ["@method", "@path", "@query", "destinatario-istanza"]
        .iter()
        .map(|n| componente(n))
        .collect();
    if con_corpo {
        c.push(componente("content-digest"));
    }
    c
}

/// Componenti richiesti nelle risposte, legate alla firma della richiesta.
pub fn componenti_risposta() -> Vec<(Valore, Parametri)> {
    vec![
        componente("@status"),
        componente("content-digest"),
        (
            Valore::Stringa("signature".into()),
            vec![
                ("req".into(), Valore::Booleano(true)),
                ("key".into(), Valore::Stringa(ETICHETTA.into())),
            ],
        ),
    ]
}

pub fn parametri_firma(keyid: &str, adesso: i64, nonce: &str) -> Parametri {
    vec![
        ("created".into(), Valore::Intero(adesso)),
        ("expires".into(), Valore::Intero(adesso + TOLLERANZA)),
        ("nonce".into(), Valore::Stringa(nonce.into())),
        ("keyid".into(), Valore::Stringa(keyid.into())),
        ("alg".into(), Valore::Stringa("ed25519".into())),
        ("tag".into(), Valore::Stringa(TAG.into())),
    ]
}

fn valore_componente(msg: &Messaggio, nome: &str, parametri: &Parametri) -> Result<String, Errore> {
    let mut msg = msg;
    let mut chiave = None;
    for (n, v) in parametri {
        match (n.as_str(), v) {
            ("req", Valore::Booleano(true)) => {
                msg = msg
                    .richiesta
                    .as_deref()
                    .ok_or_else(|| Errore(format!("{nome};req senza richiesta")))?
            }
            ("key", Valore::Stringa(k)) => chiave = Some(k.clone()),
            _ => return errore(format!("Parametro non supportato su {nome}")),
        }
    }
    if let Some(speciale) = nome.strip_prefix('@') {
        return match speciale {
            "method" => Ok(msg.metodo.clone()),
            "path" => Ok(if msg.percorso.is_empty() {
                "/".into()
            } else {
                msg.percorso.clone()
            }),
            "query" => Ok(format!("?{}", msg.query)),
            "status" => msg
                .stato
                .map(|s| s.to_string())
                .ok_or_else(|| Errore("@status mancante".into())),
            _ => errore(format!("Componente {nome} non supportato")),
        };
    }
    let grezzo = msg
        .intestazioni
        .get(nome)
        .ok_or_else(|| Errore(format!("Intestazione firmata mancante: {nome}")))?;
    if let Some(k) = chiave {
        let d = sf::leggi_dizionario(grezzo).map_err(|e| Errore(format!("{nome}: {e}")))?;
        let (v, p) = d
            .into_iter()
            .find(|(n, _)| *n == k)
            .map(|(_, m)| m)
            .ok_or_else(|| Errore(format!("{nome} senza la chiave {k}")))?;
        return Ok(match v {
            Valore::Lista(l) => sf::scrivi_lista_interna(&l, &p),
            altro => sf::scrivi_elemento(&altro) + &sf::scrivi_parametri(&p),
        });
    }
    Ok(grezzo
        .split('\n')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string())
}

pub fn base_firma(
    msg: &Messaggio,
    componenti: &[(Valore, Parametri)],
    parametri: &Parametri,
) -> Result<Vec<u8>, Errore> {
    let mut righe = Vec::new();
    for (nome, param) in componenti {
        let Valore::Stringa(n) = nome else {
            return errore("Componente non valido");
        };
        let id = sf::scrivi_elemento(nome) + &sf::scrivi_parametri(param);
        righe.push(format!("{id}: {}", valore_componente(msg, n, param)?));
    }
    righe.push(format!(
        "\"@signature-params\": {}",
        sf::scrivi_lista_interna(componenti, parametri)
    ));
    Ok(righe.join("\n").into_bytes())
}

/// (Signature-Input, Signature) da aggiungere alla richiesta.
pub fn firma(
    msg: &Messaggio,
    componenti: &[(Valore, Parametri)],
    parametri: &Parametri,
    chiave: &SigningKey,
) -> Result<(String, String), Errore> {
    let base = base_firma(msg, componenti, parametri)?;
    let valore = chiave.sign(&base).to_bytes().to_vec();
    Ok((
        format!("{ETICHETTA}={}", sf::scrivi_lista_interna(componenti, parametri)),
        format!("{ETICHETTA}={}", sf::scrivi_elemento(&Valore::Byte(valore))),
    ))
}

/// Verifica la firma `ga` di una risposta del gestionale con le sue chiavi pubbliche
/// (`chiave_per_kid`), legata alla richiesta in `msg.richiesta`.
pub fn verifica_risposta(
    msg: &Messaggio,
    chiave_per_kid: impl Fn(&str) -> Option<VerifyingKey>,
    adesso: i64,
) -> Result<(), Errore> {
    let ingresso = msg
        .intestazioni
        .get("signature-input")
        .ok_or_else(|| Errore("Risposta non firmata".into()))?;
    let firme = msg
        .intestazioni
        .get("signature")
        .ok_or_else(|| Errore("Risposta non firmata".into()))?;
    let ingressi = sf::leggi_dizionario(ingresso).map_err(|e| Errore(format!("Firma malformata: {e}")))?;
    let valori = sf::leggi_dizionario(firme).map_err(|e| Errore(format!("Firma malformata: {e}")))?;
    let (componenti, parametri) = match ingressi.into_iter().find(|(k, _)| k == ETICHETTA) {
        Some((_, (Valore::Lista(c), p))) => (c, p),
        _ => return errore("Manca la firma «ga» della risposta"),
    };
    let valore = match valori.into_iter().find(|(k, _)| k == ETICHETTA) {
        Some((_, (Valore::Byte(b), _))) => b,
        _ => return errore("Manca la firma «ga» della risposta"),
    };
    let coperti: Vec<String> = componenti
        .iter()
        .map(|(v, p)| sf::scrivi_elemento(v) + &sf::scrivi_parametri(p))
        .collect();
    let mut richiesti = componenti_risposta();
    if msg.richiesta.is_none() {
        richiesti.pop();
    }
    for (v, p) in &richiesti {
        let id = sf::scrivi_elemento(v) + &sf::scrivi_parametri(p);
        if !coperti.contains(&id) {
            return errore(format!("Componente non firmato: {id}"));
        }
    }
    let param = |n: &str| parametri.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
    let (Some(Valore::Intero(creata)), Some(Valore::Intero(scade))) = (param("created"), param("expires"))
    else {
        return errore("Firma senza created/expires");
    };
    if (adesso - creata).abs() > TOLLERANZA || adesso > scade {
        return errore("Firma della risposta scaduta: controllare l'orologio");
    }
    if param("tag") != Some(Valore::Stringa(TAG.into()))
        || param("alg") != Some(Valore::Stringa("ed25519".into()))
    {
        return errore("Profilo della firma non valido");
    }
    let Some(Valore::Stringa(kid)) = param("keyid") else {
        return errore("keyid mancante");
    };
    let chiave =
        chiave_per_kid(&kid).ok_or_else(|| Errore(format!("Chiave del gestionale sconosciuta: {kid}")))?;
    let base = base_firma(msg, &componenti, &parametri)?;
    let firma = Signature::from_slice(&valore).map_err(|_| Errore("Firma malformata".into()))?;
    chiave
        .verify(&base, &firma)
        .map_err(|_| Errore("Firma della risposta non valida".into()))
}
