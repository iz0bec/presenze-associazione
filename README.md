<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Presentazione del progetto: applicazione desktop e terminale ESP32 per le presenze di Gestione Associazione
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# Presenze Associazione

Strumenti per registrare **entrate e uscite** dei volontari nel modulo **Presenze** di
[Gestione Associazione](https://github.com/iz0bec/gestione_associazione), attraverso la sua
**API v1** (richieste firmate RFC 9421, codici dei badge cifrati JWE, coda quando manca la rete):

| Parte | Cosa fa |
|---|---|
| [`desktop/`](desktop/) | **Applicazione desktop** (Windows, macOS, Linux): l'operatore al banco registra a mano entrate e uscite digitando il numero del badge o della tessera, anche con un'ora passata; utile anche per **provare** la funzione presenze. Con un lettore USB «a tastiera» diventa un lettore di badge. Comprende `presenze-riga`, la stessa cosa da riga di comando. |
| [`web/`](web/) | **App web** in Python per un PC Linux o un container, da usare con lo **smartphone** o un PC remoto, protetta da **PIN** e in HTTPS: le stesse timbrature del desktop e il **foglio presenze delle riunioni** (assemblea dei soci con il suo numero, spunte, deleghe, badge all'ingresso, quorum, convalida). Guida: [docs/web.md](docs/web.md). |
| [`esp32/`](esp32/) | **Terminale ESP32-S3** da parete: display OLED, tastiera a matrice 4×4 alfanumerica, pulsanti rapidi ENTRATA / USCITA / BADGE, cicalino; Wi-Fi, ora da internet, coda nella memoria del dispositivo. |
| [`ga-api/`](ga-api/) | Libreria Rust del protocollo, comune alle due: firma, cifratura, abbinamento con invito, coda. I test la confrontano bit per bit con l'implementazione di riferimento del gestionale. |
| [`dispositivo/`](dispositivo/) | Logica del terminale senza hardware (tastiera, schermate, stati), collaudata sul computer. |

Per riservatezza l'API non manda ai lettori l'elenco delle persone: si registra con il **numero
del badge** (o della tessera dell'anno, se il gestionale lo ammette) e il gestionale risponde con il
nome per conferma («Ciao Mario: entrata alle 9:02»). Solo l'app web, se l'amministratore le dà
l'ambito **Riunioni: foglio presenze**, riceve (cifrati) i nomi degli aventi diritto delle riunioni.

## Prima di cominciare: il gestionale

In breve, con gli errori frequenti: [docs/guida-rapida.md](docs/guida-rapida.md).

1. In *Sistema → API* l'amministratore crea un **invito** di tipo *Integrazione esterna* con l'ambito
   **Presenze: invio delle letture dei badge** (vale 24 ore, si usa una volta).
2. Il dispositivo usa l'invito e mostra l'**impronta**; l'amministratore la confronta con quella nella
   scheda della controparte e **attiva** il collegamento.
3. In *Presenze → Postazioni e lettori* si crea la **postazione** (es. «Banco della segreteria»)
   scegliendo quel collegamento.

Ogni dispositivo è un collegamento a sé: se uno si perde, si revoca solo quello.

## Applicazione desktop

Si scarica dalle [release](https://github.com/iz0bec/presenze-associazione/releases) oppure si
compila: `cargo build --release -p presenze-desktop` (Rust stabile; su Linux servono i pacchetti di
sviluppo di OpenSSL e di X11/Wayland). Guida: [docs/desktop.md](docs/desktop.md).

## App web (smartphone o PC remoto)

```bash
pipx install "git+https://github.com/iz0bec/presenze-associazione#subdirectory=web" && presenze-web
# oppure
docker run -d -p 8443:8443 -v presenze-dati:/dati ghcr.io/iz0bec/presenze-web:latest
```

Poi `https://<ip-del-pc>:8443/` dallo smartphone, con il PIN scritto nel log al primo avvio. Guida:
[docs/web.md](docs/web.md).

## Terminale ESP32

Componenti, collegamenti, compilazione e configurazione: [docs/esp32.md](docs/esp32.md).
Distinta dei materiali con prezzi e fornitori (Amazon.it, AliExpress, Temu) e guida completa alla
realizzazione, dalla stampa 3D al collaudo: [docs/distinta-materiali.pdf](docs/distinta-materiali.pdf)
(sorgente in `docs/distinta/`).

## Sviluppo

```bash
cargo test                         # libreria, logica del terminale, desktop
cargo run -p presenze-desktop      # interfaccia grafica
cd esp32 && cargo build --release  # firmware (serve espup, vedi docs/esp32.md)
```

Testi, commenti e messaggi in italiano; ogni file ha l'intestazione con autore e licenza.

## Licenza

[CC0 1.0 Universal](LICENSE): pubblico dominio. Autore: Bartolomeo Santoro aka IZ0BEC.
