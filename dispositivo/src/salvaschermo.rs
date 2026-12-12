// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Salvaschermo del terminale: parte dopo N minuti a riposo, alterna orologio, logo e
// *              nome che scorre, si sposta di qualche pixel contro il «bruciato» dell'OLED; il
// *              primo tasto lo spegne soltanto
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

/// Minuti predefiniti prima che parta (0 = mai).
pub const MINUTI_PREDEFINITI: u32 = 2;
/// Durata dell'orologio e del logo sullo schermo.
pub const DURATA_SCENA_MS: u64 = 8_000;
/// Il nome scorre di un pixel ogni tanti millisecondi.
pub const PASSO_SCORRIMENTO_MS: u64 = 25;
/// Larghezza di un carattere del nome che scorre (carattere 10x20) e del display.
pub const LARGHEZZA_CARATTERE: i32 = 10;
pub const LARGHEZZA_DISPLAY: i32 = 128;
/// Lo spostamento anti-bruciatura cambia ogni minuto.
const CAMBIO_SPOSTAMENTO_MS: u64 = 60_000;
const SPOSTAMENTI: [(i32, i32); 8] = [(0, 0), (2, 1), (-2, 2), (1, -2), (-1, -1), (2, -1), (-2, 1), (0, 2)];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scena {
    Orologio,
    Logo,
    /// Il nome che scorre: `x` è la posizione del primo carattere (da destra verso sinistra).
    Nome { x: i32 },
}

#[derive(Debug, Clone)]
pub struct Salvaschermo {
    /// Minuti a riposo prima che parta; 0 = disattivato.
    pub minuti: u32,
    ultimo: u64,
    dal: Option<u64>,
}

impl Salvaschermo {
    pub fn nuovo(minuti: u32, adesso: u64) -> Self {
        Self { minuti, ultimo: adesso, dal: None }
    }

    pub fn attivo(&self) -> bool {
        self.dal.is_some()
    }

    /// Un tasto, un pulsante o una lettura: azzera l'attesa. Restituisce true se il salvaschermo
    /// era acceso, e allora l'evento serve solo a spegnerlo (non va usato).
    pub fn attivita(&mut self, adesso: u64) -> bool {
        self.ultimo = adesso;
        self.dal.take().is_some()
    }

    /// Da chiamare a ogni giro: parte solo con il terminale a riposo.
    pub fn tick(&mut self, adesso: u64, a_riposo: bool) {
        if !a_riposo {
            self.ultimo = adesso;
            self.dal = None;
            return;
        }
        let attesa = u64::from(self.minuti) * 60_000;
        if self.minuti > 0 && self.dal.is_none() && adesso.saturating_sub(self.ultimo) >= attesa {
            self.dal = Some(adesso);
        }
    }

    /// Quale scena mostrare: orologio, logo, poi il nome (lungo `caratteri`) che attraversa lo
    /// schermo da destra a sinistra; poi si ricomincia.
    pub fn scena(&self, adesso: u64, caratteri: usize) -> Scena {
        let t = adesso.saturating_sub(self.dal.unwrap_or(adesso));
        let corsa = (LARGHEZZA_DISPLAY + caratteri as i32 * LARGHEZZA_CARATTERE) as u64;
        let durata_nome = if caratteri == 0 { 0 } else { corsa * PASSO_SCORRIMENTO_MS };
        let giro = 2 * DURATA_SCENA_MS + durata_nome;
        let t = t % giro;
        if t < DURATA_SCENA_MS {
            Scena::Orologio
        } else if t < 2 * DURATA_SCENA_MS {
            Scena::Logo
        } else {
            let fatti = ((t - 2 * DURATA_SCENA_MS) / PASSO_SCORRIMENTO_MS) as i32;
            Scena::Nome { x: LARGHEZZA_DISPLAY - fatti }
        }
    }

    /// Spostamento (dx, dy) in pixel, diverso ogni minuto, perché nessun pixel resti sempre acceso.
    pub fn spostamento(&self, adesso: u64) -> (i32, i32) {
        let t = adesso.saturating_sub(self.dal.unwrap_or(adesso));
        SPOSTAMENTI[((t / CAMBIO_SPOSTAMENTO_MS) % SPOSTAMENTI.len() as u64) as usize]
    }
}

/// Minuti letti dalla configurazione («salvaschermo»): vuoto o non valido = predefinito.
pub fn minuti_da(testo: Option<&str>) -> u32 {
    testo
        .and_then(|t| t.trim().parse::<u32>().ok())
        .map(|m| m.min(24 * 60))
        .unwrap_or(MINUTI_PREDEFINITI)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parte_dopo_i_minuti_a_riposo_e_il_primo_tasto_lo_spegne() {
        let mut s = Salvaschermo::nuovo(2, 0);
        s.tick(119_999, true);
        assert!(!s.attivo());
        s.tick(120_000, true);
        assert!(s.attivo());
        assert!(s.attivita(130_000)); // il tasto serve solo a spegnerlo
        assert!(!s.attivo());
        assert!(!s.attivita(131_000)); // il secondo tasto è un tasto vero
        s.tick(131_000 + 119_000, true);
        assert!(!s.attivo());
    }

    #[test]
    fn non_parte_fuori_dal_riposo_ne_se_disattivato() {
        let mut s = Salvaschermo::nuovo(2, 0);
        s.tick(500_000, false); // si sta scrivendo un badge
        s.tick(500_001, true);
        assert!(!s.attivo());
        let mut spento = Salvaschermo::nuovo(0, 0);
        spento.tick(10_000_000, true);
        assert!(!spento.attivo());
    }

    #[test]
    fn scene_a_rotazione_e_nome_che_scorre() {
        let mut s = Salvaschermo::nuovo(1, 0);
        s.tick(60_000, true);
        let inizio = 60_000;
        assert_eq!(s.scena(inizio, 10), Scena::Orologio);
        assert_eq!(s.scena(inizio + DURATA_SCENA_MS, 10), Scena::Logo);
        assert_eq!(s.scena(inizio + 2 * DURATA_SCENA_MS, 10), Scena::Nome { x: 128 });
        assert_eq!(
            s.scena(inizio + 2 * DURATA_SCENA_MS + 10 * PASSO_SCORRIMENTO_MS, 10),
            Scena::Nome { x: 118 }
        );
        // finito il nome (128 + 10 caratteri da 10 pixel) si torna all'orologio
        let giro = 2 * DURATA_SCENA_MS + 228 * PASSO_SCORRIMENTO_MS;
        assert_eq!(s.scena(inizio + giro, 10), Scena::Orologio);
        // senza nome: solo orologio e logo
        assert_eq!(s.scena(inizio + 2 * DURATA_SCENA_MS, 0), Scena::Orologio);
    }

    #[test]
    fn spostamento_cambia_ogni_minuto_ed_e_piccolo() {
        let mut s = Salvaschermo::nuovo(1, 0);
        s.tick(60_000, true);
        assert_eq!(s.spostamento(60_000), (0, 0));
        assert_ne!(s.spostamento(60_000 + 60_000), (0, 0));
        assert!(SPOSTAMENTI.iter().all(|(x, y)| x.abs() <= 2 && y.abs() <= 2));
    }

    #[test]
    fn minuti_dalla_configurazione() {
        assert_eq!(minuti_da(None), 2);
        assert_eq!(minuti_da(Some("5")), 5);
        assert_eq!(minuti_da(Some("0")), 0);
        assert_eq!(minuti_da(Some("boh")), 2);
    }
}
