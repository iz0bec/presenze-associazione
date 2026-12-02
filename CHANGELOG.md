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

### Aggiunto

- App web: **lettura del QR con la fotocamera** (badge predefinito «anno-numero della tessera» o tessera
  digitale), con il lettore del browser o jsQR 1.4.0 (Apache-2.0) incluso.

- Terminale ESP32: alimentazione con **batteria tampone** facoltativa (LiPo 102050, modulo di carica USB-C,
  interruttore) nello schema elettrico (revisione 2), nel contenitore e nella distinta dei materiali.
- Contenitore: supporto da tavolo con **perni a incastro** stampati a parte; scritta IZ0BEC sul retro.

### Corretto

- Contenitore: ESP32 alzato di 1 mm (USB-C allineate alla finestra), sede del display libera per le
  saldature del connettore e la piega del flat.

## [1.1.0] - 2026-11-30

### Aggiunto

- **App web** in Python (`web/`, pacchetto `presenze-web`) per un PC Linux o un container, da
  smartphone o PC remoto: accesso con **PIN** (con freno ai tentativi), HTTPS con certificato
  creato da sé o proprio, timbrature con coda come il desktop e **foglio presenze delle riunioni**:
  assemblea dei soci con il suo numero, spunte, deleghe, badge all'ingresso, conteggio con quorum e
  convalida finale. Serve il gestionale con l'ambito `riunioni:presenze`.
- Release: pacchetto Python e immagine container `ghcr.io/iz0bec/presenze-web`.

## [1.0.0] - 2026-11-29

### Aggiunto

- **Release automatiche** su GitHub a ogni etichetta `vX.Y.Z`: applicazione desktop per Windows,
  macOS universale (`Presenze.app`, Apple Silicon e Intel) e Linux, con `presenze-riga`; firmware
  ESP32-S3 pronto da caricare (immagine completa e immagine di aggiornamento).
- **Schema elettrico** del terminale in KiCad (`schema/`) e in PDF (`docs/schema-elettrico.pdf`).
- **Contenitore** del terminale da stampare in 3D (`contenitore/`): frontale, guscio posteriore con
  asole per il muro e supporto da tavolo inclinato, progetto parametrico Mitcad e STL.

## [0.1.0] - 2026-11-29

### Aggiunto

- `ga-api`: client Rust dell'API v1 di Gestione Associazione per le presenze (firma RFC 9421,
  cifratura JWE X25519, abbinamento con invito, coda), compatibile bit per bit con
  l'implementazione di riferimento del gestionale.
- Applicazione **desktop** (Windows, macOS, Linux) per registrare a mano entrate e uscite, con ora
  diversa da adesso, coda senza rete e `presenze-riga` da riga di comando.
- Terminale **ESP32-S3**: display OLED SSD1306, tastiera 4×4 alfanumerica, pulsanti ENTRATA / USCITA /
  BADGE, cicalino, Wi-Fi, ora da internet, coda nella NVS, configurazione dalla console seriale.
