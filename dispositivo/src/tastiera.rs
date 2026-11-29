// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Tastiera a matrice 4x4 e composizione del numero del badge: cifre, oppure lettere con più pressioni dello stesso tasto (2 = A B C, 3 = D E F...) dopo aver premuto D (123/ABC).
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

/// Tasti della tastiera 4x4:
/// ```text
///  1 2 3 A      A = entrata    B = uscita
///  4 5 6 B      C = annulla    D = cifre / lettere
///  7 8 9 C      * = cancella   # = conferma
///  * 0 # D
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tasto {
    Cifra(u8),
    A,
    B,
    C,
    D,
    Asterisco,
    Cancelletto,
}

/// Disposizione della matrice: `MAPPA[riga][colonna]`.
pub const MAPPA: [[Tasto; 4]; 4] = [
    [Tasto::Cifra(1), Tasto::Cifra(2), Tasto::Cifra(3), Tasto::A],
    [Tasto::Cifra(4), Tasto::Cifra(5), Tasto::Cifra(6), Tasto::B],
    [Tasto::Cifra(7), Tasto::Cifra(8), Tasto::Cifra(9), Tasto::C],
    [Tasto::Asterisco, Tasto::Cifra(0), Tasto::Cancelletto, Tasto::D],
];

/// Lettere di ogni cifra, come sui telefoni (più la cifra stessa in fondo).
fn lettere(cifra: u8) -> &'static str {
    match cifra {
        1 => "-1",
        2 => "ABC2",
        3 => "DEF3",
        4 => "GHI4",
        5 => "JKL5",
        6 => "MNO6",
        7 => "PQRS7",
        8 => "TUV8",
        9 => "WXYZ9",
        _ => "0",
    }
}

pub const MASSIMO: usize = 32;
/// Dopo questo tempo senza toccare lo stesso tasto la lettera è decisa.
pub const ATTESA_LETTERA_MS: u64 = 900;

/// Il testo che si sta scrivendo, con la lettera «in sospeso» (multi-tap).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Composizione {
    pub testo: String,
    pub lettere: bool,
    sospesa: Option<(u8, usize, u64)>, // cifra, indice nella sequenza, istante della pressione
}

impl Composizione {
    /// Testo da mostrare, con la lettera in sospeso.
    pub fn visibile(&self) -> String {
        let mut t = self.testo.clone();
        if let Some((c, i, _)) = self.sospesa {
            t.push(lettere(c).chars().nth(i).unwrap_or('?'));
        }
        t
    }

    fn fissa(&mut self) {
        if let Some((c, i, _)) = self.sospesa.take() {
            if self.testo.len() < MASSIMO {
                self.testo.push(lettere(c).chars().nth(i).unwrap_or('?'));
            }
        }
    }

    /// Da chiamare spesso: decide la lettera rimasta in sospeso abbastanza a lungo.
    pub fn tick(&mut self, adesso_ms: u64) {
        if let Some((_, _, t)) = self.sospesa {
            if adesso_ms.saturating_sub(t) >= ATTESA_LETTERA_MS {
                self.fissa();
            }
        }
    }

    /// Cifre, lettere, `*` (cancella l'ultimo carattere) e `D` (cifre/lettere). Gli altri tasti
    /// li gestisce la macchina degli stati.
    pub fn premi(&mut self, tasto: Tasto, adesso_ms: u64) {
        match tasto {
            Tasto::Cifra(c) if self.lettere => match self.sospesa {
                Some((s, i, t)) if s == c && adesso_ms.saturating_sub(t) < ATTESA_LETTERA_MS => {
                    self.sospesa = Some((c, (i + 1) % lettere(c).chars().count(), adesso_ms));
                }
                _ => {
                    self.fissa();
                    self.sospesa = Some((c, 0, adesso_ms));
                }
            },
            Tasto::Cifra(c) => {
                if self.testo.len() < MASSIMO {
                    self.testo.push((b'0' + c) as char);
                }
            }
            Tasto::Asterisco => {
                if self.sospesa.take().is_none() {
                    self.testo.pop();
                }
            }
            Tasto::D => {
                self.fissa();
                self.lettere = !self.lettere;
            }
            _ => {}
        }
    }

    /// Il numero finito (lettera in sospeso compresa).
    pub fn chiudi(&mut self) -> String {
        self.fissa();
        self.testo.trim().to_string()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn cifre_e_cancellazione() {
        let mut c = Composizione::default();
        for t in [
            Tasto::Cifra(4),
            Tasto::Cifra(2),
            Tasto::Asterisco,
            Tasto::Cifra(7),
        ] {
            c.premi(t, 0);
        }
        assert_eq!(c.chiudi(), "47");
    }

    #[test]
    fn lettere_come_sul_telefono() {
        let mut c = Composizione::default();
        c.premi(Tasto::D, 0); // lettere
        c.premi(Tasto::Cifra(2), 100); // A
        c.premi(Tasto::Cifra(2), 300); // B
        c.premi(Tasto::Cifra(2), 500); // C
        assert_eq!(c.visibile(), "C");
        c.premi(Tasto::Cifra(3), 600); // C fissata, poi D
        c.tick(2000); // D fissata dal tempo
        c.premi(Tasto::Cifra(3), 2100); // nuova D
        c.premi(Tasto::Cifra(3), 2200); // E
        c.premi(Tasto::D, 2300); // E fissata, torna alle cifre
        c.premi(Tasto::Cifra(0), 2400);
        c.premi(Tasto::Cifra(4), 2500);
        assert_eq!(c.chiudi(), "CDE04");
    }

    #[test]
    fn cifra_in_fondo_alla_sequenza_e_cancella_la_sospesa() {
        let mut c = Composizione {
            lettere: true,
            ..Default::default()
        };
        for (i, t) in [0, 100, 200, 300].iter().enumerate() {
            let _ = i;
            c.premi(Tasto::Cifra(2), *t);
        }
        assert_eq!(c.visibile(), "2"); // A B C 2
        c.premi(Tasto::Asterisco, 400); // toglie la sospesa
        assert_eq!(c.chiudi(), "");
    }
}
