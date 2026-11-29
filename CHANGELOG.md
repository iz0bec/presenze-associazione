<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Registro delle modifiche
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# Modifiche

## [Non rilasciato]

## [0.1.0] - 2026-11-29

### Aggiunto

- `ga-api`: client Rust dell'API v1 di Gestione Associazione per le presenze (firma RFC 9421,
  cifratura JWE X25519, abbinamento con invito, coda), compatibile bit per bit con
  l'implementazione di riferimento del gestionale.
- Applicazione **desktop** (Windows, macOS, Linux) per registrare a mano entrate e uscite, con ora
  diversa da adesso, coda senza rete e `presenze-riga` da riga di comando.
- Terminale **ESP32-S3**: display OLED SSD1306, tastiera 4×4 alfanumerica, pulsanti ENTRATA / USCITA /
  BADGE, cicalino, Wi-Fi, ora da internet, coda nella NVS, configurazione dalla console seriale.
