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

## [1.2.0] - 2026-12-12

### Aggiunto

- Terminale ESP32: **A = ENTRATA e B = USCITA** come i pulsanti: con il numero già scritto inviano
  subito; i pulsanti fisici diventano facoltativi. Il display lo indica.
- Terminale ESP32: **salvaschermo** dopo 2 minuti a riposo (orologio con data e stato, logo ANCR, nome
  che scorre, spostamento anti-bruciatura); `salvaschermo <minuti>` e `nome_breve <testo>` dalla console.
- App web: **lettura del QR con la fotocamera** (badge predefinito «anno-numero della tessera» o tessera
  digitale), con il lettore del browser o jsQR 1.4.0 (Apache-2.0) incluso, e mirino.
- Contenitore: alloggio per le schede ESP32 larghe **32 mm** (circuito 57 mm + antenna 7 mm) con appoggi
  per il biadesivo; **tappo a scatto** per la finestra USB e tappi per i fori dei pulsanti.
- Documentazione: **guida rapida** per collegare un lettore e la sua postazione, con gli errori frequenti;
  distinta dei materiali in PDF.

- Terminale ESP32: alimentazione con **batteria tampone** facoltativa (LiPo 102050, modulo di carica USB-C,
  interruttore) nello schema elettrico (revisione 2), nel contenitore e nella distinta dei materiali.
- Contenitore: supporto da tavolo con **perni a incastro** stampati a parte; scritta IZ0BEC sul retro.

### Corretto

- Terminale ESP32: funziona anche **senza display** (prima si fermava all'avvio e la console non
  partiva) e lo cerca di nuovo ogni 10 s, con un solo avviso; la console **mostra quel che si scrive**.
- App web: CSS e JS con l'impronta del contenuto, mai più vecchi dalla cache dopo un aggiornamento.
- Contenitore: ESP32 alzato di 1 mm (USB-C allineate alla finestra), sede del display libera per le
  saldature del connettore e la piega del flat.
- Release: si scaricano solo i pacchetti, non il resoconto della costruzione del container.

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
