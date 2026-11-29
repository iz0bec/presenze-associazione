<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Guida all'applicazione desktop delle presenze: installazione, abbinamento, registrazione, coda, riga di comando
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# Applicazione desktop

## Installazione

Dalle [release](https://github.com/iz0bec/presenze-associazione/releases); ogni archivio contiene
`presenze` (finestra) e `presenze-riga` (riga di comando).

- **Windows**: `presenze-…-windows-x86_64.zip`; si estrae e si avvia `presenze.exe` (al primo avvio
  SmartScreen: «Ulteriori informazioni» → «Esegui comunque»).
- **macOS** (Apple Silicon e Intel): `presenze-…-macos-universale.zip`; si sposta `Presenze.app` in
  Applicazioni. L'app non è firmata da uno sviluppatore Apple: la prima volta si apre da Impostazioni
  di Sistema → Privacy e sicurezza → «Apri comunque».
- **Linux**: `presenze-…-linux-x86_64.tar.gz` (serve OpenSSL 3), oppure
  `cargo build --release -p presenze-desktop`.

Le release si pubblicano da sole: un'etichetta `vX.Y.Z` mandata su GitHub fa compilare
l'applicazione per i tre sistemi e il firmware ESP32 (`.github/workflows/ci.yml`).

I dati (chiavi, collegamento, letture in coda) stanno nella cartella dei dati dell'utente
(`~/Library/Application Support/info.iz0bec.presenze-associazione` su macOS,
`%APPDATA%\iz0bec\presenze-associazione` su Windows, `~/.local/share/presenze-associazione` su
Linux), oppure nella cartella indicata da `PRESENZE_CARTELLA`. Le chiavi sono leggibili solo
dall'utente.

## Collegamento al gestionale

Alla prima apertura c'è la schermata **Collegamento**: indirizzo del gestionale (`https://…`), nome
di questo computer, **codice d'invito**, poi **Abbina**. Compare l'**impronta**: l'amministratore la
confronta e attiva il collegamento, poi crea la postazione. **Prova il collegamento** controlla firma,
orologio e stato.

Se il gestionale usa un certificato di una **CA interna**, il computer deve considerarla attendibile
(come per il browser); in alternativa si indica il file PEM con la variabile `PRESENZE_CA`.

## Registrare

- **Postazione** in alto (le postazioni legate a questo computer).
- **Numero del badge o della tessera**: si scrive, oppure si avvicina il badge a un lettore USB.
- **ENTRATA (F1)**, **USCITA (F2)**, **AUTOMATICO (Invio)**: automatico = entrata se la persona non è
  dentro, altrimenti uscita.
- **Ora diversa da adesso**: per registrare un'entrata o un'uscita di oggi a posteriori (HH:MM).
- Sotto: l'esito («Ciao Mario: entrata alle 9:02») e l'elenco delle letture della sessione.

Se il gestionale non risponde, la lettura resta **in coda** (contatore in alto) e parte da sola ogni
minuto, o con **Invia ora**. Una lettura non viene mai registrata due volte.

## Riga di comando

`presenze-riga` fa le stesse cose senza finestra (stessa cartella dei dati):

```bash
presenze-riga inizializza https://gestionale.example.org "Banco"
presenze-riga abbina ga1-…
presenze-riga prova
presenze-riga postazioni
presenze-riga leggi 04A21F entrata banco
presenze-riga stato
presenze-riga invia
```
