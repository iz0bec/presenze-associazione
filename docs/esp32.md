<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Terminale di presenze ESP32-S3: componenti, collegamenti, compilazione, configurazione dalla console, uso della tastiera
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# Terminale ESP32

## Componenti

| Componente | Esempio | Note |
|---|---|---|
| Scheda | **ESP32-S3-DevKitC-1** (N8 o N8R8, 8 MB di flash) | due porte USB: «UART» per console e caricamento |
| Display | OLED **SSD1306 128×64 I²C** (0,96" o 1,3" compatibile SSD1306) | indirizzo 0x3C |
| Tastiera | a **matrice 4×4** a membrana (1-9, 0, A-D, *, #) | 8 fili |
| Pulsanti | 3 pulsanti normalmente aperti: **ENTRATA**, **USCITA**, **BADGE** | verso GND |
| Cicalino | attivo 3,3-5 V con transistor NPN | facoltativo |
| Alimentazione | USB 5 V | |

## Collegamenti

| Funzione | GPIO |
|---|---|
| OLED SDA / SCL | 8 / 9 (e 3,3 V, GND) |
| Tastiera righe 1-4 | 4, 5, 6, 7 |
| Tastiera colonne 1-4 | 15, 16, 17, 18 |
| Pulsante ENTRATA / USCITA / BADGE | 10 / 11 / 12 (l'altro capo a GND) |
| Cicalino (base del transistor, con resistenza) | 13 |
| Console | porta USB «UART» (GPIO 43/44) |

Per cambiare i GPIO: righe segnate `PIN` in `esp32/src/main.rs` (tabella in `esp32/src/pin.rs`).

Schema elettrico completo, con i numeri dei pin del connettore J1 della DevKitC-1:
[`schema-elettrico.pdf`](schema-elettrico.pdf). Il sorgente KiCad è `schema/terminale.kicad_sch`.
Lo genera `schema/genera_schema.py`: se cambiano i GPIO, si aggiorna lo script e si rigenerano lo
schema e il PDF (i comandi sono in testa allo script).

### Batteria tampone (facoltativa)

Una LiPo piatta 102050 con protezione (BT1) sul modulo di carica USB-C tipo IP5306 (U2): la USB-C del
modulo, sul fianco destro del contenitore, è la presa di alimentazione; l'uscita 5 V del modulo passa
dall'interruttore MTS-102 (SW4) e arriva al pin **5V** dell'ESP32 (J1-21), il negativo a GND. Senza
rete il terminale resta acceso alcune ore (stima: 5-6 con 1000 mAh). **Prima di programmare l'ESP32
dalla sua USB spegnere SW4**, per non mettere insieme due alimentazioni. È nello schema elettrico
(revisione 2) e nel contenitore (vedi [contenitore.md](contenitore.md)).

## Da fare

- **Lettore RFID dei badge**: oggi il numero si digita dopo BADGE. Da scegliere il tipo di badge
  (13,56 MHz MIFARE/NFC con PN532 sull'I²C dell'OLED, senza GPIO in più; RC522 su SPI; 125 kHz EM4100
  con RDM6300 su seriale), poi: lettura nel firmware (la lettura avvia la timbratura con il verso
  scelto), schema elettrico, sede dell'antenna nel contenitore lontano dalla tastiera, distinta dei
  materiali.

## Compilazione e caricamento

Senza compilare: nelle [release](https://github.com/iz0bec/presenze-associazione/releases) c'è
`presenze-esp32-….zip`. Basta `cargo install espflash` (o esptool) e la porta USB «UART»:

```bash
espflash write-bin 0x0 presenze-esp32-completo-0x0.bin          # prima installazione (cancella la configurazione)
espflash write-bin 0x50000 presenze-esp32-app-0x50000.bin       # aggiornamento (Wi-Fi e abbinamento restano)
```

Compilando da sé:

```bash
cargo install espup ldproxy espflash
espup install --targets esp32s3        # Rust per Xtensa
. ~/export-esp.sh                      # in ogni nuovo terminale
cd esp32
cargo build --release                  # la prima volta scarica ESP-IDF (qualche minuto)
espflash flash --monitor --partition-table partitions.csv target/xtensa-esp32s3-espidf/release/presenze-esp32
```

## Configurazione (una volta, dalla console USB)

Con `espflash monitor` (o qualsiasi terminale seriale a 115200) si scrive:

```text
wifi NomeRete PasswordRete
gestionale https://gestionale.example.org
nome Ingresso sede
abbina ga1-…            → mostra l'impronta: l'amministratore la confronta e attiva
postazioni              → elenco delle postazioni legate al terminale
postazione sede-ingresso
prova
stato
```

Con una **CA interna**: `ca`, poi si incolla il certificato PEM e si lascia una riga vuota, e si
riavvia. `cancella` toglie tutto (chiavi comprese): poi l'amministratore revoca il vecchio
collegamento. Stato e coda stanno nella memoria del dispositivo (NVS) e restano allo spegnimento.

## Uso

```text
 1 2 3 A      A = entrata    B = uscita
 4 5 6 B      C = annulla    D = cifre / lettere
 7 8 9 C      * = cancella   # = invia
 * 0 # D
```

- **A = ENTRATA**, **B = USCITA**, come i due pulsanti (che si possono anche non montare):
  - si digita il numero del badge e poi si preme **A** o **B**: la lettura parte subito con quel verso;
  - oppure prima **A** / **B** (il display mostra ENTRATA / USCITA), poi il numero e **#**.
- **BADGE**, oppure una cifra a riposo: verso **automatico** (entrata se la persona non è dentro,
  altrimenti uscita).
- **Lettere**: **D** passa da cifre a lettere; come sul telefono, 2 = A B C 2, 3 = D E F 3… (premere
  più volte lo stesso tasto); la lettera si fissa da sola dopo un attimo. **\*** cancella.
- Il display mostra l'esito («Ciao Mario: entrata alle 09:02»), il cicalino fa un bip (tre brevi se
  qualcosa non va). Senza rete la lettura resta in coda (in basso: «Senza rete - coda N») e parte da
  sola appena il Wi-Fi torna.

Il display a riposo mostra postazione, ora e stato della rete; «Da configurare (USB)» finché
mancano Wi-Fi o abbinamento.

**Salvaschermo**: dopo 2 minuti a riposo (protegge l'OLED dal «bruciato») si alternano un orologio
grande con la data (e «senza rete» / «coda N» se serve), il logo ANCR e il nome che scorre; ogni
minuto tutto si sposta di qualche pixel. Il primo tasto o pulsante lo spegne soltanto (non conta come
lettura). Dalla console: `salvaschermo <minuti>` (0 = mai), `nome_breve <testo>` per il nome che
scorre (vuoto: quello del gestionale, spesso lungo), `stato` mostra entrambi. Il logo è in
`esp32/src/logo.rs` (84 × 56 pixel a 1 bit), generato da `logo_siluette.png`: l'emblema dell'ANCR non
è coperto dalla licenza CC0 del progetto.
