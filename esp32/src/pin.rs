// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Collegamenti dell'hardware (ESP32-S3-DevKitC-1): cambiare qui i GPIO se la scheda o il cablaggio sono diversi
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

//! | Funzione            | GPIO | Note                                     |
//! |---------------------|------|------------------------------------------|
//! | OLED SDA (I²C)      | 8    | SSD1306 128x64, indirizzo 0x3C           |
//! | OLED SCL (I²C)      | 9    |                                          |
//! | Tastiera righe 1-4  | 4, 5, 6, 7    | uscite                          |
//! | Tastiera colonne 1-4| 15, 16, 17, 18 | ingressi con pull-up           |
//! | Pulsante ENTRATA    | 10   | verso GND, pull-up interno               |
//! | Pulsante USCITA     | 11   | verso GND, pull-up interno               |
//! | Pulsante BADGE      | 12   | verso GND, pull-up interno               |
//! | Cicalino (attivo)   | 13   | facoltativo, tramite transistor          |
//! | Console seriale     | 43/44 | UART0 sulla porta USB «UART»            |
//!
//! I numeri sono usati in `main.rs` con `peripherals.pins.gpioN`: per cambiarli si modificano
//! le righe segnate «PIN» in `main.rs`, nello stesso ordine di questa tabella.
