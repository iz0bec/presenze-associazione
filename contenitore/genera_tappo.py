# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Tappo a scatto per i fori dei pulsanti del frontale (Ø 12,2 mm, frontale 2,4 mm):
# *              genera tappo-pulsante.stl e .step con CadQuery, testa sul piatto, senza supporti
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
# Uso: uv run --with cadquery python contenitore/genera_tappo.py
from pathlib import Path

import cadquery as cq

# misure del frontale (docs/contenitore.md)
FORO = 12.2  # foro del pulsante
FRONTALE = 2.4  # spessore del frontale
# misure del tappo (mm)
TESTA_D = 16.0  # testa che copre il foro dal davanti
TESTA_H = 1.6
SMUSSO = 0.6  # smusso del bordo a vista
GAMBO_D = FORO - 0.3  # gambo nel foro, gioco 0,15 per lato
GIOCO_Z = 0.2  # agio sullo spessore del frontale
DENTE_D = FORO + 0.7  # dente che aggancia il frontale da dietro (0,35 per lato)
DENTE_H = 0.8  # tratto dritto del dente
INVITO_H = 1.2  # cono d'invito sotto il dente
PUNTA_D = FORO - 0.6
PARETE = 1.2  # parete delle alette
FESSURE = 4  # alette
FESSURA_L = 1.2  # larghezza delle fessure

z_dente = TESTA_H + FRONTALE + GIOCO_Z
altezza = z_dente + DENTE_H + INVITO_H

testa = cq.Workplane("XY").circle(TESTA_D / 2).extrude(TESTA_H).faces("<Z").edges().chamfer(SMUSSO)
gambo = cq.Workplane("XY").workplane(offset=TESTA_H).circle(GAMBO_D / 2).extrude(z_dente - TESTA_H)
# dente: profilo ruotato (tratto dritto + cono d'invito); la battuta piatta verso il frontale
# sporge di 0,5 mm: si stampa senza supporti
profilo = (
    cq.Workplane("XZ")
    .polyline([
        (0, z_dente), (DENTE_D / 2, z_dente), (DENTE_D / 2, z_dente + DENTE_H),
        (PUNTA_D / 2, altezza), (0, altezza),
    ])
    .close()
    .revolve(360, (0, 0, 0), (0, 1, 0))
)
tappo = testa.union(gambo).union(profilo)
# interno cavo e fessure: le alette si flettono quando il tappo entra nel foro
interno_d = GAMBO_D - 2 * PARETE
tappo = tappo.cut(cq.Workplane("XY").workplane(offset=TESTA_H).circle(interno_d / 2).extrude(altezza))
inizio = TESTA_H + 0.4
for i in range(FESSURE // 2):
    fessura = (
        cq.Workplane("XY").workplane(offset=inizio)
        .rect(DENTE_D + 2, FESSURA_L).extrude(altezza - inizio + 1)
        .rotate((0, 0, 0), (0, 0, 1), i * 180 / (FESSURE // 2))
    )
    tappo = tappo.cut(fessura)

cartella = Path(__file__).parent
cq.exporters.export(tappo, str(cartella / "tappo-pulsante.stl"), tolerance=0.01, angularTolerance=0.1)
cq.exporters.export(tappo, str(cartella / "tappo-pulsante.step"))
bb = tappo.val().BoundingBox()
print(f"tappo: {bb.xlen:.1f} × {bb.ylen:.1f} × {bb.zlen:.1f} mm, volume {tappo.val().Volume():.0f} mm³")
