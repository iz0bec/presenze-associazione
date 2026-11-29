// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Parti comuni del desktop: rete (ureq), archivio su file e creazione del client; le usano l'interfaccia grafica e la riga di comando.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

pub mod archivio;
pub mod rete;

use ga_api::Lettore;

pub type Client = Lettore<rete::Rete, archivio::Cartella>;

/// Client con lo stato nella cartella dei dati (o in PRESENZE_CARTELLA) e, se indicato in
/// PRESENZE_CA, un certificato PEM in più di cui fidarsi.
pub fn crea_client() -> Client {
    let cartella = archivio::Cartella::predefinita();
    let ca = std::env::var_os("PRESENZE_CA").and_then(|p| std::fs::read(p).ok());
    let rete =
        rete::Rete::nuova(ca.as_deref()).unwrap_or_else(|_| rete::Rete::nuova(None).expect("TLS di sistema"));
    Lettore::nuovo(rete, cartella)
}
