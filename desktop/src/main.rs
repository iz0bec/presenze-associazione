// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Presenze: applicazione desktop per registrare a mano entrate e uscite nel gestionale (operatore al banco, prove della funzione presenze). Le operazioni di rete girano in un thread a parte; la coda si svuota da sola ogni minuto.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Local, NaiveTime, TimeZone};
use eframe::egui::{self, Color32, Key, RichText};
use ga_api::lettore::Postazione;
use ga_api::Esito;

use presenze_desktop::{archivio::Cartella, crea_client, Client};

enum Messaggio {
    Abbinato(Result<String, String>),
    Prova(Result<String, String>),
    Postazioni(Result<Vec<Postazione>, String>),
    Lettura(String, Result<Esito, String>),
    Coda(Result<usize, String>),
}

struct Riga {
    ora: String,
    badge: String,
    esito: Esito,
}

struct App {
    client: Arc<Mutex<Client>>,
    invio: Sender<Messaggio>,
    ricevi: Receiver<Messaggio>,
    occupato: bool,
    // configurazione
    url: String,
    nome: String,
    consenti_http: bool,
    invito: String,
    avviso: String,
    // registrazione
    postazioni: Vec<Postazione>,
    postazione: String,
    badge: String,
    altra_ora: bool,
    ora: String,
    ultimo: Option<(String, bool)>,
    righe: Vec<Riga>,
    in_coda: usize,
    ultimo_svuotamento: Instant,
    mostra_config: bool,
}

impl App {
    fn new() -> Self {
        let (invio, ricevi) = channel();
        let client = crea_client();
        let abbinato = client.abbinato();
        let (url, nome) = (client.config.url.clone(), client.config.nome.clone());
        let in_coda = client.in_coda();
        let app = Self {
            client: Arc::new(Mutex::new(client)),
            invio,
            ricevi,
            occupato: false,
            url,
            nome: if nome.is_empty() {
                "Banco della segreteria".into()
            } else {
                nome
            },
            consenti_http: false,
            invito: String::new(),
            avviso: String::new(),
            postazioni: vec![],
            postazione: String::new(),
            badge: String::new(),
            altra_ora: false,
            ora: Local::now().format("%H:%M").to_string(),
            ultimo: None,
            righe: vec![],
            in_coda,
            ultimo_svuotamento: Instant::now(),
            mostra_config: !abbinato,
        };
        if abbinato {
            app.carica_postazioni();
        }
        app
    }

    fn in_sottofondo(&self, lavoro: impl FnOnce(&mut Client) -> Messaggio + Send + 'static) {
        let client = Arc::clone(&self.client);
        let invio = self.invio.clone();
        std::thread::spawn(move || {
            let mut c = client.lock().unwrap_or_else(|e| e.into_inner());
            let _ = invio.send(lavoro(&mut c));
        });
    }

    fn carica_postazioni(&self) {
        self.in_sottofondo(|c| Messaggio::Postazioni(c.postazioni().map_err(|e| e.0)));
    }

    fn registra(&mut self, verso: &str) {
        let badge = self.badge.trim().to_string();
        if badge.is_empty() || self.occupato {
            return;
        }
        let momento = if self.altra_ora {
            match NaiveTime::parse_from_str(self.ora.trim(), "%H:%M") {
                Ok(t) => Local
                    .from_local_datetime(&Local::now().date_naive().and_time(t))
                    .single()
                    .map(|d| d.timestamp()),
                Err(_) => {
                    self.ultimo = Some(("Ora non valida: scrivere HH:MM".into(), false));
                    return;
                }
            }
        } else {
            None
        };
        let (verso, postazione) = (verso.to_string(), self.postazione.clone());
        self.occupato = true;
        self.badge.clear();
        let mostrato = badge.clone();
        self.in_sottofondo(move |c| {
            let p = if postazione.is_empty() {
                None
            } else {
                Some(postazione.as_str())
            };
            Messaggio::Lettura(mostrato, c.leggi(&badge, &verso, p, momento).map_err(|e| e.0))
        });
    }

    fn ricevi(&mut self) {
        while let Ok(m) = self.ricevi.try_recv() {
            self.occupato = false;
            match m {
                Messaggio::Abbinato(Ok(impronta)) => {
                    self.avviso = format!(
                        "Abbinato. Confronta questa impronta con l'amministratore, che poi attiva il collegamento in Sistema → API:\n\n{impronta}"
                    );
                    self.invito.clear();
                }
                Messaggio::Abbinato(Err(e)) | Messaggio::Prova(Err(e)) => {
                    self.avviso = format!("Errore: {e}")
                }
                Messaggio::Prova(Ok(t)) => {
                    self.avviso = t;
                    self.carica_postazioni();
                }
                Messaggio::Postazioni(Ok(p)) => {
                    if !p.iter().any(|x| x.codice == self.postazione) {
                        self.postazione = p.first().map(|x| x.codice.clone()).unwrap_or_default();
                    }
                    if p.is_empty() {
                        self.ultimo = Some((
                            "Nessuna postazione legata a questo computer: creala in Presenze → Postazioni"
                                .into(),
                            false,
                        ));
                    }
                    self.postazioni = p;
                }
                Messaggio::Postazioni(Err(e)) => {
                    self.ultimo = Some((format!("Postazioni non disponibili: {e}"), false))
                }
                Messaggio::Lettura(badge, r) => {
                    let esito = r.unwrap_or_else(|e| Esito {
                        esito: "errore".into(),
                        messaggio: Some(e),
                        ..Default::default()
                    });
                    self.ultimo = Some((esito.testo(), esito.riuscita()));
                    self.righe.insert(
                        0,
                        Riga {
                            ora: Local::now().format("%H:%M:%S").to_string(),
                            badge,
                            esito,
                        },
                    );
                    self.righe.truncate(200);
                    self.in_coda = self.client.lock().map(|c| c.in_coda()).unwrap_or(self.in_coda);
                }
                Messaggio::Coda(r) => match r {
                    Ok(n) => self.in_coda = n,
                    Err(e) => self.ultimo = Some((format!("Coda non inviata: {e}"), false)),
                },
            }
        }
    }

    fn configurazione(&mut self, ui: &mut egui::Ui) {
        let (inizializzato, abbinato, impronta, gestionale) = {
            let c = self.client.lock().unwrap_or_else(|e| e.into_inner());
            (
                c.inizializzato(),
                c.abbinato(),
                c.config.impronta.clone(),
                c.config.nome_gestionale.clone(),
            )
        };
        ui.heading("Collegamento al gestionale");
        ui.add_space(6.0);
        if abbinato {
            ui.label(format!("Collegato a: {}", gestionale.unwrap_or_default()));
            ui.label(format!("Indirizzo: {}", self.url));
            ui.label(format!("Impronta: {}", impronta.unwrap_or_default()));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Prova il collegamento").clicked() && !self.occupato {
                    self.occupato = true;
                    self.in_sottofondo(|c| {
                        Messaggio::Prova(c.prova().map_err(|e| e.0).map(|v| {
                            format!(
                                "Firma {} · scarto dell'orologio {} s · collegamento {}",
                                v["firma"].as_str().unwrap_or("?"),
                                v["orologio"]["scarto_secondi"],
                                v["controparte"]["stato"].as_str().unwrap_or("?")
                            )
                        }))
                    });
                }
                if ui.button("Vai alla registrazione").clicked() {
                    self.mostra_config = false;
                    self.carica_postazioni();
                }
            });
        } else {
            egui::Grid::new("config")
                .num_columns(2)
                .spacing([12.0, 8.0])
                .show(ui, |ui| {
                    ui.label("Indirizzo del gestionale");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.url)
                            .hint_text("https://gestionale.example.org")
                            .desired_width(380.0),
                    );
                    ui.end_row();
                    ui.label("Nome di questo computer");
                    ui.add(egui::TextEdit::singleline(&mut self.nome).desired_width(380.0));
                    ui.end_row();
                    ui.label("");
                    ui.checkbox(&mut self.consenti_http, "Consenti http:// (solo per prove)");
                    ui.end_row();
                    ui.label("Codice d'invito");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.invito)
                            .hint_text("ga1-… da Sistema → API")
                            .desired_width(380.0),
                    );
                    ui.end_row();
                });
            ui.add_space(6.0);
            if ui
                .add_enabled(!self.occupato, egui::Button::new("Abbina"))
                .clicked()
            {
                let (url, nome, http, invito) = (
                    self.url.clone(),
                    self.nome.clone(),
                    self.consenti_http,
                    self.invito.clone(),
                );
                self.occupato = true;
                self.in_sottofondo(move |c| {
                    let r = (|| {
                        if !inizializzato || c.config.url != url.trim().trim_end_matches('/') {
                            c.inizializza(&url, &nome, http)?;
                        }
                        c.abbina(&invito)
                    })();
                    Messaggio::Abbinato(r.map_err(|e| e.0))
                });
            }
            ui.label(RichText::new("L'amministratore crea l'invito in Sistema → API (tipo «Integrazione esterna», ambito «Presenze: invio delle letture dei badge»), poi confronta l'impronta e attiva il collegamento; infine crea la postazione in Presenze → Postazioni.").small());
        }
        if !self.avviso.is_empty() {
            ui.add_space(10.0);
            ui.label(RichText::new(&self.avviso).monospace());
        }
        ui.add_space(20.0);
        ui.collapsing("Ricomincia da capo", |ui| {
            ui.label("Cancella chiavi e collegamento di questo computer (le letture in coda vanno perse). Poi l'amministratore revoca il vecchio collegamento.");
            if ui.button("Cancella il collegamento").clicked() {
                let _ = Cartella::predefinita().azzera();
                *self.client.lock().unwrap_or_else(|e| e.into_inner()) = crea_client();
                self.avviso = "Collegamento cancellato.".into();
                self.postazioni.clear();
            }
        });
    }

    fn registrazione(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Postazione:");
            egui::ComboBox::from_id_salt("postazione")
                .selected_text(
                    self.postazioni
                        .iter()
                        .find(|p| p.codice == self.postazione)
                        .map(|p| p.nome.clone())
                        .unwrap_or_else(|| "—".into()),
                )
                .show_ui(ui, |ui| {
                    for p in &self.postazioni {
                        ui.selectable_value(
                            &mut self.postazione,
                            p.codice.clone(),
                            format!("{} ({})", p.nome, p.modo),
                        );
                    }
                });
            if ui
                .small_button("⟳")
                .on_hover_text("Ricarica le postazioni")
                .clicked()
            {
                self.carica_postazioni();
            }
            ui.separator();
            ui.label(format!("In coda: {}", self.in_coda));
            if self.in_coda > 0 && ui.button("Invia ora").clicked() {
                self.in_sottofondo(|c| Messaggio::Coda(c.invia().map(|_| c.in_coda()).map_err(|e| e.0)));
            }
        });
        ui.add_space(14.0);
        ui.label(RichText::new("Numero del badge o della tessera").size(18.0));
        let campo = ui.add(
            egui::TextEdit::singleline(&mut self.badge)
                .font(egui::TextStyle::Heading)
                .desired_width(f32::INFINITY)
                .hint_text("avvicina il badge al lettore o scrivi il numero"),
        );
        if !self.occupato && !campo.has_focus() && !self.altra_ora {
            campo.request_focus();
        }
        ui.add_space(10.0);
        let dim = egui::vec2(220.0, 64.0);
        ui.horizontal(|ui| {
            let entrata = ui.add_sized(
                dim,
                egui::Button::new(RichText::new("ENTRATA  (F1)").size(22.0).color(Color32::WHITE))
                    .fill(Color32::from_rgb(28, 120, 60)),
            );
            let uscita = ui.add_sized(
                dim,
                egui::Button::new(RichText::new("USCITA  (F2)").size(22.0).color(Color32::WHITE))
                    .fill(Color32::from_rgb(170, 50, 40)),
            );
            let auto = ui.add_sized(
                dim,
                egui::Button::new(RichText::new("AUTOMATICO  (Invio)").size(18.0)),
            );
            let (f1, f2, invio) = ui.input(|i| {
                (
                    i.key_pressed(Key::F1),
                    i.key_pressed(Key::F2),
                    i.key_pressed(Key::Enter),
                )
            });
            if entrata.clicked() || f1 {
                self.registra("entrata");
            } else if uscita.clicked() || f2 {
                self.registra("uscita");
            } else if auto.clicked() || invio {
                self.registra("automatico");
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.altra_ora, "Ora diversa da adesso (di oggi):");
            ui.add_enabled(
                self.altra_ora,
                egui::TextEdit::singleline(&mut self.ora).desired_width(60.0),
            );
        });
        ui.add_space(12.0);
        if let Some((testo, bene)) = &self.ultimo {
            let colore = if *bene {
                Color32::from_rgb(28, 120, 60)
            } else {
                Color32::from_rgb(190, 60, 40)
            };
            ui.label(RichText::new(testo).size(24.0).color(colore).strong());
        }
        if self.occupato {
            ui.spinner();
        }
        ui.add_space(12.0);
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("righe")
                .striped(true)
                .num_columns(4)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    ui.strong("Ora");
                    ui.strong("Badge");
                    ui.strong("Esito");
                    ui.strong("Messaggio");
                    ui.end_row();
                    for r in &self.righe {
                        ui.label(&r.ora);
                        ui.monospace(&r.badge);
                        ui.label(r.esito.esito.replace('_', " "));
                        ui.label(r.esito.testo());
                        ui.end_row();
                    }
                });
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ricevi();
        if self.in_coda > 0 && !self.occupato && self.ultimo_svuotamento.elapsed() > Duration::from_secs(60) {
            self.ultimo_svuotamento = Instant::now();
            self.in_sottofondo(|c| Messaggio::Coda(c.invia().map(|_| c.in_coda()).map_err(|e| e.0)));
        }
        egui::Panel::top("barra").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Presenze");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .selectable_label(self.mostra_config, "⚙ Collegamento")
                        .clicked()
                    {
                        self.mostra_config = !self.mostra_config;
                    }
                });
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            if self.mostra_config {
                self.configurazione(ui);
            } else {
                self.registrazione(ui);
            }
        });
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

fn main() -> eframe::Result<()> {
    let opzioni = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 620.0])
            .with_title("Presenze"),
        ..Default::default()
    };
    eframe::run_native("Presenze", opzioni, Box::new(|_cc| Ok(Box::new(App::new()))))
}
