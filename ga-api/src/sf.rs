// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Campi strutturati HTTP (RFC 8941): lettura dei dizionari e scrittura di elementi, parametri e liste interne, quanto serve a Signature-Input, Signature e Content-Digest.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use base64::{engine::general_purpose::STANDARD, Engine};

/// Un elemento (o una lista interna) con i suoi parametri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Valore {
    Intero(i64),
    Stringa(String),
    Token(String),
    Byte(Vec<u8>),
    Booleano(bool),
    Lista(Vec<(Valore, Parametri)>),
}

pub type Parametri = Vec<(String, Valore)>;

/// Membri di un dizionario: nome -> (valore, parametri), nell'ordine del testo.
pub type Dizionario = Vec<(String, (Valore, Parametri))>;

pub fn scrivi_elemento(v: &Valore) -> String {
    match v {
        Valore::Intero(n) => n.to_string(),
        Valore::Stringa(s) => format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
        Valore::Token(t) => t.clone(),
        Valore::Byte(b) => format!(":{}:", STANDARD.encode(b)),
        Valore::Booleano(b) => {
            if *b {
                "?1".into()
            } else {
                "?0".into()
            }
        }
        Valore::Lista(l) => scrivi_lista_interna(l, &[]),
    }
}

pub fn scrivi_parametri(p: &[(String, Valore)]) -> String {
    p.iter()
        .map(|(n, v)| match v {
            Valore::Booleano(true) => format!(";{n}"),
            _ => format!(";{n}={}", scrivi_elemento(v)),
        })
        .collect()
}

pub fn scrivi_lista_interna(elementi: &[(Valore, Parametri)], parametri: &[(String, Valore)]) -> String {
    let interno: Vec<String> = elementi
        .iter()
        .map(|(v, p)| scrivi_elemento(v) + &scrivi_parametri(p))
        .collect();
    format!("({}){}", interno.join(" "), scrivi_parametri(parametri))
}

/// Dizionario: nome -> (valore, parametri), nell'ordine del testo.
pub fn leggi_dizionario(testo: &str) -> Result<Dizionario, String> {
    let mut l = Lettore {
        s: testo.trim_matches(' ').as_bytes(),
        i: 0,
    };
    let mut ris = Vec::new();
    if l.s.is_empty() {
        return Ok(ris);
    }
    loop {
        let chiave = l.chiave()?;
        let membro = if l.vede(b'=') {
            l.i += 1;
            let v = l.elemento_o_lista()?;
            let p = l.parametri()?;
            (v, p)
        } else {
            (Valore::Booleano(true), l.parametri()?)
        };
        ris.retain(|(k, _): &(String, (Valore, Parametri))| k != &chiave);
        ris.push((chiave, membro));
        l.spazi();
        if l.i >= l.s.len() {
            return Ok(ris);
        }
        if !l.vede(b',') {
            return Err("virgola attesa".into());
        }
        l.i += 1;
        l.spazi();
        if l.i >= l.s.len() {
            return Err("virgola finale".into());
        }
    }
}

struct Lettore<'a> {
    s: &'a [u8],
    i: usize,
}

impl Lettore<'_> {
    fn vede(&self, c: u8) -> bool {
        self.s.get(self.i) == Some(&c)
    }
    fn spazi(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t')) {
            self.i += 1;
        }
    }
    fn chiave(&mut self) -> Result<String, String> {
        let inizio = self.i;
        match self.s.get(self.i) {
            Some(c) if c.is_ascii_lowercase() || *c == b'*' => self.i += 1,
            _ => return Err("chiave non valida".into()),
        }
        while let Some(c) = self.s.get(self.i) {
            if c.is_ascii_lowercase() || c.is_ascii_digit() || b"_-.*".contains(c) {
                self.i += 1;
            } else {
                break;
            }
        }
        Ok(String::from_utf8_lossy(&self.s[inizio..self.i]).into())
    }
    fn parametri(&mut self) -> Result<Parametri, String> {
        let mut p = Vec::new();
        while self.vede(b';') {
            self.i += 1;
            self.spazi();
            let k = self.chiave()?;
            let v = if self.vede(b'=') {
                self.i += 1;
                self.elemento()?
            } else {
                Valore::Booleano(true)
            };
            p.retain(|(n, _): &(String, Valore)| n != &k);
            p.push((k, v));
        }
        Ok(p)
    }
    fn elemento_o_lista(&mut self) -> Result<Valore, String> {
        if self.vede(b'(') {
            self.i += 1;
            let mut elementi = Vec::new();
            loop {
                self.spazi();
                if self.vede(b')') {
                    self.i += 1;
                    return Ok(Valore::Lista(elementi));
                }
                let v = self.elemento()?;
                let p = self.parametri()?;
                elementi.push((v, p));
                if !matches!(self.s.get(self.i), Some(b' ' | b')')) {
                    return Err("lista interna non valida".into());
                }
            }
        }
        self.elemento()
    }
    fn elemento(&mut self) -> Result<Valore, String> {
        match self.s.get(self.i) {
            Some(b'"') => {
                self.i += 1;
                let mut out = String::new();
                loop {
                    match self.s.get(self.i) {
                        Some(b'\\') => {
                            let c = *self.s.get(self.i + 1).ok_or("stringa troncata")?;
                            out.push(c as char);
                            self.i += 2;
                        }
                        Some(b'"') => {
                            self.i += 1;
                            return Ok(Valore::Stringa(out));
                        }
                        Some(c) if (0x20..=0x7e).contains(c) => {
                            out.push(*c as char);
                            self.i += 1;
                        }
                        _ => return Err("stringa non valida".into()),
                    }
                }
            }
            Some(b':') => {
                self.i += 1;
                let inizio = self.i;
                while let Some(c) = self.s.get(self.i) {
                    if *c == b':' {
                        break;
                    }
                    self.i += 1;
                }
                let testo = &self.s[inizio..self.i];
                self.i += 1;
                STANDARD
                    .decode(testo)
                    .map(Valore::Byte)
                    .map_err(|_| "byte non validi".into())
            }
            Some(b'?') => {
                let v = match self.s.get(self.i + 1) {
                    Some(b'1') => true,
                    Some(b'0') => false,
                    _ => return Err("booleano non valido".into()),
                };
                self.i += 2;
                Ok(Valore::Booleano(v))
            }
            Some(c) if c.is_ascii_digit() || *c == b'-' => {
                let inizio = self.i;
                self.i += 1;
                while matches!(self.s.get(self.i), Some(c) if c.is_ascii_digit()) {
                    self.i += 1;
                }
                std::str::from_utf8(&self.s[inizio..self.i])
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .map(Valore::Intero)
                    .ok_or_else(|| "intero non valido".into())
            }
            Some(c) if c.is_ascii_alphabetic() || *c == b'*' => {
                let inizio = self.i;
                while let Some(c) = self.s.get(self.i) {
                    if c.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~:/".contains(c) {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
                Ok(Valore::Token(
                    String::from_utf8_lossy(&self.s[inizio..self.i]).into(),
                ))
            }
            _ => Err("elemento non valido".into()),
        }
    }
}
