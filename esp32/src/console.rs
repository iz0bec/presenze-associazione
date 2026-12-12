// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Configurazione del terminale dalla console seriale USB (UART0): Wi-Fi, gestionale, CA interna, abbinamento con l'invito, postazione, stato, prova, cancellazione.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

pub const AIUTO: &str = "Comandi:
  wifi <rete> <password>        collega al Wi-Fi
  gestionale <url> [http]       indirizzo (https://...; «http» solo per prove)
  nome <nome del terminale>     come apparira' nel gestionale
  ca                            incolla il certificato PEM della CA interna, poi riga vuota
  abbina <invito>               usa l'invito di Sistema -> API, mostra l'impronta
  prova                         controlla firma, orologio, collegamento
  postazioni                    elenca le postazioni legate al terminale
  postazione <codice>           sceglie la postazione
  stato                         riepilogo
  salvaschermo <minuti>         dopo quanti minuti a riposo (predefinito 2; 0 = mai)
  nome_breve <testo>            nome che scorre nel salvaschermo (vuoto: quello del gestionale)
  invia                         invia subito le letture in coda
  cancella                      cancella tutto (chiavi comprese) e riavvia
  riavvia";

/// Accumula i caratteri ricevuti e restituisce una riga completa.
#[derive(Default)]
pub struct Riga {
    buf: String,
}

impl Riga {
    pub fn aggiungi(&mut self, byte: u8) -> Option<String> {
        match byte {
            b'\r' | b'\n' => Some(std::mem::take(&mut self.buf)),
            8 | 127 => {
                self.buf.pop();
                None
            }
            b if b.is_ascii() && !b.is_ascii_control() && self.buf.len() < 4096 => {
                self.buf.push(b as char);
                None
            }
            _ => None,
        }
    }
}

/// (comando, resto della riga)
pub fn dividi(riga: &str) -> (String, String) {
    let riga = riga.trim();
    match riga.split_once(' ') {
        Some((c, r)) => (c.to_lowercase(), r.trim().to_string()),
        None => (riga.to_lowercase(), String::new()),
    }
}
