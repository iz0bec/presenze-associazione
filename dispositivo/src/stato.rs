// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Macchina degli stati del terminale: riposo, inserimento del badge (entrata, uscita, automatico), invio, esito; i pulsanti rapidi e i tasti A/B/C della tastiera scelgono il verso.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use crate::tastiera::{Composizione, Tasto};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verso {
    Entrata,
    Uscita,
    Automatico,
}

impl Verso {
    pub fn api(self) -> &'static str {
        match self {
            Verso::Entrata => "entrata",
            Verso::Uscita => "uscita",
            Verso::Automatico => "automatico",
        }
    }

    pub fn titolo(self) -> &'static str {
        match self {
            Verso::Entrata => "ENTRATA",
            Verso::Uscita => "USCITA",
            Verso::Automatico => "BADGE",
        }
    }
}

/// I tre pulsanti per le scelte rapide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pulsante {
    Entrata,
    Uscita,
    Badge,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evento {
    Tasto(Tasto),
    Pulsante(Pulsante),
    /// Risposta del gestionale (o della coda): testo da mostrare e se è andata bene.
    Esito {
        testo: String,
        ok: bool,
    },
    Tick,
}

/// Cosa deve fare il firmware dopo un evento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Azione {
    Nessuna,
    Invia { badge: String, verso: Verso },
    Bip { ok: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stato {
    Riposo,
    Inserimento {
        verso: Verso,
        comp: Composizione,
        dal: u64,
    },
    Invio {
        verso: Verso,
        badge: String,
    },
    Esito {
        testo: String,
        ok: bool,
        fino_a: u64,
    },
}

/// Dati della schermata di riposo, dati dal firmware.
#[derive(Debug, Clone, Default)]
pub struct Riposo {
    pub postazione: String,
    pub ora: String,
    pub rete: bool,
    pub in_coda: usize,
    pub avviso: Option<String>,
}

pub const DURATA_ESITO_MS: u64 = 4000;
/// Inserimento abbandonato: si torna a riposo.
pub const ABBANDONO_MS: u64 = 30_000;

pub struct Macchina {
    pub stato: Stato,
}

impl Default for Macchina {
    fn default() -> Self {
        Self { stato: Stato::Riposo }
    }
}

impl Macchina {
    fn inserisci(&mut self, verso: Verso, adesso: u64) {
        self.stato = Stato::Inserimento {
            verso,
            comp: Composizione::default(),
            dal: adesso,
        };
    }

    pub fn evento(&mut self, e: Evento, adesso: u64) -> Azione {
        match (&mut self.stato, e) {
            (_, Evento::Esito { testo, ok }) => {
                self.stato = Stato::Esito {
                    testo,
                    ok,
                    fino_a: adesso + DURATA_ESITO_MS,
                };
                Azione::Bip { ok }
            }
            (Stato::Invio { .. }, _) => Azione::Nessuna, // si aspetta il gestionale
            (Stato::Riposo | Stato::Esito { .. }, Evento::Pulsante(p)) => {
                self.inserisci(
                    match p {
                        Pulsante::Entrata => Verso::Entrata,
                        Pulsante::Uscita => Verso::Uscita,
                        Pulsante::Badge => Verso::Automatico,
                    },
                    adesso,
                );
                Azione::Nessuna
            }
            (Stato::Riposo | Stato::Esito { .. }, Evento::Tasto(t)) => {
                match t {
                    Tasto::A => self.inserisci(Verso::Entrata, adesso),
                    Tasto::B => self.inserisci(Verso::Uscita, adesso),
                    Tasto::Cifra(_) | Tasto::D => {
                        self.inserisci(Verso::Automatico, adesso);
                        if let Stato::Inserimento { comp, .. } = &mut self.stato {
                            comp.premi(t, adesso);
                        }
                    }
                    _ => {}
                }
                Azione::Nessuna
            }
            (Stato::Inserimento { verso, comp, dal }, Evento::Tasto(t)) => {
                *dal = adesso;
                match t {
                    Tasto::Cancelletto => {
                        let badge = comp.chiudi();
                        if badge.is_empty() {
                            return Azione::Bip { ok: false };
                        }
                        let verso = *verso;
                        self.stato = Stato::Invio {
                            verso,
                            badge: badge.clone(),
                        };
                        Azione::Invia { badge, verso }
                    }
                    Tasto::C => {
                        self.stato = Stato::Riposo;
                        Azione::Nessuna
                    }
                    // A e B come i pulsanti: con il numero scritto inviano, senza numero
                    // scelgono il verso
                    Tasto::A | Tasto::B => {
                        let scelto = if t == Tasto::A { Verso::Entrata } else { Verso::Uscita };
                        if comp.visibile().is_empty() {
                            *verso = scelto;
                            return Azione::Nessuna;
                        }
                        let badge = comp.chiudi();
                        self.stato = Stato::Invio {
                            verso: scelto,
                            badge: badge.clone(),
                        };
                        Azione::Invia { badge, verso: scelto }
                    }
                    altro => {
                        comp.premi(altro, adesso);
                        Azione::Nessuna
                    }
                }
            }
            (Stato::Inserimento { verso, comp, dal }, Evento::Pulsante(p)) => {
                *dal = adesso;
                let scelto = match p {
                    Pulsante::Entrata => Verso::Entrata,
                    Pulsante::Uscita => Verso::Uscita,
                    Pulsante::Badge => Verso::Automatico,
                };
                // con il numero già scritto il pulsante invia, altrimenti sceglie il verso
                if comp.visibile().is_empty() {
                    *verso = scelto;
                    return Azione::Nessuna;
                }
                let badge = comp.chiudi();
                self.stato = Stato::Invio {
                    verso: scelto,
                    badge: badge.clone(),
                };
                Azione::Invia { badge, verso: scelto }
            }
            (Stato::Inserimento { comp, dal, .. }, Evento::Tick) => {
                comp.tick(adesso);
                if adesso.saturating_sub(*dal) > ABBANDONO_MS {
                    self.stato = Stato::Riposo;
                }
                Azione::Nessuna
            }
            (Stato::Esito { fino_a, .. }, Evento::Tick) => {
                if adesso >= *fino_a {
                    self.stato = Stato::Riposo;
                }
                Azione::Nessuna
            }
            (Stato::Riposo, Evento::Tick) => Azione::Nessuna,
        }
    }

    /// Le 6 righe da 21 caratteri del display.
    pub fn schermo(&self, r: &Riposo) -> [String; 6] {
        crate::schermo::componi(&self.stato, r)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn premi(m: &mut Macchina, tasti: &[Tasto], t: u64) -> Azione {
        let mut ultima = Azione::Nessuna;
        for (i, k) in tasti.iter().enumerate() {
            ultima = m.evento(Evento::Tasto(*k), t + i as u64 * 10);
        }
        ultima
    }

    #[test]
    fn pulsante_entrata_numero_e_conferma() {
        let mut m = Macchina::default();
        m.evento(Evento::Pulsante(Pulsante::Entrata), 0);
        let a = premi(
            &mut m,
            &[Tasto::Cifra(1), Tasto::Cifra(2), Tasto::Cancelletto],
            10,
        );
        assert_eq!(
            a,
            Azione::Invia {
                badge: "12".into(),
                verso: Verso::Entrata
            }
        );
        assert!(matches!(m.stato, Stato::Invio { .. }));
        // durante l'invio i tasti non contano
        assert_eq!(m.evento(Evento::Tasto(Tasto::Cifra(5)), 100), Azione::Nessuna);
        assert_eq!(
            m.evento(
                Evento::Esito {
                    testo: "Ciao Mario".into(),
                    ok: true
                },
                200
            ),
            Azione::Bip { ok: true }
        );
        m.evento(Evento::Tick, 200 + DURATA_ESITO_MS);
        assert_eq!(m.stato, Stato::Riposo);
    }

    #[test]
    fn numero_poi_a_o_b_invia_subito() {
        let mut m = Macchina::default();
        let a = premi(&mut m, &[Tasto::Cifra(7), Tasto::Cifra(3), Tasto::B], 0);
        assert_eq!(
            a,
            Azione::Invia {
                badge: "73".into(),
                verso: Verso::Uscita
            }
        );
        let mut m = Macchina::default();
        let a = premi(&mut m, &[Tasto::Cifra(4), Tasto::A], 0);
        assert_eq!(
            a,
            Azione::Invia {
                badge: "4".into(),
                verso: Verso::Entrata
            }
        );
    }

    #[test]
    fn a_o_b_senza_numero_sceglie_il_verso() {
        // da riposo B apre l'uscita; A senza numero passa a entrata; # invia
        let mut m = Macchina::default();
        let a = premi(
            &mut m,
            &[Tasto::B, Tasto::A, Tasto::Cifra(5), Tasto::Cancelletto],
            0,
        );
        assert_eq!(
            a,
            Azione::Invia {
                badge: "5".into(),
                verso: Verso::Entrata
            }
        );
    }

    #[test]
    fn pulsante_dopo_il_numero_invia() {
        let mut m = Macchina::default();
        premi(&mut m, &[Tasto::Cifra(9)], 0);
        assert_eq!(
            m.evento(Evento::Pulsante(Pulsante::Uscita), 50),
            Azione::Invia {
                badge: "9".into(),
                verso: Verso::Uscita
            }
        );
    }

    #[test]
    fn annulla_vuoto_e_abbandono() {
        let mut m = Macchina::default();
        m.evento(Evento::Pulsante(Pulsante::Badge), 0);
        assert_eq!(
            m.evento(Evento::Tasto(Tasto::Cancelletto), 10),
            Azione::Bip { ok: false }
        );
        m.evento(Evento::Tasto(Tasto::C), 20);
        assert_eq!(m.stato, Stato::Riposo);
        m.evento(Evento::Tasto(Tasto::A), 30);
        m.evento(Evento::Tick, 30 + ABBANDONO_MS + 1);
        assert_eq!(m.stato, Stato::Riposo);
    }
}
