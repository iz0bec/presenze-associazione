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

# Contenitore del terminale (in progettazione)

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
