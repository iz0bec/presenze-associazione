<!--
******************************************************
* Progetto:    Presenze Associazione
* Autore:      Bartolomeo Santoro aka IZ0BEC
* Email:       info@iz0bec.info
* Descrizione: Contenitore del terminale ESP32: requisiti e misure dei componenti per il progetto
*              in Mitcad (stampa 3D FDM, montaggio a parete e supporto da tavolo)
* Licenza:     CC0 1.0 Universal (pubblico dominio)
* SPDX-License-Identifier: CC0-1.0
******************************************************
-->

# Contenitore del terminale (prima versione, da provare in stampa)

Scelte (29/11/2026): **OLED 0,96" SSD1306**, **tastiera 4×4 a membrana adesiva**, montaggio
**a parete** con un **supporto inclinato da tavolo** separato, **stampa 3D FDM** (PLA/PETG).

## Componenti e misure di riferimento (da verificare col calibro sui pezzi veri)

| Componente | Misure | Note per il contenitore |
|---|---|---|
| ESP32-S3-DevKitC-1 | 69 × 26 mm, alto circa 13 mm con i pin (senza connettori femmina) | su colonnine dietro, porte USB verso il basso; foro per il cavo |
| OLED 0,96" SSD1306 | modulo 27,3 × 27,8 mm; vetro 26,7 × 19,3 mm; area attiva 21,7 × 10,9 mm; 4 fori Ø 2 mm a interasse ~23 × 23,5 mm | finestra sul frontale con battuta, fissaggio con viti M2 o perni |
| Tastiera a membrana 4×4 | 69 × 77 mm, spessore ~1 mm, cavo piatto a 8 fili largo ~20 mm | incollata in una tasca profonda 0,6 mm sul frontale; fessura 22 × 2 mm per il cavo |
| Pulsanti ENTRATA / USCITA / BADGE | 3 pulsanti da pannello Ø 12 mm (foro 12,2 mm) | in fila sotto il display, etichette in rilievo |
| Cicalino attivo | Ø 12 mm, alto 9,5 mm | fori di sfogo sul fianco |

## Requisiti del progetto

- Pareti 2,5 mm, fondo/frontale 2,4 mm, raggi esterni 3 mm; stampabile senza supporti.
- Due parti: **frontale** (display, pulsanti, tasca della tastiera) e **guscio posteriore**; chiusura
  con 4 viti M3 in inserti a caldo (foro 4,2 mm, profondità 5 mm).
- Retro: due **asole a chiave** per viti da muro (testa 8 mm), interasse 80 mm; uscita del cavo USB
  dal basso con fermacavo.
- **Supporto da tavolo** separato: inclinazione 30°, si aggancia alle stesse asole, base con
  incavi per piedini antiscivolo.
- Tutte le quote principali come **parametri** (misure dei componenti, spessori, tolleranza 0,3 mm),
  per adattarlo ai moduli reali.
- Esportazione **STL** di ogni parte in `contenitore/`.

## Correzioni dopo il primo montaggio (01/12/2026)

Il primo terminale stampato e montato ha mostrato alcuni problemi, corretti nel file Mitcad (STL, 3MF e
STEP esportati di nuovo):

- **ESP32 più alto di 1 mm** (`EspLift` da 11 a 12 mm): le USB-C restavano circa 1 mm sotto la finestra
  di uscita. La finestra resta dov'era: la sua quota ora dipende da `EspUsbZ` (centro delle USB-C sopra
  il circuito, 0,6 mm) e non più solo dall'altezza dei supporti.
- **Sede del display**: le saldature del connettore a 4 pin e la piega del flat del vetro impedivano al
  modulo OLED di appoggiare. Nel frontale, dall'interno, una tasca per le saldature lungo il bordo alto
  del modulo (`OledPinW` × `OledPinH`, profonda `OledPinDepth` = 2 mm: restano 0,4 mm di frontale) e due
  scarichi per la piega del flat sopra e sotto il vetro (`OledFlexW` × `OledFlexH`, profondi come la
  battuta del vetro).
- **Scritta sul retro**: «IZ0BEC» e «progetto libero · iz0bec.info» incise per 0,6 mm
  (`RetroTextDepth`), fra le due asole a chiave; si stampano sul piatto senza supporti.
- **Supporto da tavolo con perni a incastro**: al posto delle due viti M4 con i dadi, due **perni a
  fungo** da stampare a parte (`perno-supporto.stl`, due copie), con la testa sul piatto: niente supporti
  di stampa, né per i perni né per il supporto, che ha solo due fori orizzontali Ø 4 mm alle quote delle
  asole a chiave. Il perno ha un gambo unico (`PegD` = 3,9 mm) che si infila a pressione nel foro del
  supporto (gioco `PegFit` = 0,15 mm; se resta lasco, una goccia di colla) e sporge quanto il fondo del
  guscio; la testa (`PegHeadD` = 7,6 mm, alta `PegHeadH` = 2,4 mm) entra nella camera dell'asola. Il
  terminale si aggancia come a muro: si appoggiano gli ingressi delle asole sulle teste, si spinge e lo
  si fa scendere di 9 mm finché il fondo poggia sul dente.
- **Alimentazione con batteria tampone** (facoltativa): nel guscio una **culla per una LiPo piatta 102050**
  sul fianco sinistro (`BatT` × `BatW` × `BatL`, sponde alte `CradleH`), le **sponde per il modulo di
  carica USB-C** (tipo IP5306, `ModX` × `ModY`) sul fianco destro con la **finestra per la sua USB-C**,
  che fa da presa esterna, e il **foro Ø 6,3 mm per l'interruttore** MTS-102 (`SwY`, `SwZ`). La 103450
  da 2000 mAh non entra nel guscio di questa misura (servirebbero circa 34 mm in una direzione dove ce
  ne sono 23-24): per usarla bisogna allargare il contenitore. Le misure del modulo cambiano da un
  venditore all'altro: verificarle col calibro e aggiornare i parametri prima di stampare il guscio.

Il file `contenitore-terminale.sc` (SolidCraft) è ancora quello della prima versione: per SolidCraft o
altri CAD usare lo STEP. Il guscio posteriore va stampato dopo aver verificato le misure del modulo di carica comprato.

## Tappi per i fori dei pulsanti (05/12/2026)

Per chiudere i fori Ø 12,2 mm dei pulsanti quando non si montano (ENTRATA e USCITA si fanno anche
con A / B della tastiera): `contenitore/tappo-pulsante.stl` (e `.step`), generati da
`contenitore/genera_tappo.py` (CadQuery, misure come parametri in testa allo script:
`uv run --with cadquery python contenitore/genera_tappo.py`).

- Testa Ø 16 × 1,6 mm con smusso sul bordo a vista; gambo Ø 11,9 mm che attraversa il frontale da
  2,4 mm; dente Ø 12,9 mm con cono d'invito che aggancia il frontale da dietro; 4 alette (fessure da
  1,2 mm) che si flettono all'inserimento. Ingombro dietro il frontale 3,8 mm.
- Stampa: **testa sul piatto**, senza supporti, 100% di riempimento o 3-4 perimetri; una copia per
  ogni foro da chiudere. Si spinge dal davanti finché scatta; si toglie stringendo le alette da dentro.
- Se entra troppo duro o resta lasco: `DENTE_D` (interferenza) e `GAMBO_D` (gioco nel foro).

## Prima versione del progetto (29/11/2026)

File in `contenitore/`:

- `contenitore-terminale.mitcad`: progetto **parametrico** Mitcad (l'originale: le modifiche si fanno qui);
- `contenitore-terminale.step`: i tre pezzi in STEP, per **Fusion 360** (File → Apri / Carica) e
  qualsiasi altro CAD;
- `contenitore-terminale.sc`: lo stesso STEP salvato in **SolidCraft**;
- gli STL già orientati sul piatto: `frontale.stl`, `guscio-posteriore.stl`, `supporto-tavolo.stl` e (dal 01/12/2026) `perno-supporto.stl`, da stampare in due copie.
- `frontale.3mf`: progetto di Bambu Studio del frontale, pronto per la Bambu Lab P1S.

STEP e SolidCraft contengono i solidi finiti, senza la cronologia né i parametri: dopo una modifica
nel file Mitcad vanno esportati di nuovo.

Misure esterne: **81,6 × 141,5 × 28,8 mm** (profondità interna 24 mm).

| Parte | Orientamento di stampa | Contenuto |
|---|---|---|
| Frontale | faccia a vista sul piatto | finestra OLED con battuta del vetro dall'interno, 4 perni di centraggio Ø 1,7 per i fori del modulo, 3 fori Ø 12,2 per i pulsanti, scritte incise ENTRATA / USCITA / BADGE, scanalatura di riferimento per la tastiera, fessura 22 × 2 mm per il cavo piatto, 4 torrette Ø 8 con foro per inserto M3 (4,2 × 5 mm) |
| Guscio posteriore | retro sul piatto | 4 colonne con foro passante M3 e sede della testa dal retro (viti M3 × 20), 2 asole a chiave (interasse 80 mm, testa 8 mm) con camera interna, supporti dell'ESP32 con guide laterali e battuta lato antenna, finestra per le due USB-C sul fondo, fermacavo con passaggio per fascetta, anello per il cicalino sul fianco destro con 5 fori di sfogo |
| Supporto da tavolo | di fianco | telaio cavo con inclinazione di 30° dalla verticale, dente che regge il fondo del terminale (con passaggio per il cavo USB), 2 fori Ø 4,4 per viti M4 alle stesse quote delle asole, 4 incavi Ø 10,5 per piedini adesivi |

Differenze dalla specifica:

- **Tastiera**: niente tasca da 0,6 mm. Con il frontale stampato a faccia in giù, il fondo della tasca
  sarebbe un ponte di 69 × 77 mm sospeso nel vuoto. Al suo posto c'è una scanalatura larga 0,8 mm e
  profonda 0,4 mm che segna dove incollare la tastiera.
- **Etichette** incise invece che in rilievo, per lo stesso motivo.
- **Asole a chiave** spostate in alto (vite alta a 9,5 mm sotto il bordo superiore): al centro la
  camera dell'asola alta urtava il corpo del pulsante centrale.
- **Supporto da tavolo**: si aggancia alle asole con due viti M4. Per ciascuna, un dado dal lato del
  supporto e un secondo dado davanti fanno da distanziale: lasciano circa 3 mm per il fondo del guscio.

Da verificare col calibro prima della stampa definitiva (sono tutti parametri nel file Mitcad):
posizione del vetro e dell'area attiva sul modulo OLED (`GlassOffY`), interasse dei fori OLED,
profondità reale dei pulsanti da pannello (`InnerDepth`), altezza dei pin dell'ESP32 (`EspLift`),
posizione delle USB-C sul circuito. L'ESP32 è tenuto dalle guide: per bloccarlo del tutto basta un
po' di biadesivo sui supporti.

## Alloggio dell'ESP32 e tappo della finestra USB (11/12/2026)

La scheda montata non era la DevKitC-1 originale (26 × 69 mm) ma una da **32 mm di larghezza**, con il
circuito lungo **57 mm** e l'**antenna che sporge 7 mm** oltre il circuito. Non entrava fra le guide
laterali e restava appoggiata sopra di esse, più in alto del previsto: per questo le USB-C non erano
allineate alla finestra. Nel guscio posteriore (gruppo «Guscio: supporti ESP32»):

- **Larghezza** `EspW` = 32 mm: le guide laterali stanno a ±16,3 mm (gioco `Tol` = 0,3 mm per lato).
- **Lunghezza** `EspL` = `EspPcbL` + `EspAnt` (57 + 7 mm): la battuta di fine corsa sta dopo la punta
  dell'antenna; gli appoggi e le guide dal lato antenna stanno sotto la fine del circuito, non sotto
  l'antenna.
- **Appoggi per il biadesivo**: due piani larghi `EspPadW` = 20 mm (fra le file di pin, sotto il
  circuito che è piatto) e **più bassi di `EspTape` = 1 mm**, lo spessore del biadesivo. Il circuito
  resta a 14,4 mm dal fondo esterno, con le USB-C alla quota della finestra, che non è cambiata; i pin
  (circa 10 mm sotto il circuito) restano 2 mm sopra il fondo.
- Controllato con una sagoma provvisoria della scheda (circuito, pin, modulo con antenna, USB-C): non
  tocca batteria, modulo di carica, colonne né asole.

**Tappo della finestra USB** (`tappo-finestra-usb.stl`), per chiuderla quando la scheda si alimenta dal
modulo di carica sul fianco. È nel file Mitcad come corpo a parte, legato alle misure della finestra
(parametri `Tappo…`): bordo esterno di 2 mm (`TappoBordo`, spesso `TappoFlangia` = 1,6 mm), corpo cavo
con pareti da 1 mm che entra nella finestra con 0,1 mm di gioco per lato, e due **dentini arrotondati**
che scattano dietro la parete (sporgono `TappoDente` = 0,4 mm). Entra solo 0,9 mm oltre la parete
(`TappoOltre`) perché subito dietro ci sono le USB-C. Stampa: **bordo sul piatto**, senza supporti. Si
spinge finché scatta; si toglie tirando dal bordo. Se è troppo duro o resta lasco: `TappoDente`.

Il progetto Bambu Studio del guscio (`guscio-posteriore.3mf`) e i file SolidCraft vanno rifatti dal
nuovo `guscio-posteriore.stl` e dallo STEP.
