// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Terminale di presenze ESP32-S3: display, tastiera e pulsanti; letture inviate al gestionale con l'API v1 (firmate e cifrate) e coda nella NVS quando manca la rete; configurazione dalla console seriale.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

mod archivio;
mod console;
mod hw;
mod logo;
mod pin;
mod rete;

use std::time::{Duration, Instant};

use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::gpio::{AnyIOPin, PinDriver};
use esp_idf_svc::hal::i2c::{I2cConfig, I2cDriver};
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::hal::units::Hertz;
use esp_idf_svc::hal::uart::{config::Config as UartConfig, UartDriver};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use ga_api::Lettore;
use log::{info, warn};
use presenze_dispositivo::salvaschermo::{minuti_da, Salvaschermo};
use presenze_dispositivo::stato::Stato;
use presenze_dispositivo::{Azione, Evento, Macchina, Riposo};

use archivio::Nvs;
use rete::{Https, Wifi};

type Client = Lettore<Https, Nvs>;

fn client(nvs: Nvs) -> Client {
    let ca = nvs.testo("ca_pem");
    Lettore::nuovo(Https::nuovo(ca), nvs)
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    let p = Peripherals::take()?;
    let eventi = EspSystemEventLoop::take()?;
    let partizione = EspDefaultNvsPartition::take()?;

    // PIN: display I2C (SDA 8, SCL 9)
    let i2c = I2cDriver::new(p.i2c0, p.pins.gpio8, p.pins.gpio9, &I2cConfig::new().baudrate(Hertz(400_000)))?;
    let mut oled = hw::display(i2c);
    // PIN: tastiera, righe 4-7 e colonne 15-18
    let mut tastiera = hw::Tastiera::nuova(
        [p.pins.gpio4.degrade_input_output(), p.pins.gpio5.degrade_input_output(), p.pins.gpio6.degrade_input_output(), p.pins.gpio7.degrade_input_output()],
        [p.pins.gpio15.degrade_input_output(), p.pins.gpio16.degrade_input_output(), p.pins.gpio17.degrade_input_output(), p.pins.gpio18.degrade_input_output()],
    )?;
    // PIN: pulsanti ENTRATA 10, USCITA 11, BADGE 12; cicalino 13
    let mut pulsanti = hw::Pulsanti::nuovi(p.pins.gpio10.degrade_input_output(), p.pins.gpio11.degrade_input_output(), p.pins.gpio12.degrade_input_output())?;
    let mut cicalino = hw::Cicalino { pin: PinDriver::output(p.pins.gpio13.degrade_input_output()).ok() };
    // PIN: console UART0 (TX 43, RX 44)
    let uart = UartDriver::new(
        p.uart0,
        p.pins.gpio43,
        p.pins.gpio44,
        Option::<AnyIOPin>::None,
        Option::<AnyIOPin>::None,
        &UartConfig::default().baudrate(Hertz(115_200)),
    )?;

    let mut macchina = Macchina::default();
    let mut info_riposo = Riposo { avviso: Some("Avvio...".into()), ..Default::default() };
    hw::disegna(&mut oled, &macchina.schermo(&info_riposo));

    let mut c = client(Nvs::nuova(partizione.clone())?);
    let mut wifi = Wifi::nuovo(p.modem, eventi, partizione.clone())?;
    let mut _sntp = None;
    let mut prova_wifi = Instant::now() - Duration::from_secs(60);
    let mut ultimo_invio = Instant::now();
    let mut riga = console::Riga::default();
    let mut in_ca: Option<String> = None;
    let avvio = Instant::now();
    let mut ss = Salvaschermo::nuovo(minuti_da(c.archivio.testo("salvaschermo").as_deref()), 0);
    let mut nome_breve = nome_salvaschermo(&c);
    println!("\nTerminale di presenze. Scrivi «aiuto» per i comandi.");
    if !oled.attivo {
        println!("Display non trovato: il terminale funziona lo stesso dalla console; controllare SDA 8, SCL 9, 3V3 e GND.");
    }
    let mut prova_display = Instant::now();

    loop {
        let adesso = avvio.elapsed().as_millis() as u64;

        // display collegato dopo l'avvio (o staccato e riattaccato)
        if !oled.attivo && prova_display.elapsed() > Duration::from_secs(10) {
            prova_display = Instant::now();
            if oled.avvia() {
                info!("display trovato");
            }
        }

        // rete: Wi-Fi e ora
        if !wifi.collegato() && prova_wifi.elapsed() > Duration::from_secs(30) {
            prova_wifi = Instant::now();
            if let (Some(ssid), pass) = (c.archivio.testo("wifi_ssid"), c.archivio.testo("wifi_pass").unwrap_or_default()) {
                match wifi.collega(&ssid, &pass) {
                    Ok(()) => {
                        info!("Wi-Fi collegato");
                        _sntp = rete::sincronizza_ora().ok();
                    }
                    Err(e) => warn!("Wi-Fi: {e}"),
                }
            }
        }
        info_riposo.rete = wifi.collegato();
        info_riposo.ora = rete::ora_locale();
        info_riposo.postazione = c.archivio.testo("postazione").unwrap_or_default();
        info_riposo.avviso = if c.archivio.testo("wifi_ssid").is_none() || !c.abbinato() {
            Some("Da configurare (USB)".into())
        } else if !info_riposo.rete {
            None
        } else if info_riposo.ora.is_empty() {
            Some("Attendo l'ora...".into())
        } else {
            None
        };

        // ingressi
        // con il salvaschermo acceso il primo tasto lo spegne soltanto
        let mut ev = vec![Evento::Tick];
        if let Some(t) = tastiera.scansiona() {
            if !ss.attivita(adesso) {
                ev.push(Evento::Tasto(t));
            }
        }
        if let Some(b) = pulsanti.scansiona() {
            if !ss.attivita(adesso) {
                ev.push(Evento::Pulsante(b));
            }
        }
        for e in ev {
            match macchina.evento(e, adesso) {
                Azione::Invia { badge, verso } => {
                    hw::disegna(&mut oled, &macchina.schermo(&info_riposo));
                    let postazione = c.archivio.testo("postazione");
                    let (testo, ok) = if !c.abbinato() {
                        ("Terminale non configurato: collega la USB".to_string(), false)
                    } else {
                        match c.leggi(&badge, verso.api(), postazione.as_deref(), None) {
                            Ok(esito) => (esito.testo(), esito.riuscita() || esito.esito == "in_coda"),
                            Err(e) => (e.0, false),
                        }
                    };
                    info_riposo.in_coda = c.in_coda();
                    macchina.evento(Evento::Esito { testo, ok }, avvio.elapsed().as_millis() as u64);
                    cicalino.suona(ok);
                }
                Azione::Bip { ok } => cicalino.suona(ok),
                Azione::Nessuna => {}
            }
        }

        // coda: ogni minuto, se c'è rete
        if wifi.collegato() && c.abbinato() && ultimo_invio.elapsed() > Duration::from_secs(60) {
            ultimo_invio = Instant::now();
            if c.in_coda() > 0 {
                if let Err(e) = c.invia() {
                    warn!("Coda: {e}");
                }
                info_riposo.in_coda = c.in_coda();
            }
        }

        // console
        let mut buf = [0u8; 64];
        if let Ok(n) = uart.read(&mut buf, 0) {
            for &b in &buf[..n] {
                // eco di quel che si scrive (la console non lo mostra da sé)
                let uno = [b];
                let eco: &[u8] = match b {
                    b'\r' | b'\n' => b"\r\n",
                    8 | 127 => b"\x08 \x08",
                    x if x.is_ascii() && !x.is_ascii_control() => &uno,
                    _ => &[],
                };
                let _ = uart.write(eco);
                if let Some(l) = riga.aggiungi(b) {
                    if let Some(pem) = in_ca.as_mut() {
                        if l.trim().is_empty() {
                            let pem = in_ca.take().unwrap_or_default();
                            let _ = c.archivio.imposta("ca_pem", &pem);
                            println!("Certificato salvato: riavvia per usarlo.");
                        } else {
                            pem.push_str(l.trim());
                            pem.push('\n');
                        }
                        continue;
                    }
                    comando(&l, &mut c, &mut wifi, &mut in_ca);
                    ss.minuti = minuti_da(c.archivio.testo("salvaschermo").as_deref());
                    nome_breve = nome_salvaschermo(&c);
                }
            }
        }

        ss.tick(adesso, matches!(macchina.stato, Stato::Riposo));
        if ss.attivo() {
            let nome = presenze_dispositivo::schermo::ascii(&nome_breve);
            hw::disegna_salvaschermo(
                &mut oled,
                ss.scena(adesso, nome.chars().count()),
                ss.spostamento(adesso),
                &info_riposo.ora,
                &rete::data_locale(),
                &nome,
                info_riposo.rete,
                info_riposo.in_coda,
            );
        } else {
            hw::disegna(&mut oled, &macchina.schermo(&info_riposo));
        }
        std::thread::sleep(Duration::from_millis(15));
    }
}

/// Il nome che scorre nel salvaschermo: quello breve impostato dalla console, altrimenti quello
/// del gestionale.
fn nome_salvaschermo(c: &Client) -> String {
    c.archivio
        .testo("nome_breve")
        .filter(|n| !n.trim().is_empty())
        .or_else(|| c.config.nome_gestionale.clone())
        .unwrap_or_default()
}

fn comando(riga: &str, c: &mut Client, wifi: &mut Wifi, in_ca: &mut Option<String>) {
    let (cmd, resto) = console::dividi(riga);
    let r: Result<String, String> = match cmd.as_str() {
        "" => return,
        "aiuto" | "help" | "?" => Ok(console::AIUTO.into()),
        "wifi" => {
            let (ssid, pass) = resto.split_once(' ').unwrap_or((&resto, ""));
            let _ = c.archivio.imposta("wifi_ssid", ssid);
            let _ = c.archivio.imposta("wifi_pass", pass);
            wifi.collega(ssid, pass).map(|_| "Wi-Fi collegato.".into()).map_err(|e| e.to_string())
        }
        "gestionale" => {
            let (url, http) = resto.split_once(' ').map(|(u, h)| (u, h == "http")).unwrap_or((&resto, false));
            let nome = if c.config.nome.is_empty() { "Terminale presenze".to_string() } else { c.config.nome.clone() };
            c.inizializza(url, &nome, http).map(|_| "Chiavi create. Ora: abbina <invito>".into()).map_err(|e| e.0)
        }
        "nome" => {
            c.config.nome = resto.clone();
            Ok(format!("Nome: {resto} (vale per il prossimo abbinamento)"))
        }
        "ca" => {
            *in_ca = Some(String::new());
            Ok("Incolla il certificato PEM e lascia una riga vuota.".into())
        }
        "abbina" => c
            .abbina(&resto)
            .map(|i| format!("Abbinato. Impronta da confrontare con l'amministratore:\n  {i}"))
            .map_err(|e| e.0),
        "prova" => c.prova().map(|v| v.to_string()).map_err(|e| e.0),
        "postazioni" => c
            .postazioni()
            .map(|l| l.iter().map(|p| format!("{}: {} ({})", p.codice, p.nome, p.modo)).collect::<Vec<_>>().join("\n"))
            .map_err(|e| e.0),
        "postazione" => c.archivio.imposta("postazione", &resto).map(|_| format!("Postazione: {resto}")).map_err(|e| e.0),
        "salvaschermo" => match resto.trim().parse::<u32>() {
            Ok(m) => c
                .archivio
                .imposta("salvaschermo", &m.to_string())
                .map(|_| if m == 0 { "Salvaschermo disattivato".to_string() } else { format!("Salvaschermo dopo {m} minuti") })
                .map_err(|e| e.0),
            Err(_) => Err("Scrivere i minuti, per esempio «salvaschermo 2» (0 = mai)".into()),
        },
        "nome_breve" => c
            .archivio
            .imposta("nome_breve", resto.trim())
            .map(|_| if resto.trim().is_empty() { "Nome breve tolto: scorre il nome del gestionale".to_string() } else { format!("Nome breve: {}", resto.trim()) })
            .map_err(|e| e.0),
        "invia" => c.invia().map(|e| format!("Inviate {} letture; in coda {}.", e.len(), c.in_coda())).map_err(|e| e.0),
        "stato" => Ok(format!(
            "Wi-Fi: {}\nGestionale: {} ({})\nImpronta: {}\nPostazione: {}\nIn coda: {}\nOra: {}\nSalvaschermo: {}\nNome breve: {}",
            if wifi.collegato() { "collegato" } else { "non collegato" },
            c.config.url,
            c.config.nome_gestionale.clone().unwrap_or("non abbinato".into()),
            c.config.impronta.clone().unwrap_or("-".into()),
            c.archivio.testo("postazione").unwrap_or("-".into()),
            c.in_coda(),
            rete::ora_locale(),
            match minuti_da(c.archivio.testo("salvaschermo").as_deref()) {
                0 => "disattivato".to_string(),
                m => format!("dopo {m} minuti"),
            },
            c.archivio.testo("nome_breve").filter(|n| !n.is_empty()).unwrap_or("- (scorre il nome del gestionale)".into())
        )),
        "cancella" => {
            c.archivio.cancella_tutto();
            println!("Cancellato. Riavvio...");
            unsafe { esp_idf_svc::sys::esp_restart() };
        }
        "riavvia" => unsafe { esp_idf_svc::sys::esp_restart() },
        _ => Err(format!("Comando sconosciuto: {cmd}. Scrivi «aiuto».")),
    };
    match r {
        Ok(t) => println!("{t}"),
        Err(e) => println!("Errore: {e}"),
    }
}
