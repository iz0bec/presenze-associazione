// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: presenze-riga: le stesse operazioni dell'applicazione desktop da riga di comando (abbinamento, prova, postazioni, letture, coda), per script, diagnosi e prove.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use presenze_desktop::crea_client;

const USO: &str = "Uso: presenze-riga <comando>
  inizializza <url> <nome> [--consenti-http]
  abbina <invito>
  prova | postazioni | stato | invia
  leggi <badge> [entrata|uscita|automatico] [postazione]
Stato in PRESENZE_CARTELLA (o nella cartella dei dati dell'utente); CA in più in PRESENZE_CA.";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut c = crea_client();
    let arg = |i: usize| a.get(i).map(String::as_str).unwrap_or("");
    let esito = match arg(0) {
        "inizializza" => c
            .inizializza(arg(1), arg(2), a.iter().any(|x| x == "--consenti-http"))
            .map(|_| "Chiavi create.".to_string()),
        "abbina" => c
            .abbina(arg(1))
            .map(|i| format!("Abbinato. Impronta da confrontare:\n  {i}")),
        "prova" => c.prova().map(|v| v.to_string()),
        "postazioni" => c.postazioni().map(|l| {
            l.iter()
                .map(|p| format!("{}: {} ({})", p.codice, p.nome, p.modo))
                .collect::<Vec<_>>()
                .join("\n")
        }),
        "invia" => c
            .invia()
            .map(|e| format!("Inviate {} letture; in coda {}.", e.len(), c.in_coda())),
        "stato" => Ok(format!(
            "Gestionale: {} ({})\nImpronta: {}\nIn coda: {}",
            c.config.url,
            c.config.nome_gestionale.clone().unwrap_or("non abbinato".into()),
            c.config.impronta.clone().unwrap_or("-".into()),
            c.in_coda()
        )),
        "leggi" => {
            let verso = if arg(2).is_empty() { "automatico" } else { arg(2) };
            c.leggi(arg(1), verso, Some(arg(3)), None)
                .map(|e| format!("[{}] {}", e.esito, e.testo()))
        }
        _ => {
            println!("{USO}");
            return;
        }
    };
    match esito {
        Ok(t) => println!("{t}"),
        Err(e) => {
            eprintln!("Errore: {e}");
            std::process::exit(1);
        }
    }
}
