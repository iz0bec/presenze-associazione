// ******************************************************
// * Progetto:    Presenze Associazione
// * Autore:      Bartolomeo Santoro aka IZ0BEC
// * Email:       info@iz0bec.info
// * Descrizione: Archivio dello stato del desktop: un file per voce nella cartella dei dati dell'utente (o in PRESENZE_CARTELLA); le chiavi con permessi 600.
// * Licenza:     CC0 1.0 Universal (pubblico dominio)
// * SPDX-License-Identifier: CC0-1.0
// ******************************************************

use std::fs;
use std::path::PathBuf;

use ga_api::{Archivio, Errore};

pub struct Cartella {
    pub percorso: PathBuf,
}

impl Cartella {
    pub fn predefinita() -> Self {
        let percorso = std::env::var_os("PRESENZE_CARTELLA")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                directories::ProjectDirs::from("info", "iz0bec", "presenze-associazione")
                    .map(|d| d.data_dir().to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("stato-presenze"))
            });
        Self { percorso }
    }

    /// Cancella lo stato (per abbinare di nuovo da capo).
    pub fn azzera(&self) -> std::io::Result<()> {
        for nome in ["config", "chiavi", "coda"] {
            let _ = fs::remove_file(self.percorso.join(format!("{nome}.json")));
        }
        Ok(())
    }
}

impl Archivio for Cartella {
    fn leggi(&self, nome: &str) -> Option<Vec<u8>> {
        fs::read(self.percorso.join(format!("{nome}.json"))).ok()
    }

    fn scrivi(&self, nome: &str, dati: &[u8]) -> Result<(), Errore> {
        fs::create_dir_all(&self.percorso).map_err(|e| Errore(format!("Cartella dei dati: {e}")))?;
        let finale = self.percorso.join(format!("{nome}.json"));
        let provvisorio = self.percorso.join(format!("{nome}.tmp"));
        fs::write(&provvisorio, dati).map_err(|e| Errore(format!("Salvataggio: {e}")))?;
        #[cfg(unix)]
        if nome == "chiavi" {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&provvisorio, fs::Permissions::from_mode(0o600));
        }
        fs::rename(&provvisorio, &finale).map_err(|e| Errore(format!("Salvataggio: {e}")))
    }
}
