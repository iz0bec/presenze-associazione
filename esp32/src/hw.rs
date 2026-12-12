// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Hardware del terminale: display OLED SSD1306 (I2C), scansione della tastiera a matrice 4x4 con antirimbalzo, pulsanti rapidi, cicalino.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::time::Duration;

use embedded_graphics::image::{Image, ImageRaw};
use embedded_graphics::mono_font::{ascii::{FONT_10X20, FONT_6X10}, MonoTextStyle};
use embedded_graphics::text::Alignment;
use presenze_dispositivo::salvaschermo::Scena;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};
use esp_idf_svc::hal::gpio::{AnyIOPin, Input, Output, PinDriver, Pull};

pub type Pin = AnyIOPin<'static>;
use esp_idf_svc::hal::i2c::I2cDriver;
use presenze_dispositivo::tastiera::{Tasto, MAPPA};
use presenze_dispositivo::Pulsante;
use ssd1306::mode::BufferedGraphicsMode;
use ssd1306::prelude::*;
use ssd1306::{I2CDisplayInterface, Ssd1306};

pub type Oled = Ssd1306<I2CInterface<I2cDriver<'static>>, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>;

/// Il display e se risponde: senza display il terminale funziona lo stesso (console USB) e
/// riprova ogni tanto, così l'OLED si può collegare anche dopo.
pub struct Schermo {
    pub oled: Oled,
    pub attivo: bool,
    avvisato: bool,
}

pub fn display(i2c: I2cDriver<'static>) -> Schermo {
    let oled = Ssd1306::new(I2CDisplayInterface::new(i2c), DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    let mut s = Schermo { oled, attivo: false, avvisato: false };
    s.avvia();
    s
}

impl Schermo {
    /// Prova ad accendere il display; restituisce se risponde.
    pub fn avvia(&mut self) -> bool {
        // l'avviso una volta sola: poi si riprova in silenzio
        self.attivo = match self.oled.init() {
            Ok(()) => true,
            Err(e) => {
                if !self.avvisato {
                    log::warn!("display non trovato ({e:?}): controllare SDA 8, SCL 9, 3V3 e GND");
                    self.avvisato = true;
                }
                false
            }
        };
        self.attivo
    }
}

/// Disegna le 6 righe (21 caratteri ciascuna); la prima in negativo (titolo).
pub fn disegna(s: &mut Schermo, righe: &[String; 6]) {
    if !s.attivo {
        return;
    }
    let d = &mut s.oled;
    d.clear_buffer();
    let normale = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let titolo = MonoTextStyle::new(&FONT_6X10, BinaryColor::Off);
    let _ = embedded_graphics::primitives::Rectangle::new(Point::new(0, 0), Size::new(128, 11))
        .into_styled(embedded_graphics::primitives::PrimitiveStyle::with_fill(BinaryColor::On))
        .draw(d);
    for (i, r) in righe.iter().enumerate() {
        let stile = if i == 0 { titolo } else { normale };
        let _ = Text::with_baseline(r, Point::new(1, 1 + i as i32 * 10 + if i > 0 { 2 } else { 0 }), stile, Baseline::Top).draw(d);
    }
    if d.flush().is_err() {
        log::warn!("display non più raggiungibile: riprovo in silenzio");
        s.attivo = false;
        s.avvisato = true;
    }
}

/// Il salvaschermo: orologio grande con data e stato, logo, oppure il nome che scorre; tutto
/// spostato di (dx, dy) pixel contro il «bruciato».
#[allow(clippy::too_many_arguments)]
pub fn disegna_salvaschermo(
    s: &mut Schermo,
    scena: Scena,
    (dx, dy): (i32, i32),
    ora: &str,
    data: &str,
    nome: &str,
    rete: bool,
    in_coda: usize,
) {
    if !s.attivo {
        return;
    }
    let d = &mut s.oled;
    d.clear_buffer();
    let grande = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
    let piccolo = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    match scena {
        Scena::Orologio => {
            let ora = if ora.is_empty() { "--:--" } else { ora };
            let _ = Text::with_alignment(ora, Point::new(64 + dx, 22 + dy), grande, Alignment::Center).draw(d);
            let _ = Text::with_alignment(data, Point::new(64 + dx, 40 + dy), piccolo, Alignment::Center).draw(d);
            let stato = match (rete, in_coda) {
                (false, 0) => "senza rete".to_string(),
                (false, n) => format!("senza rete - coda {n}"),
                (true, 0) => String::new(),
                (true, n) => format!("coda {n}"),
            };
            let _ = Text::with_alignment(&stato, Point::new(64 + dx, 56 + dy), piccolo, Alignment::Center).draw(d);
        }
        Scena::Logo => {
            let raw = ImageRaw::<BinaryColor>::new(&crate::logo::DATI, crate::logo::LARGHEZZA);
            let x = (128 - crate::logo::LARGHEZZA as i32) / 2 + dx;
            let y = (64 - crate::logo::ALTEZZA as i32) / 2 + dy;
            let _ = Image::new(&raw, Point::new(x, y)).draw(d);
        }
        Scena::Nome { x } => {
            let _ = Text::with_baseline(nome, Point::new(x, 22 + dy), grande, Baseline::Top).draw(d);
        }
    }
    if d.flush().is_err() {
        log::warn!("display non più raggiungibile: riprovo in silenzio");
        s.attivo = false;
    }
}

pub struct Tastiera {
    pub righe: Vec<PinDriver<'static, Output>>,
    pub colonne: Vec<PinDriver<'static, Input>>,
    premuto: Option<Tasto>,
}

impl Tastiera {
    pub fn nuova(righe: [Pin; 4], colonne: [Pin; 4]) -> anyhow::Result<Self> {
        let mut r = Vec::new();
        for p in righe {
            let mut d = PinDriver::output(p)?;
            d.set_high()?;
            r.push(d);
        }
        let mut c = Vec::new();
        for p in colonne {
            c.push(PinDriver::input(p, Pull::Up)?);
        }
        Ok(Self { righe: r, colonne: c, premuto: None })
    }

    fn leggi(&mut self) -> Option<Tasto> {
        let mut trovato = None;
        for (i, riga) in self.righe.iter_mut().enumerate() {
            let _ = riga.set_low();
            std::thread::sleep(Duration::from_micros(30));
            for (j, col) in self.colonne.iter().enumerate() {
                if col.is_low() {
                    trovato = Some(MAPPA[i][j]);
                }
            }
            let _ = riga.set_high();
        }
        trovato
    }

    /// Un tasto alla pressione (non mentre resta premuto); la lettura ripetuta fa da antirimbalzo.
    pub fn scansiona(&mut self) -> Option<Tasto> {
        let primo = self.leggi();
        std::thread::sleep(Duration::from_millis(5));
        let attuale = if self.leggi() == primo { primo } else { self.premuto };
        let nuovo = match (attuale, self.premuto) {
            (Some(t), None) => Some(t),
            _ => None,
        };
        self.premuto = attuale;
        nuovo
    }
}

pub struct Pulsanti {
    pin: Vec<(Pulsante, PinDriver<'static, Input>, bool)>,
}

impl Pulsanti {
    pub fn nuovi(entrata: Pin, uscita: Pin, badge: Pin) -> anyhow::Result<Self> {
        let mut pin = Vec::new();
        for (p, g) in [(Pulsante::Entrata, entrata), (Pulsante::Uscita, uscita), (Pulsante::Badge, badge)] {
            pin.push((p, PinDriver::input(g, Pull::Up)?, false));
        }
        Ok(Self { pin })
    }

    pub fn scansiona(&mut self) -> Option<Pulsante> {
        let mut nuovo = None;
        for (p, d, prima) in self.pin.iter_mut() {
            let ora = d.is_low();
            if ora && !*prima {
                nuovo = Some(*p);
            }
            *prima = ora;
        }
        nuovo
    }
}

pub struct Cicalino {
    pub pin: Option<PinDriver<'static, Output>>,
}

impl Cicalino {
    /// Un bip lungo se va bene, tre brevi se no.
    pub fn suona(&mut self, ok: bool) {
        let Some(p) = self.pin.as_mut() else { return };
        let (volte, durata) = if ok { (1, 120) } else { (3, 70) };
        for _ in 0..volte {
            let _ = p.set_high();
            std::thread::sleep(Duration::from_millis(durata));
            let _ = p.set_low();
            std::thread::sleep(Duration::from_millis(60));
        }
    }
}
