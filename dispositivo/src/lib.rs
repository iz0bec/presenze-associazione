// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Logica del terminale di presenze indipendente dall'hardware: tastiera a matrice 4x4 alfanumerica (lettere come sul telefono), stati e schermate di un display da 21x6 caratteri.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

pub mod salvaschermo;
pub mod schermo;
pub mod stato;
pub mod tastiera;

pub use stato::{Azione, Evento, Macchina, Pulsante, Riposo, Verso};
pub use tastiera::{Composizione, Tasto};
