// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Cifratura JWE compatta ECDH-ES+A256KW / A256GCM con chiavi X25519 (RFC 7516, 7518, 8037), come apps/api/jwe.py del gestionale.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use aes_kw::KekAes256;
use rand_core::{OsRng, RngCore};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use x25519_dalek::{EphemeralSecret, PublicKey, StaticSecret};

use crate::chiavi::{b64url, b64url_decodifica};
use crate::{errore, Errore};

pub const ALG: &str = "ECDH-ES+A256KW";
pub const ENC: &str = "A256GCM";
pub const TIPO: &str = "application/jose";

fn lunghezza(d: &[u8]) -> Vec<u8> {
    let mut v = (d.len() as u32).to_be_bytes().to_vec();
    v.extend_from_slice(d);
    v
}

/// Concat KDF (NIST SP 800-56A) come in RFC 7518 §4.6.2, con SHA-256, 256 bit.
fn concat_kdf(z: &[u8], apu: &[u8], apv: &[u8]) -> [u8; 32] {
    let mut altre = lunghezza(ALG.as_bytes());
    altre.extend(lunghezza(apu));
    altre.extend(lunghezza(apv));
    altre.extend(256u32.to_be_bytes());
    let mut h = Sha256::new();
    h.update(1u32.to_be_bytes());
    h.update(z);
    h.update(&altre);
    h.finalize().into()
}

fn pubblica(x: &str) -> Result<PublicKey, Errore> {
    let b: [u8; 32] = b64url_decodifica(x)?
        .try_into()
        .map_err(|_| Errore("Chiave X25519 non valida".into()))?;
    Ok(PublicKey::from(b))
}

/// JWE compatto del contenuto per la chiave `enc` del destinatario (JWK X25519).
pub fn cifra(contenuto: &[u8], destinatario: &Value) -> Result<String, Errore> {
    if destinatario["crv"] != "X25519" {
        return errore("Serve la chiave di cifratura X25519 del destinatario");
    }
    let effimera = EphemeralSecret::random_from_rng(OsRng);
    let epk = PublicKey::from(&effimera);
    let z = effimera.diffie_hellman(&pubblica(destinatario["x"].as_str().unwrap_or(""))?);
    let kek = concat_kdf(z.as_bytes(), b"", b"");
    let mut cek = [0u8; 32];
    OsRng.fill_bytes(&mut cek);
    let testa = json!({"alg": ALG, "enc": ENC, "cty": "application/json",
                       "kid": destinatario["kid"].as_str().unwrap_or(""),
                       "epk": {"kty": "OKP", "crv": "X25519", "x": b64url(epk.as_bytes())}});
    let protetta = b64url(testa.to_string().as_bytes());
    let mut iv = [0u8; 12];
    OsRng.fill_bytes(&mut iv);
    let cifrato = Aes256Gcm::new_from_slice(&cek)
        .map_err(|_| Errore("Chiave AES non valida".into()))?
        .encrypt(
            Nonce::from_slice(&iv),
            Payload {
                msg: contenuto,
                aad: protetta.as_bytes(),
            },
        )
        .map_err(|_| Errore("Cifratura non riuscita".into()))?;
    let (testo, tag) = cifrato.split_at(cifrato.len() - 16);
    let avvolta = KekAes256::from(kek)
        .wrap_vec(&cek)
        .map_err(|_| Errore("Avvolgimento della chiave non riuscito".into()))?;
    Ok([
        protetta,
        b64url(&avvolta),
        b64url(&iv),
        b64url(testo),
        b64url(tag),
    ]
    .join("."))
}

/// Contenuto in chiaro di un JWE per la nostra chiave X25519 (`kid` atteso).
pub fn decifra(jwe: &str, privata: &StaticSecret, kid: &str) -> Result<Vec<u8>, Errore> {
    let parti: Vec<&str> = jwe.trim().split('.').collect();
    if parti.len() != 5 {
        return errore("JWE compatto non valido");
    }
    let testa: Value = serde_json::from_slice(&b64url_decodifica(parti[0])?)
        .map_err(|_| Errore("Intestazione JWE non valida".into()))?;
    if testa["alg"] != ALG || testa["enc"] != ENC {
        return errore("Algoritmi JWE non ammessi");
    }
    if testa["kid"] != kid {
        return errore("JWE per un'altra chiave");
    }
    let epk = &testa["epk"];
    if epk["kty"] != "OKP" || epk["crv"] != "X25519" {
        return errore("Chiave effimera non valida");
    }
    let z = privata.diffie_hellman(&pubblica(epk["x"].as_str().unwrap_or(""))?);
    if z.as_bytes() == &[0u8; 32] {
        return errore("Chiave effimera non valida");
    }
    let apu = b64url_decodifica(testa["apu"].as_str().unwrap_or(""))?;
    let apv = b64url_decodifica(testa["apv"].as_str().unwrap_or(""))?;
    let kek = concat_kdf(z.as_bytes(), &apu, &apv);
    let cek = KekAes256::from(kek)
        .unwrap_vec(&b64url_decodifica(parti[1])?)
        .map_err(|_| Errore("Decifratura non riuscita".into()))?;
    let mut dati = b64url_decodifica(parti[3])?;
    dati.extend(b64url_decodifica(parti[4])?);
    Aes256Gcm::new_from_slice(&cek)
        .map_err(|_| Errore("Decifratura non riuscita".into()))?
        .decrypt(
            Nonce::from_slice(&b64url_decodifica(parti[2])?),
            Payload {
                msg: &dati,
                aad: parti[0].as_bytes(),
            },
        )
        .map_err(|_| Errore("Decifratura non riuscita".into()))
}
