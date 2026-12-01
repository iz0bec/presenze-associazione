# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Genera lo schema elettrico KiCad del terminale (schema/terminale.kicad_sch)
# *              Uso: python3 schema/genera_schema.py schema/terminale.kicad_sch
# *                   kicad-cli sch export pdf -o docs/schema-elettrico.pdf schema/terminale.kicad_sch
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
"""Genera lo schema elettrico KiCad 9 del terminale presenze (ESP32-S3-DevKitC-1)."""
import sys, uuid

G = 1.27  # passo griglia
def g(n): return round(n * G, 4)
def U(): return str(uuid.uuid4())
ROOT = U()

F = '(effects (font (size 1.27 1.27)))'
FL = '(effects (font (size 1.27 1.27)) (justify left))'
FH = '(effects (font (size 1.27 1.27)) (hide yes))'

def pin(num, name, x, y, ang, length=2.54, kind="passive"):
    return (f'(pin {kind} line (at {x} {y} {ang}) (length {length}) '
            f'(name "{name}" {F}) (number "{num}" {F}))')

def libsym(name, ref, value, graphics, pins, ref_at, val_at, hide_names=False, hide_nums=False):
    pn = '(pin_names (offset 1.016)' + (' (hide yes)' if hide_names else '') + ')'
    pnum = '(pin_numbers (hide yes))' if hide_nums else ''
    return f'''(symbol "presenze:{name}" {pnum} {pn} (exclude_from_sim no) (in_bom yes) (on_board yes)
  (property "Reference" "{ref}" (at {ref_at[0]} {ref_at[1]} 0) {F})
  (property "Value" "{value}" (at {val_at[0]} {val_at[1]} 0) {F})
  (property "Footprint" "" (at 0 0 0) {FH})
  (property "Datasheet" "" (at 0 0 0) {FH})
  (symbol "{name}_0_1" {graphics})
  (symbol "{name}_1_1" {" ".join(pins)}))'''

def rect(x1, y1, x2, y2):
    return f'(rectangle (start {x1} {y1}) (end {x2} {y2}) (stroke (width 0.254) (type default)) (fill (type background)))'
def poly(pts, fill="none", w=0.254):
    p = " ".join(f"(xy {x} {y})" for x, y in pts)
    return f'(polyline (pts {p}) (stroke (width {w}) (type default)) (fill (type {fill})))'
def circ(x, y, r, fill="none"):
    return f'(circle (center {x} {y}) (radius {r}) (stroke (width 0.254) (type default)) (fill (type {fill})))'

# ---------------- simboli ----------------
# ESP32-S3-DevKitC-1: connettore J1 (22 pin) a destra, GND di J3 a sinistra
J1 = ["3V3", "3V3", "RST", "GPIO4", "GPIO5", "GPIO6", "GPIO7", "GPIO15", "GPIO16", "GPIO17",
      "GPIO18", "GPIO8", "GPIO3", "GPIO46", "GPIO9", "GPIO10", "GPIO11", "GPIO12", "GPIO13",
      "GPIO14", "5V", "GND"]
esp_pins = []
for i, n in enumerate(J1):
    esp_pins.append(pin(f"J1-{i+1}", n, g(17), g(21 - 2 * i), 180, g(5)))
esp_pins.append(pin("J3-1", "GND", g(-17), g(-17), 0, g(5)))
esp_pins.append(pin("J3-21", "GND", g(-17), g(-19), 0, g(5)))
esp_gfx = rect(g(-12), g(24), g(12), g(-24)) + \
    f'(text "USB «UART»\\n5 V + console" (at 0 {g(-21)} 0) {F})'
syms = [libsym("ESP32-S3-DevKitC-1", "U", "ESP32-S3-DevKitC-1", esp_gfx, esp_pins,
               (0, g(26)), (0, g(-26)))]

oled_pins = [pin("1", "GND", g(-10), g(3), 0, g(2)), pin("2", "VCC", g(-10), g(1), 0, g(2)),
             pin("3", "SCL", g(-10), g(-1), 0, g(2)), pin("4", "SDA", g(-10), g(-3), 0, g(2))]
oled_gfx = rect(g(-8), g(5), g(8), g(-5)) + f'(text "SSD1306\\n128×64 I²C\\n0x3C" (at {g(2)} 0 0) {F})'
syms.append(libsym("OLED_SSD1306", "DS", "OLED 0,96\\\" SSD1306", oled_gfx, oled_pins, (0, g(6)), (0, g(-6))))

kp_names = ["R1", "R2", "R3", "R4", "C1", "C2", "C3", "C4"]
kp_pins = [pin(str(i + 1), n, g(-10), g(7 - 2 * i), 0, g(2)) for i, n in enumerate(kp_names)]
kp_gfx = rect(g(-8), g(9), g(8), g(-9)) + f'(text "Tastiera\\n4×4\\nmembrana" (at {g(2)} 0 0) {F})'
syms.append(libsym("KEYPAD_4x4", "J", "Tastiera 4×4", kp_gfx, kp_pins, (0, g(10)), (0, g(-10))))

sw_gfx = circ(g(-1.5), 0, 0.5) + circ(g(1.5), 0, 0.5) + \
    poly([(g(-1.5), g(1)), (g(1.5), g(1))]) + poly([(0, g(1)), (0, g(2))])
sw_pins = [pin("1", "1", g(-4), 0, 0, g(2)), pin("2", "2", g(4), 0, 180, g(2))]
syms.append(libsym("SW_Push", "SW", "SW_Push", sw_gfx, sw_pins, (0, g(3)), (0, g(-2)), True, True))

r_gfx = rect(g(-2), g(0.8), g(2), g(-0.8))
r_pins = [pin("1", "~", g(-3), 0, 0, g(1)), pin("2", "~", g(3), 0, 180, g(1))]
syms.append(libsym("R", "R", "R", r_gfx, r_pins, (0, g(2)), (0, g(-2)), True, True))

q_gfx = circ(g(1), 0, g(2.5)) + poly([(g(-1), g(1.5)), (g(-1), g(-1.5))], w=0.508) + \
    poly([(g(-2), 0), (g(-1), 0)]) + poly([(g(-1), g(0.5)), (g(2), g(2))]) + \
    poly([(g(-1), g(-0.5)), (g(2), g(-2))]) + \
    poly([(g(1.1), g(-1.15)), (g(2), g(-2)), (g(1.55), g(-0.85)), (g(1.1), g(-1.15))], fill="outline")
q_pins = [pin("1", "B", g(-4), 0, 0, g(2)), pin("2", "C", g(2), g(4), 270, g(2)),
          pin("3", "E", g(2), g(-4), 90, g(2))]
syms.append(libsym("NPN", "Q", "NPN", q_gfx, q_pins, (g(5), g(1)), (g(5), g(-1)), True, False))

bz_gfx = circ(0, 0, g(2)) + f'(text "+" (at {g(-1.5)} {g(2.5)} 0) {F})'
bz_pins = [pin("1", "+", 0, g(4), 270, g(2)), pin("2", "-", 0, g(-4), 90, g(2))]
syms.append(libsym("Buzzer", "BZ", "Buzzer", bz_gfx, bz_pins, (g(4), g(1)), (g(4), g(-1)), True, False))

# Alimentazione con batteria tampone (facoltativa)
bt_gfx = poly([(g(-2), g(0.6)), (g(2), g(0.6))], w=0.508) + poly([(g(-1), g(-0.6)), (g(1), g(-0.6))], w=0.508) + \
    f'(text "+" (at {g(-2.5)} {g(1.8)} 0) {F})'
bt_pins = [pin("1", "+", 0, g(4), 270, g(3.4)), pin("2", "-", 0, g(-4), 90, g(3.4))]
syms.append(libsym("LiPo", "BT", "LiPo", bt_gfx, bt_pins, (g(4), g(1)), (g(4), g(-1)), True, False))

mod_pins = [pin("1", "BAT+", g(-14), g(2), 0, g(2)), pin("2", "BAT-", g(-14), g(-2), 0, g(2)),
            pin("3", "OUT+", g(14), g(2), 180, g(2)), pin("4", "OUT-", g(14), g(-2), 180, g(2))]
mod_gfx = rect(g(-12), g(5), g(12), g(-5)) + \
    f'(text "IP5306\\nUSB-C" (at 0 0 0) {F})'
syms.append(libsym("MOD_CARICA", "U", "Modulo di carica USB-C", mod_gfx, mod_pins, (0, g(6)), (0, g(-6))))

sws_gfx = circ(g(-1.5), 0, 0.5) + circ(g(1.5), 0, 0.5) + poly([(g(-1.1), g(0.3)), (g(1.5), g(1.6))])
sws_pins = [pin("1", "1", g(-4), 0, 0, g(2)), pin("2", "2", g(4), 0, 180, g(2))]
syms.append(libsym("SW_SPST", "SW", "SW_SPST", sws_gfx, sws_pins, (0, g(3)), (0, g(-2)), True, True))

# ---------------- istanze ----------------
items = []
pin_offsets = {}  # lib -> {num: (x,y)} in coordinate del simbolo (Y in su)
def reg(name, pins_src):
    import re
    d = {}
    for p in pins_src:
        m = re.search(r'\(at (\S+) (\S+) \S+\).*\(number "([^"]+)"', p)
        d[m.group(3)] = (float(m.group(1)), float(m.group(2)))
    pin_offsets[name] = d
reg("ESP32-S3-DevKitC-1", esp_pins); reg("OLED_SSD1306", oled_pins); reg("KEYPAD_4x4", kp_pins)
reg("SW_Push", sw_pins); reg("R", r_pins); reg("NPN", q_pins); reg("Buzzer", bz_pins)
reg("LiPo", bt_pins); reg("MOD_CARICA", mod_pins); reg("SW_SPST", sws_pins)

def place(lib, ref, value, x, y, ref_dxy=None, val_dxy=None, left=False):
    nums = pin_offsets[lib]
    pins = " ".join(f'(pin "{n}" (uuid "{U()}"))' for n in nums)
    rx, ry = ref_dxy if ref_dxy else (0, -g(3))
    vx, vy = val_dxy if val_dxy else (0, g(3))
    items.append(f'''(symbol (lib_id "presenze:{lib}") (at {x} {y} 0) (unit 1) (exclude_from_sim no) (in_bom yes) (on_board yes) (dnp no) (uuid "{U()}")
  (property "Reference" "{ref}" (at {round(x+rx,4)} {round(y+ry,4)} 0) {FL if left else F})
  (property "Value" "{value}" (at {round(x+vx,4)} {round(y+vy,4)} 0) {FL if left else F})
  (property "Footprint" "" (at {x} {y} 0) {FH})
  (property "Datasheet" "" (at {x} {y} 0) {FH})
  {pins}
  (instances (project "terminale" (path "/{ROOT}" (reference "{ref}") (unit 1)))))''')
    return {n: (round(x + px, 4), round(y - py, 4)) for n, (px, py) in nums.items()}

def label(name, at, side):
    """side: 'r' il testo va a destra del punto, 'l' a sinistra."""
    x, y = at
    ang, just = (0, "left") if side == "r" else (180, "right")
    items.append(f'(label "{name}" (at {x} {y} {ang}) (fields_autoplaced yes) '
                 f'(effects (font (size 1.27 1.27)) (justify {just} bottom)) (uuid "{U()}"))')

def wire(a, b):
    items.append(f'(wire (pts (xy {a[0]} {a[1]}) (xy {b[0]} {b[1]})) (stroke (width 0) (type default)) (uuid "{U()}"))')

def noconn(at):
    items.append(f'(no_connect (at {at[0]} {at[1]}) (uuid "{U()}"))')

def text(s, x, y, size=1.27, bold=False):
    b = " (bold yes)" if bold else ""
    s = s.replace('"', '\\"').replace("\n", "\\n")
    items.append(f'(text "{s}" (exclude_from_sim no) (at {x} {y} 0) '
                 f'(effects (font (size {size} {size}){b}) (justify left top)) (uuid "{U()}"))')

# ESP32
u1 = place("ESP32-S3-DevKitC-1", "U1", "ESP32-S3-DevKitC-1", g(60), g(70), (0, -g(26)), (0, g(26)))
net_j1 = {1: "+3V3", 2: None, 3: None, 4: "KP_R1", 5: "KP_R2", 6: "KP_R3", 7: "KP_R4",
          8: "KP_C1", 9: "KP_C2", 10: "KP_C3", 11: "KP_C4", 12: "SDA", 13: None, 14: None,
          15: "SCL", 16: "BTN_ENTRATA", 17: "BTN_USCITA", 18: "BTN_BADGE", 19: "BUZZER",
          20: None, 21: "+5V", 22: "GND"}
for i, n in net_j1.items():
    p = u1[f"J1-{i}"]
    if n:
        e = (round(p[0] + g(2), 4), p[1]); wire(p, e); label(n, e, "r")
    else:
        noconn(p)
for k in ("J3-1", "J3-21"):
    p = u1[k]; e = (round(p[0] - g(2), 4), p[1]); wire(p, e); label("GND", e, "l")

# OLED
ds = place("OLED_SSD1306", "DS1", "OLED 0,96\\\" SSD1306", g(150), g(32), (0, -g(7)), (0, g(7)))
for n, net in (("1", "GND"), ("2", "+3V3"), ("3", "SCL"), ("4", "SDA")):
    p = ds[n]; e = (round(p[0] - g(2), 4), p[1]); wire(p, e); label(net, e, "l")

# Tastiera
kp = place("KEYPAD_4x4", "J2", "Tastiera 4×4 a membrana", g(150), g(70), (0, -g(11)), (0, g(11)))
for i, net in enumerate(["KP_R1", "KP_R2", "KP_R3", "KP_R4", "KP_C1", "KP_C2", "KP_C3", "KP_C4"]):
    p = kp[str(i + 1)]; e = (round(p[0] - g(2), 4), p[1]); wire(p, e); label(net, e, "l")

# Pulsanti
for j, (ref, nome, net) in enumerate((("SW1", "ENTRATA", "BTN_ENTRATA"), ("SW2", "USCITA", "BTN_USCITA"),
                                      ("SW3", "BADGE", "BTN_BADGE"))):
    y = g(102 + 8 * j)
    sw = place("SW_Push", ref, nome, g(150), y, (0, -g(3)), (0, g(2)))
    p = sw["1"]; e = (round(p[0] - g(2), 4), p[1]); wire(p, e); label(net, e, "l")
    p = sw["2"]; e = (round(p[0] + g(2), 4), p[1]); wire(p, e); label("GND", e, "r")

# Cicalino: GPIO13 -> R1 1k -> base Q1; collettore -> BZ1-; BZ1+ -> 5V; emettitore -> GND
qx, qy = g(200), g(118)
q = place("NPN", "Q1", "S8050 / 2N2222", qx, qy, (g(5), -g(1)), (g(5), g(1)), True)
r = place("R", "R1", "1 kΩ", round(qx - g(9), 4), qy, (0, -g(2)), (0, g(2)))
wire(r["2"], q["1"])
p = r["1"]; e = (round(p[0] - g(2), 4), p[1]); wire(p, e); label("BUZZER", e, "l")
bz = place("Buzzer", "BZ1", "Cicalino attivo 5 V", round(qx + g(2), 4), round(qy - g(10), 4), (g(3), -g(1)), (g(3), g(1)), True)
wire(bz["2"], q["2"])
p = bz["1"]; e = (p[0], round(p[1] - g(2), 4)); wire(p, e); label("+5V", e, "r")
p = q["3"]; e = (p[0], round(p[1] + g(2), 4)); wire(p, e); label("GND", e, "r")
r2 = place("R", "R2", "10 kΩ", round(qx - g(4), 4), round(qy + g(8), 4), (0, -g(2)), (0, g(2)))
# R2 dalla base a GND (tiene spento il transistor durante l'avvio)
bnode = (round(qx - g(4), 4), qy)
wire(bnode, (bnode[0], round(qy + g(3), 4)))
wire((bnode[0], round(qy + g(3), 4)), (round(r2["1"][0], 4), round(qy + g(3), 4)))
wire((round(r2["1"][0], 4), round(qy + g(3), 4)), r2["1"])
p = r2["2"]; e = (round(p[0] + g(2), 4), p[1]); wire(p, e); label("GND", e, "r")
items.append(f'(junction (at {bnode[0]} {bnode[1]}) (diameter 0) (color 0 0 0 0) (uuid "{U()}"))')

# Alimentazione con batteria tampone: BT1 -> U2 (carica e 5 V) -> SW4 -> +5V dell'ESP32
text("Batteria tampone (facoltativa)", g(170), g(24), 1.5, True)
bt = place("LiPo", "BT1", "LiPo 102050", g(172), g(40), (g(3), -g(1)), (g(3), g(1)), True)
p = bt["1"]; e = (p[0], round(p[1] - g(2), 4)); wire(p, e); label("BAT+", e, "r")
p = bt["2"]; e = (p[0], round(p[1] + g(2), 4)); wire(p, e); label("BAT-", e, "r")
u2 = place("MOD_CARICA", "U2", "Modulo di carica USB-C (IP5306)", g(205), g(40), (0, -g(7)), (0, g(7)))
for n, net, side in (("1", "BAT+", "l"), ("2", "BAT-", "l"), ("3", "5V_BATT", "r"), ("4", "GND", "r")):
    p = u2[n]; d = -g(2) if side == "l" else g(2)
    e = (round(p[0] + d, 4), p[1]); wire(p, e); label(net, e, side)
sw4 = place("SW_SPST", "SW4", "Interruttore MTS-102", g(205), g(58), (0, -g(3)), (0, g(2)))
p = sw4["1"]; e = (round(p[0] - g(2), 4), p[1]); wire(p, e); label("5V_BATT", e, "l")
p = sw4["2"]; e = (round(p[0] + g(2), 4), p[1]); wire(p, e); label("+5V", e, "r")

# Note e tabella
text("Collegamenti (GPIO = firmware esp32/src/pin.rs)", g(10), g(102), 1.5, True)
rows = [("Funzione", "GPIO", "Pin DevKitC-1", "Destinazione"),
        ("OLED SDA / SCL", "8 / 9", "J1-12 / J1-15", "DS1 SDA / SCL"),
        ("OLED VCC / GND", "-", "J1-1 / J1-22", "DS1 VCC (3,3 V) / GND"),
        ("Tastiera righe R1-R4", "4 - 7", "J1-4 ... J1-7", "J2 pin 1-4 (uscite)"),
        ("Tastiera colonne C1-C4", "15 - 18", "J1-8 ... J1-11", "J2 pin 5-8 (pull-up interni)"),
        ("Pulsante ENTRATA", "10", "J1-16", "SW1, altro capo a GND"),
        ("Pulsante USCITA", "11", "J1-17", "SW2, altro capo a GND"),
        ("Pulsante BADGE", "12", "J1-18", "SW3, altro capo a GND"),
        ("Cicalino", "13", "J1-19", "R1 -> base di Q1"),
        ("Alimentazione cicalino", "-", "J1-21 (5V)", "BZ1 +"),
        ("Console e alimentazione", "43 / 44", "USB «UART»", "PC o alimentatore USB 5 V"),
        ("Batteria tampone", "-", "J1-21 / J1-22", "BT1 -> U2 -> SW4 -> 5V; U2 OUT- a GND")]
for col, cx in enumerate((10, 34, 42, 56)):
    text("\n".join(r[col] for r in rows), g(cx), g(105), 1.27, False)
note = """Note
- Le etichette con lo stesso nome sono lo stesso filo (es. GND, +3V3, KP_R1).
- I pulsanti e le colonne della tastiera usano le resistenze di pull-up interne dell'ESP32: niente resistenze esterne.
- I moduli OLED SSD1306 hanno già le resistenze di pull-up sull'I²C: alimentarlo a 3,3 V, non a 5 V.
- L'ordine dei fili della tastiera (righe 1-4, colonne 5-8) è quello dei modelli comuni: verificarlo col tester.
- I numeri J1-n sono quelli del connettore a sinistra della ESP32-S3-DevKitC-1 (USB in basso): controllare la serigrafia.
- R2 tiene spento il cicalino mentre la scheda si avvia; il cicalino è facoltativo.
- Batteria tampone (facoltativa): la USB-C di U2, sul fianco del contenitore, è la presa di alimentazione; U2 carica BT1 e
  dà 5 V anche senza rete. Con SW4 acceso alimenta l'ESP32 dal pin 5V: prima di programmarlo dalla sua USB spegnere SW4.
- BT1 deve avere il circuito di protezione; rispettare la polarità BAT+/BAT- del modulo."""
text(note, g(10), g(129), 1.27)

out = f'''(kicad_sch (version 20250114) (generator "eeschema") (generator_version "9.0") (uuid "{ROOT}") (paper "A4")
(title_block (title "Terminale presenze - schema elettrico") (date "2026-12-01") (rev "2")
  (company "Presenze Associazione") (comment 1 "ESP32-S3-DevKitC-1, OLED SSD1306, tastiera 4x4, 3 pulsanti, cicalino, batteria tampone")
  (comment 2 "Bartolomeo Santoro aka IZ0BEC - CC0 1.0"))
(lib_symbols
{chr(10).join(syms)}
)
{chr(10).join(items)}
(sheet_instances (path "/" (page "1")))
(embedded_fonts no)
)
'''
open(sys.argv[1], "w").write(out)
