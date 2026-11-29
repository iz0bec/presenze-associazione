// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Test di compatibilità con il gestionale: firma, verifica della risposta, cifratura e impronta riprodotte sui vettori generati dall'implementazione di riferimento in Python.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use ga_api::chiavi::{self, Chiavi};
use ga_api::firma::{self, Messaggio};
use ga_api::jwe;
use serde_json::Value;

fn vettori() -> Value {
    serde_json::from_str(include_str!("vettori/vettori.json")).unwrap()
}

fn seme(v: &Value, n: &str) -> [u8; 32] {
    v[n].as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap() as u8)
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn lettore(v: &Value) -> Chiavi {
    Chiavi::da_semi(seme(v, "seed_firma_lettore"), seme(v, "seed_cifratura_lettore"))
}

fn richiesta(v: &Value) -> Messaggio {
    let r = &v["richiesta"];
    let mut m = Messaggio {
        metodo: "POST".into(),
        percorso: r["percorso"].as_str().unwrap().into(),
        ..Default::default()
    };
    m.intestazioni.insert(
        "destinatario-istanza".into(),
        r["destinatario"].as_str().unwrap().into(),
    );
    m.intestazioni.insert(
        "content-digest".into(),
        r["content_digest"].as_str().unwrap().into(),
    );
    m
}

#[test]
fn jwks_e_impronta_uguali_al_gestionale() {
    let v = vettori();
    assert_eq!(lettore(&v).jwks(), v["jwks_lettore"]);
    let g = Chiavi::da_semi(
        seme(&v, "seed_firma_gestionale"),
        seme(&v, "seed_cifratura_gestionale"),
    );
    assert_eq!(g.jwks(), v["jwks_gestionale"]);
    assert_eq!(
        chiavi::impronta_abbinamento(&v["jwks_lettore"], &v["jwks_gestionale"]),
        v["impronta"]
    );
}

#[test]
fn firma_della_richiesta_identica() {
    let v = vettori();
    let r = &v["richiesta"];
    assert_eq!(
        firma::content_digest(r["corpo"].as_str().unwrap().as_bytes()),
        r["content_digest"]
    );
    let m = richiesta(&v);
    let k = lettore(&v);
    let param = firma::parametri_firma(
        &k.kid_firma(),
        r["created"].as_i64().unwrap(),
        r["nonce"].as_str().unwrap(),
    );
    let comp = firma::componenti_richiesta(true);
    let base = firma::base_firma(&m, &comp, &param).unwrap();
    assert_eq!(String::from_utf8(base).unwrap(), r["base"].as_str().unwrap());
    let (ingresso, valore) = firma::firma(&m, &comp, &param, &k.firma).unwrap();
    assert_eq!(ingresso, r["signature_input"].as_str().unwrap());
    assert_eq!(valore, r["signature"].as_str().unwrap()); // Ed25519 è deterministica
}

#[test]
fn verifica_della_risposta_del_gestionale() {
    let v = vettori();
    let r = &v["risposta"];
    let mut req = richiesta(&v);
    req.intestazioni.insert(
        "signature-input".into(),
        v["richiesta"]["signature_input"].as_str().unwrap().into(),
    );
    req.intestazioni.insert(
        "signature".into(),
        v["richiesta"]["signature"].as_str().unwrap().into(),
    );
    let mut risp = Messaggio {
        stato: Some(201),
        richiesta: Some(Box::new(req.clone())),
        ..Default::default()
    };
    for (k, n) in [
        ("content-digest", "content_digest"),
        ("signature-input", "signature_input"),
        ("signature", "signature"),
    ] {
        risp.intestazioni.insert(k.into(), r[n].as_str().unwrap().into());
    }
    assert!(firma::verifica_digest(
        &risp.intestazioni["content-digest"],
        r["corpo"].as_str().unwrap().as_bytes()
    ));
    let jwks = &v["jwks_gestionale"];
    let adesso = r["adesso"].as_i64().unwrap();
    firma::verifica_risposta(&risp, |kid| chiavi::chiave_firma_in(jwks, kid), adesso).unwrap();
    // alterata: stato diverso o legata a un'altra richiesta
    let mut alterata = risp.clone();
    alterata.stato = Some(200);
    assert!(firma::verifica_risposta(&alterata, |kid| chiavi::chiave_firma_in(jwks, kid), adesso).is_err());
    let mut altra = risp.clone();
    altra.richiesta.as_mut().unwrap().percorso = "/altro".into();
    altra
        .richiesta
        .as_mut()
        .unwrap()
        .intestazioni
        .insert("signature".into(), "ga=:AAAA:".into());
    assert!(firma::verifica_risposta(&altra, |kid| chiavi::chiave_firma_in(jwks, kid), adesso).is_err());
    // orologio sbagliato
    assert!(
        firma::verifica_risposta(&risp, |kid| chiavi::chiave_firma_in(jwks, kid), adesso + 1000).is_err()
    );
}

#[test]
fn decifra_il_jwe_del_gestionale_e_cifra_per_lui() {
    let v = vettori();
    let k = lettore(&v);
    let chiaro = jwe::decifra(
        v["jwe_per_lettore"].as_str().unwrap(),
        &k.cifratura,
        &k.kid_cifratura(),
    )
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&chiaro).unwrap(),
        v["jwe_contenuto"]
    );
    // andata e ritorno con le chiavi del gestionale
    let g = Chiavi::da_semi(
        seme(&v, "seed_firma_gestionale"),
        seme(&v, "seed_cifratura_gestionale"),
    );
    let testo = jwe::cifra(b"{\"a\":1}", &v["jwks_gestionale"]["keys"][1]).unwrap();
    assert_eq!(
        jwe::decifra(&testo, &g.cifratura, &g.kid_cifratura()).unwrap(),
        b"{\"a\":1}"
    );
    assert!(jwe::decifra(&testo, &k.cifratura, &g.kid_cifratura()).is_err()); // chiave sbagliata
}

/// Stampa un JWE cifrato in Rust per la chiave del gestionale dei vettori: lo decifra il
/// codice Python del gestionale (`cargo test -- --ignored --nocapture jwe_per_python`).
#[test]
#[ignore]
fn jwe_per_python() {
    let v = vettori();
    println!(
        "JWE={}",
        jwe::cifra(
            "{\"verso\":\"entrata\",\"nota\":\"àè\"}".as_bytes(),
            &v["jwks_gestionale"]["keys"][1]
        )
        .unwrap()
    );
}
