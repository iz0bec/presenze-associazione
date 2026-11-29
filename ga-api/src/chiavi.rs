// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Chiavi del lettore (Ed25519 per firmare, X25519 per decifrare), JWKS con kid = impronta RFC 7638, impronta di abbinamento da confrontare con l'amministratore.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ed25519_dalek::{SigningKey, VerifyingKey};
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};

use crate::{errore, Errore};

pub fn b64url(dati: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(dati)
}

pub fn b64url_decodifica(testo: &str) -> Result<Vec<u8>, Errore> {
    URL_SAFE_NO_PAD
        .decode(testo.trim_end_matches('='))
        .map_err(|_| Errore("base64url non valido".into()))
}

/// Impronta RFC 7638 di una chiave OKP (è anche il suo `kid`).
pub fn thumbprint(jwk: &Value) -> String {
    let canonico = format!(
        r#"{{"crv":"{}","kty":"{}","x":"{}"}}"#,
        jwk["crv"].as_str().unwrap_or(""),
        jwk["kty"].as_str().unwrap_or(""),
        jwk["x"].as_str().unwrap_or("")
    );
    b64url(&Sha256::digest(canonico.as_bytes()))
}

/// Le otto cifre di quattro caratteri che lettore e amministratore confrontano.
pub fn impronta_abbinamento(a: &Value, b: &Value) -> String {
    let mut impronte: Vec<String> = [a, b]
        .iter()
        .flat_map(|jw| jw["keys"].as_array().cloned().unwrap_or_default())
        .filter(|k| k.get("exp").is_none())
        .map(|k| thumbprint(&k))
        .collect();
    impronte.sort();
    let esa: String = Sha256::digest(impronte.join("\n").as_bytes())
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect();
    esa.as_bytes()[..32]
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Le due chiavi private del lettore (si conservano come 32 byte ciascuna).
#[derive(Clone)]
pub struct Chiavi {
    pub firma: SigningKey,
    pub cifratura: StaticSecret,
}

impl Chiavi {
    pub fn genera() -> Self {
        let mut a = [0u8; 32];
        let mut b = [0u8; 32];
        OsRng.fill_bytes(&mut a);
        OsRng.fill_bytes(&mut b);
        Self::da_semi(a, b)
    }

    pub fn da_semi(firma: [u8; 32], cifratura: [u8; 32]) -> Self {
        Self {
            firma: SigningKey::from_bytes(&firma),
            cifratura: StaticSecret::from(cifratura),
        }
    }

    pub fn esporta(&self) -> Value {
        json!({"firma": b64url(&self.firma.to_bytes()), "cifratura": b64url(&self.cifratura.to_bytes())})
    }

    pub fn importa(v: &Value) -> Result<Self, Errore> {
        let seme = |n: &str| -> Result<[u8; 32], Errore> {
            b64url_decodifica(v[n].as_str().unwrap_or(""))?
                .try_into()
                .map_err(|_| Errore("Chiavi del lettore rovinate".into()))
        };
        Ok(Self::da_semi(seme("firma")?, seme("cifratura")?))
    }

    pub fn jwks(&self) -> Value {
        let mut sig = json!({"kty": "OKP", "crv": "Ed25519", "x": b64url(self.firma.verifying_key().as_bytes()), "use": "sig"});
        let mut enc = json!({"kty": "OKP", "crv": "X25519", "x": b64url(PublicKey::from(&self.cifratura).as_bytes()), "use": "enc"});
        sig["kid"] = Value::String(thumbprint(&sig));
        enc["kid"] = Value::String(thumbprint(&enc));
        json!({"keys": [sig, enc]})
    }

    pub fn kid_firma(&self) -> String {
        self.jwks()["keys"][0]["kid"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    pub fn kid_cifratura(&self) -> String {
        self.jwks()["keys"][1]["kid"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }
}

/// Chiave pubblica Ed25519 del gestionale con quel kid, dalla sua JWKS.
pub fn chiave_firma_in(jwks: &Value, kid: &str) -> Option<VerifyingKey> {
    let k = jwks["keys"]
        .as_array()?
        .iter()
        .find(|k| k["kid"] == kid && k["use"] == "sig")?;
    let byte: [u8; 32] = b64url_decodifica(k["x"].as_str()?).ok()?.try_into().ok()?;
    VerifyingKey::from_bytes(&byte).ok()
}

/// La chiave X25519 di cifratura in uso del gestionale (senza scadenza).
pub fn chiave_cifratura_in(jwks: &Value) -> Result<Value, Errore> {
    match jwks["keys"]
        .as_array()
        .and_then(|l| l.iter().find(|k| k["use"] == "enc" && k.get("exp").is_none()))
    {
        Some(k) => Ok(k.clone()),
        None => errore("Il gestionale non ha una chiave di cifratura"),
    }
}
