<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Guida all'app web delle presenze (Python, PC Linux o container): installazione,
*              PIN, HTTPS, collegamento, timbrature e foglio presenze delle riunioni
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# App web delle presenze

Un piccolo server in Python che si installa su un PC Linux (o in un container) e si usa dal
browser di uno smartphone, di un tablet o di un PC remoto. Fa quello che fa l'app desktop
(timbrature con entrata, uscita o automatico, ora diversa, coda senza rete) e in più tiene il
**foglio presenze delle riunioni**: assemblea dei soci con il suo numero, spunte, deleghe, badge
all'ingresso, conteggio con il quorum e convalida finale.

L'app si sblocca con un **PIN**. Verso il gestionale usa lo stesso protocollo firmato e cifrato
del desktop e del terminale ESP32 (codice Python verificato con gli stessi vettori di `ga-api`).

## Installazione

**Con pipx su un PC Linux** (Python 3.10 o successivo):

```bash
pipx install presenze-web-1.1.0-py3-none-any.whl     # dalle release, oppure:
pipx install "git+https://github.com/iz0bec/presenze-associazione#subdirectory=web"
presenze-web                                          # avvia su https://<ip-del-pc>:8443/
```

Per l'avvio automatico c'è il servizio systemd `web/deploy/presenze-web.service` (utente
`presenze`, dati in `/var/lib/presenze-web`):

```bash
sudo cp web/deploy/presenze-web.service /etc/systemd/system/
sudo systemctl enable --now presenze-web
journalctl -u presenze-web        # qui compaiono il PIN creato e l'impronta del certificato
```

**Con Docker** (immagine pubblicata con le release):

```bash
docker run -d --name presenze-web --restart unless-stopped -p 8443:8443 \
  -v presenze-dati:/dati -e TZ=Europe/Rome ghcr.io/iz0bec/presenze-web:latest
docker logs presenze-web          # PIN creato e impronta del certificato
```

oppure `docker compose up -d` con `web/compose.yaml`.

## PIN

Al primo avvio, se non c'è un PIN, l'app ne crea uno di 6 cifre e lo scrive **una volta** nel
log (oppure lo prende da `PRESENZE_PIN`, solo se non ce n'è già uno). Si cambia dalla pagina
**Collegamento → Cambia il PIN** (chi era dentro deve sbloccare di nuovo) o con
`presenze-web pin` (poi riavviare il server).

- Da 4 a 12 cifre, conservato solo come impronta scrypt.
- Dopo 5 PIN sbagliati da uno stesso indirizzo si aspetta 1 minuto, poi 2, 4… fino a 1 ora; dopo
  30 sbagliati in 10 minuti da qualunque indirizzo l'app si ferma per 10 minuti.
- Uno sblocco vale 12 ore (`--durata`); **Blocca** in alto lo chiude subito.

## HTTPS

Il PIN e i nomi dei soci passano dal browser al server: l'app usa **HTTPS** da sola.

- Senza altro, crea un certificato autofirmato per gli indirizzi del PC (cartella `tls/` dei
  dati). Al primo accesso lo smartphone avvisa: si confronta l'**impronta SHA-256** scritta nel
  log con quella mostrata dal browser e si accetta.
- Con un certificato vero: `--certificato` e `--chiave` (o `PRESENZE_CERTIFICATO`,
  `PRESENZE_CHIAVE`).
- Dietro un proxy inverso con HTTPS (Caddy, nginx, Traefik): `--tls no --proxy`, e il proxy
  inoltra a `http://127.0.0.1:8443`.

Per usarla fuori dalla rete locale è meglio una VPN (WireGuard, Tailscale) che aprire la porta su
internet.

## Opzioni

| Opzione | Variabile | Predefinito |
|---|---|---|
| `--cartella` | `PRESENZE_CARTELLA` | `~/.local/share/presenze-web` (`/dati` nel container) |
| `--host` | `PRESENZE_HOST` | `0.0.0.0` (tutta la rete locale) |
| `--porta` | `PRESENZE_PORTA` | `8443` |
| `--tls auto\|no` | `PRESENZE_TLS` | `auto` |
| `--certificato`, `--chiave` | `PRESENZE_CERTIFICATO`, `PRESENZE_CHIAVE` | certificato creato da sé |
| `--proxy` | `PRESENZE_PROXY=1` | no |
| `--ca` | `PRESENZE_CA` | CA in più di cui fidarsi verso il gestionale |
| `--durata` | `PRESENZE_DURATA_ORE` | 12 ore |

`presenze-web stato` mostra collegamento, coda e se il PIN è impostato. I file di stato
(`config.json`, `chiavi.json`, `coda.json`) hanno lo stesso formato dell'app desktop.

## Collegamento al gestionale

Pagina **Collegamento**: indirizzo del gestionale, nome del dispositivo e **codice d'invito**, poi
**Abbina**. L'amministratore crea l'invito in **Sistema → API** (tipo «Integrazione esterna») con
gli ambiti:

- **Presenze: invio delle letture dei badge** (`presenze:lettori`) per le timbrature;
- **Riunioni: foglio presenze** (`riunioni:presenze`) per le riunioni. Contiene i nomi dei soci:
  il gestionale chiede la conferma sul trattamento dei dati personali.

Poi confronta l'**impronta** mostrata dall'app, attiva il collegamento e crea la postazione in
**Presenze → Postazioni**. Per usare l'app su **tutta la federazione** si lascia vuota la sezione
della postazione («Tutta la federazione»): le timbrature vanno nella sezione di ciascun socio e si
vedono le riunioni di tutti gli organi. Con una postazione di sezione si vedono solo le riunioni
degli organi di quella sezione.

Serve il gestionale con l'API delle riunioni (dalla versione successiva alla 1.3.0); con una
versione precedente le timbrature funzionano e la pagina Riunioni lo segnala.

## Timbrature

Come sul desktop: postazione, numero del badge (scritto o da un lettore USB collegato al
dispositivo, che manda Invio = **automatico**), poi **ENTRATA**, **USCITA** o **AUTOMATICO**.
«Ora diversa da adesso» usa l'ora del dispositivo da cui si timbra. Senza rete la lettura resta
in coda e parte da sola entro un minuto (o con **Invia ora**).

**Leggi il QR con la fotocamera**: per chi non ha il badge. Il socio mostra il QR delle presenze
(immagine o PDF scaricato dalla sua area personale o dato dalla segreteria; codice «anno-numero della
tessera», es. `2026-001234`) o il QR della tessera digitale; letto il codice, la timbratura parte in
automatico. Serve l'HTTPS (la fotocamera del browser non funziona su http). Usa il lettore di codici del
browser dove c'è (Chrome, Edge, Android), altrimenti la libreria **jsQR** 1.4.0 (Apache-2.0, inclusa in
`web/presenze_web/static/jsQR.js` con la sua licenza `jsQR.LICENSE.txt`).

Il numero del badge predefinito si può anche scrivere a mano: `2026-001234` (sulla tastiera del
terminale ESP32, che non ha il trattino, `2026*001234`).

## Riunioni

**Riunioni** elenca le riunioni convocate da ieri a fra due settimane; l'assemblea dei soci
compare con il suo **numero** (es. *Assemblea n. 2/2026*). Nel foglio presenze:

- in alto il **conteggio**: presenti, per delega, totale sugli aventi diritto al voto, e se il
  **quorum** della convocazione in corso (prima o seconda) è raggiunto;
- **badge o tessera** all'ingresso: segna presente il socio (o dice che non è tra gli aventi
  diritto, o che il badge è sconosciuto);
- l'elenco con la **ricerca** per nome o numero di socio e i pulsanti **Presente**,
  **Collegato** (riunioni in collegamento), **Giustificato**, **Assente**;
- **Delega**: si sceglie il delegato tra i presenti (entro il massimo di deleghe dell'organo);
- **Convalida le presenze** chiude il foglio: da lì non si modifica più. Lo riapre chi verbalizza
  dal gestionale (Organi → riunione → Foglio presenze → Riapri), dove si vede chi ha convalidato
  e quando.

## Sviluppo

```bash
cd web
uv venv && uv pip install -e ".[test]"
.venv/bin/pytest          # vettori del gestionale + app con un gestionale finto
.venv/bin/presenze-web --cartella /tmp/prova avvia --porta 8443
```
