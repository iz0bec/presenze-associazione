# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Rete e archivio: trasporto HTTP(S) con http.client (nomi delle intestazioni come
# *              scritti, CA in più facoltativa) e cartella dei file di stato (come il desktop)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import http.client
import os
import ssl
from pathlib import Path
from urllib.parse import urlsplit

from .cripto import Errore
from .lettore import Risposta

MASSIMO = 4 * 1024 * 1024


class Trasporto:
    def __init__(self, ca: str | None = None, attesa: float = 8.0):
        self.contesto = ssl.create_default_context()
        if ca:
            self.contesto.load_verify_locations(cafile=ca)
        self.attesa = attesa

    def __call__(self, metodo, url, intestazioni, corpo):
        parti = urlsplit(url)
        if parti.scheme == "https":
            conn = http.client.HTTPSConnection(parti.hostname, parti.port, timeout=self.attesa,
                                               context=self.contesto)
        elif parti.scheme == "http":
            conn = http.client.HTTPConnection(parti.hostname, parti.port, timeout=self.attesa)
        else:
            raise Errore(f"Indirizzo non valido: {url}")
        percorso = parti.path or "/"
        if parti.query:
            percorso += "?" + parti.query
        try:
            conn.putrequest(metodo, percorso, skip_accept_encoding=True)
            for k, v in intestazioni:
                conn.putheader(k, v)
            if corpo or metodo in ("POST", "PUT"):
                conn.putheader("Content-Length", str(len(corpo)))
            conn.endheaders(corpo or None)
            r = conn.getresponse()
            dati = r.read(MASSIMO + 1)
            if len(dati) > MASSIMO:
                raise Errore("Risposta troppo grande")
            intest = {}
            for k, v in r.getheaders():
                intest.setdefault(k.lower(), v)
            return Risposta(r.status, intest, dati)
        except (ssl.SSLError, http.client.HTTPException) as e:
            raise Errore(f"Gestionale non raggiungibile: {e}") from e
        finally:
            conn.close()


class Cartella:
    """File `<nome>.json` in una cartella; le chiavi con i permessi 600."""

    def __init__(self, percorso):
        self.percorso = Path(percorso)

    @classmethod
    def predefinita(cls) -> "Cartella":
        if os.environ.get("PRESENZE_CARTELLA"):
            return cls(os.environ["PRESENZE_CARTELLA"])
        base = os.environ.get("XDG_DATA_HOME") or os.path.join(Path.home(), ".local", "share")
        return cls(os.path.join(base, "presenze-web"))

    def leggi(self, nome: str):
        try:
            return (self.percorso / f"{nome}.json").read_bytes()
        except OSError:
            return None

    def scrivi(self, nome: str, dati: bytes) -> None:
        try:
            self.percorso.mkdir(parents=True, exist_ok=True)
            provvisorio = self.percorso / f"{nome}.tmp"
            fd = os.open(provvisorio, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
            with os.fdopen(fd, "wb") as f:
                f.write(dati)
            os.replace(provvisorio, self.percorso / f"{nome}.json")
        except OSError as e:
            raise Errore(f"Salvataggio: {e}") from e

    def azzera(self) -> None:
        for nome in ("config", "chiavi", "coda"):
            try:
                (self.percorso / f"{nome}.json").unlink()
            except OSError:
                pass
