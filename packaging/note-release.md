<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Testo fisso in testa a ogni release su GitHub (istruzioni per scaricare e installare)
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->
## Cosa scaricare

| File | Per |
|---|---|
| `presenze-…-windows-x86_64.zip` | Windows 10/11 a 64 bit |
| `presenze-…-macos-universale.zip` | macOS 11 o successivo, Mac Apple Silicon e Intel |
| `presenze-…-linux-x86_64.tar.gz` | Linux a 64 bit (serve OpenSSL 3, già presente nelle distribuzioni recenti) |
| `presenze-esp32-….zip` | firmware del terminale ESP32-S3-DevKitC-1 |
| `presenze_web-…-py3-none-any.whl` | app web per PC Linux (`pipx install presenze_web-….whl`), da usare con lo smartphone |

App web anche come container: `docker run -d -p 8443:8443 -v presenze-dati:/dati
ghcr.io/iz0bec/presenze-web:latest` (PIN nel log al primo avvio). Guida:
[docs/web.md](https://github.com/iz0bec/presenze-associazione/blob/main/docs/web.md).

Ogni archivio dell'applicazione contiene `presenze` (finestra) e `presenze-riga` (riga di comando).

**Windows**: si estrae lo zip e si avvia `presenze.exe`. Al primo avvio SmartScreen può avvisare che
l'editore è sconosciuto: «Ulteriori informazioni» → «Esegui comunque».

**macOS**: si estrae lo zip e si sposta `Presenze.app` in Applicazioni. L'app non è firmata da uno
sviluppatore Apple: al primo avvio macOS la blocca. Si apre da Impostazioni di Sistema → Privacy e
sicurezza → «Apri comunque», oppure da Terminale con
`xattr -dr com.apple.quarantine /Applications/Presenze.app`.

**Linux**: `tar -xzf presenze-…-linux-x86_64.tar.gz` e si avvia `./presenze`.

**Firmware ESP32** (con [espflash](https://github.com/esp-rs/espflash), dalla porta USB «UART»):

- prima installazione (cancella Wi-Fi e abbinamento):
  `espflash write-bin 0x0 presenze-esp32-completo-0x0.bin`
- aggiornamento (Wi-Fi e abbinamento restano):
  `espflash write-bin 0x50000 presenze-esp32-app-0x50000.bin`

In alternativa vanno bene `esptool.py write_flash` o il flasher web di Espressif, agli stessi indirizzi.
Configurazione dopo il caricamento: [docs/esp32.md](https://github.com/iz0bec/presenze-associazione/blob/main/docs/esp32.md).
