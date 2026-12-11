<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Guida rapida: collegare un lettore (terminale ESP32, app desktop, app web) al
*              gestionale e legarlo a una postazione; errori frequenti
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# Guida rapida: collegare un lettore e la sua postazione

Tre passi, sempre in quest'ordine: **invito** (gestionale) → **abbinamento** (lettore) →
**attivazione e postazione** (gestionale). Valgono per il terminale ESP32, l'app desktop e l'app web.

## 1. Gestionale: creare l'invito

**Sistema → API → Nuovo invito**

- **Tipo: «Integrazione esterna (sito, app, gestionale)»** ⚠️ non «Installazione di Gestione
  Associazione» (altrimenti il lettore riceve l'errore 400).
- Nome: quello del lettore (es. «Terminale ingresso»).
- Ambiti: **Presenze: invio delle letture dei badge**; per l'app web delle riunioni anche
  **Riunioni: foglio presenze** (chiede la conferma sui dati personali).
- Copiare il codice `ga1-…`: si vede **una volta sola** e vale **24 ore**, per un solo abbinamento.

## 2. Lettore: abbinare

| Lettore | Dove | Cosa fare |
|---|---|---|
| **Terminale ESP32** | console USB: `espflash monitor -p /dev/cu.wchusbserial…` | `wifi <rete> <password>`, `gestionale https://…`, `nome <nome>`, poi `abbina ga1-…` |
| **App desktop** | ⚙ Collegamento | indirizzo, nome, codice d'invito → **Abbina** |
| **App web** | pagina **Collegamento** | indirizzo, nome, codice d'invito → **Abbina** |

Il lettore mostra l'**impronta** (8 gruppi di 4 caratteri): annotarla.

## 3. Gestionale: attivare e dare la postazione

1. **Sistema → API**, aprire la controparte appena nata («in prova»): l'**impronta** deve essere
   uguale a quella del lettore → **Attiva**.
2. **Presenze → Postazioni e lettori**: creare la postazione (o **Modifica** su una esistente) e nel campo
   **Lettore** scegliere **la controparte appena attivata**.
   - **Sezione**: quella del lettore, oppure **«Tutta la federazione»** (le presenze vanno nella
     sezione di ciascun socio; l'app web vede le riunioni di tutti gli organi).

## 4. Lettore: scegliere la postazione e provare

- **Terminale ESP32**: `postazioni` (deve elencarla) → `postazione <codice>` → `prova` → `invia` se
  ci sono letture in coda. `stato` riepiloga tutto.
- **App desktop / app web**: la postazione compare nel menu a tendina; **Prova il collegamento**.

## Se qualcosa non va

| Sintomo | Causa | Rimedio |
|---|---|---|
| Abbinamento: **HTTP 400** «Il tipo non corrisponde all'invito» | invito creato come «Installazione di Gestione Associazione» | revocare quella controparte; nuovo invito **«Integrazione esterna»** |
| Abbinamento: **HTTP 410** | invito già usato, scaduto o copiato male | nuovo invito |
| `prova` dice «in prova» | impronta non ancora confermata | passo 3.1 |
| `postazioni` vuoto, **letture ferme in coda** | la postazione è legata a un **altro collegamento** (es. uno vecchio, revocato) | passo 3.2: nella postazione scegliere il lettore giusto, poi `postazione <codice>` e `invia` |
| HTTP 403 «Ambito non concesso» | manca l'ambito (es. riunioni) | Sistema → API: aggiungere l'ambito alla controparte |
| Il terminale riabbinato | chiavi nuove = controparte nuova | rifare il passo 3 (attivare **e** ricollegare la postazione); revocare la vecchia |

Le letture fatte senza rete o senza postazione **non si perdono**: restano in coda e partono appena il
problema è risolto (da sole entro un minuto, o con `invia` / **Invia ora**).

Guide complete: [esp32.md](esp32.md) · [desktop.md](desktop.md) · [web.md](web.md).
