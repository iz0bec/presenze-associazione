// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Composizione delle 6 righe da 21 caratteri del display OLED 128x64 (carattere 6x10): riposo, inserimento, invio, esito con il testo spezzato sulle righe.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use crate::stato::{Riposo, Stato};

pub const COLONNE: usize = 21;

fn taglia(t: &str) -> String {
    t.chars().take(COLONNE).collect()
}

fn centra(t: &str) -> String {
    let t = taglia(t);
    let spazio = (COLONNE - t.chars().count()) / 2;
    format!("{}{}", " ".repeat(spazio), t)
}

/// Spezza il testo in righe da 21 caratteri, a parole.
pub fn a_capo(testo: &str, righe: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut riga = String::new();
    for parola in testo.split_whitespace() {
        let parola: String = parola.chars().take(COLONNE).collect();
        if !riga.is_empty() && riga.chars().count() + 1 + parola.chars().count() > COLONNE {
            out.push(std::mem::take(&mut riga));
        }
        if !riga.is_empty() {
            riga.push(' ');
        }
        riga.push_str(&parola);
    }
    if !riga.is_empty() {
        out.push(riga);
    }
    out.truncate(righe);
    out
}

/// Trasforma le lettere accentate in ASCII (il carattere 6x10 non le ha).
pub fn ascii(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'à' | 'á' => 'a',
            'è' | 'é' => 'e',
            'ì' | 'í' => 'i',
            'ò' | 'ó' => 'o',
            'ù' | 'ú' => 'u',
            'À' => 'A',
            'È' | 'É' => 'E',
            '«' | '»' => '"',
            '’' => '\'',
            c if c.is_ascii() => c,
            _ => '?',
        })
        .collect()
}

pub fn componi(stato: &Stato, r: &Riposo) -> [String; 6] {
    let mut righe: [String; 6] = Default::default();
    match stato {
        Stato::Riposo => {
            righe[0] = centra("PRESENZE");
            righe[1] = centra(&ascii(&r.postazione));
            righe[2] = centra(&r.ora);
            righe[3] = match &r.avviso {
                Some(a) => taglia(&ascii(a)),
                None => taglia(&format!(
                    "{}{}",
                    if r.rete { "Rete ok" } else { "Senza rete" },
                    if r.in_coda > 0 {
                        format!(" - coda {}", r.in_coda)
                    } else {
                        String::new()
                    }
                )),
            };
            righe[4] = taglia("A=entrata  B=uscita");
            righe[5] = taglia("o digita il badge");
        }
        Stato::Inserimento { verso, comp, .. } => {
            righe[0] = centra(verso.titolo());
            righe[1] = taglia(if comp.lettere {
                "Numero badge  [ABC]"
            } else {
                "Numero badge  [123]"
            });
            let visibile = comp.visibile();
            let coda: String = visibile
                .chars()
                .rev()
                .take(COLONNE - 1)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            righe[2] = format!("{coda}_");
            righe[3] = taglia("A=entra B=esce #=ok");
            righe[4] = taglia("*=cancella C=annulla");
            righe[5] = taglia("D=123/ABC");
        }
        Stato::Invio { verso, badge } => {
            righe[0] = centra(verso.titolo());
            righe[2] = centra(badge);
            righe[4] = centra("Invio in corso...");
        }
        Stato::Esito { testo, ok, .. } => {
            righe[0] = centra(if *ok { "OK" } else { "ATTENZIONE" });
            for (i, riga) in a_capo(&ascii(testo), 5).into_iter().enumerate() {
                righe[i + 1] = riga;
            }
        }
    }
    righe
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_capo_e_accenti() {
        let righe = a_capo(&ascii("Arrivederci Mario: uscita alle 12:31 (2 h) però"), 5);
        assert_eq!(
            righe,
            vec!["Arrivederci Mario:", "uscita alle 12:31 (2", "h) pero"]
        );
        assert!(righe.iter().all(|r| r.chars().count() <= COLONNE));
    }

    #[test]
    fn riposo_con_coda() {
        let r = Riposo {
            postazione: "Ingresso".into(),
            ora: "09:02".into(),
            rete: false,
            in_coda: 3,
            avviso: None,
        };
        let s = componi(&Stato::Riposo, &r);
        assert_eq!(s[3], "Senza rete - coda 3");
        assert!(s.iter().all(|r| r.chars().count() <= COLONNE));
    }
}
