// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: ga-api: protocollo dell'API v1 di Gestione Associazione per i lettori di presenze. Il trasporto HTTP e l'archivio dello stato li dà chi usa la libreria (desktop, ESP32).
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

//! Client delle **presenze** per l'API v1 di Gestione Associazione.
//!
//! - [`sf`]: campi strutturati HTTP (RFC 8941), quanto serve alle firme;
//! - [`firma`]: firma e verifica dei messaggi HTTP (RFC 9421, profilo `ga-v1`);
//! - [`jwe`]: cifratura `ECDH-ES+A256KW` / `A256GCM` con chiavi X25519;
//! - [`chiavi`]: chiavi del lettore, JWKS, impronte RFC 7638 e impronta di abbinamento;
//! - [`lettore`]: abbinamento con invito, prova, postazioni, letture con coda.
//!
//! Il protocollo è quello di `docs/api/openapi.yaml` del gestionale; i test riproducono bit per
//! bit i vettori generati dall'implementazione di riferimento in Python.

pub mod chiavi;
pub mod firma;
pub mod jwe;
pub mod lettore;
pub mod sf;
pub mod tempo;

pub use lettore::{Archivio, Esito, Lettore, Postazione, Risposta, Trasporto};

/// Errore della libreria, con un messaggio in italiano da mostrare all'operatore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Errore(pub String);

impl std::fmt::Display for Errore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Errore {}

pub(crate) fn errore<T>(messaggio: impl Into<String>) -> Result<T, Errore> {
    Err(Errore(messaggio.into()))
}
