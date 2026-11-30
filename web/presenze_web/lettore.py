# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Client delle presenze (come ga-api/src/lettore.rs): abbinamento con invito, prova,
# *              postazioni, letture con coda senza rete; in più il foglio presenze delle riunioni
# *              (ambito riunioni:presenze)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import hashlib
import json
import os
import threading
import time
import uuid
from dataclasses import dataclass, field
from datetime import datetime, timezone

from . import cripto, firma
from .cripto import Chiavi, Errore, b64url, json_compatto
from .firma import Messaggio

WELL_KNOWN = "/.well-known/gestione-associazione"
API = "/api/v1"
LOTTO = 200


@dataclass
class Risposta:
    """Risposta HTTP grezza: intestazioni con il nome in minuscolo."""
    stato: int
    intestazioni: dict = field(default_factory=dict)
    corpo: bytes = b""


def rfc3339(secondi: int) -> str:
    return datetime.fromtimestamp(secondi, timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def testo_esito(e: dict) -> str:
    """Il testo da mostrare a chi timbra."""
    return e.get("messaggio") or e.get("motivo") or (e.get("esito") or "").replace("_", " ")


def esito_riuscito(e: dict) -> bool:
    return e.get("esito") in ("registrata", "gia_ricevuta")


class Lettore:
    """Stato in `archivio` (config, chiavi, coda), rete in `trasporto(metodo, url, intestazioni,
    corpo) -> Risposta` (un'eccezione OSError o Errore = gestionale non raggiungibile)."""

    def __init__(self, archivio, trasporto):
        self.archivio = archivio
        self.trasporto = trasporto
        self._blocco = threading.RLock()
        self.config = self._leggi_json("config") or {}
        dati = self._leggi_json("chiavi")
        try:
            self.chiavi = Chiavi.importa(dati) if dati else None
        except Errore:
            self.chiavi = None

    # --- stato ------------------------------------------------------------------------------

    def _leggi_json(self, nome):
        dati = self.archivio.leggi(nome)
        if dati is None:
            return None
        try:
            return json.loads(dati)
        except ValueError:
            return None

    def _salva_config(self):
        self.archivio.scrivi("config", json.dumps(self.config, indent=2, ensure_ascii=False).encode())

    def inizializzato(self) -> bool:
        return self.chiavi is not None and bool(self.config.get("url"))

    def abbinato(self) -> bool:
        return self.inizializzato() and self.config.get("jwks_gestionale") is not None

    def inizializza(self, url: str, nome: str, consenti_http: bool = False) -> None:
        """Crea le chiavi del lettore e ricorda l'indirizzo del gestionale."""
        url = url.strip().rstrip("/")
        if not (url.startswith("https://") or (consenti_http and url.startswith("http://"))):
            raise Errore("L'indirizzo deve iniziare con https:// (http:// solo per prove)")
        chiavi = Chiavi.genera()
        self.archivio.scrivi("chiavi", json.dumps(chiavi.esporta()).encode())
        self.chiavi = chiavi
        self.config = {"url": url, "nome": nome.strip(), "istanza": str(uuid.uuid4()),
                       "consenti_http": consenti_http, "istanza_gestionale": None,
                       "nome_gestionale": None, "jwks_gestionale": None, "impronta": None}
        self._salva_config()

    def _chiavi(self) -> Chiavi:
        if self.chiavi is None:
            raise Errore("Lettore non inizializzato")
        return self.chiavi

    # --- richieste firmate ------------------------------------------------------------------

    def _base_e_percorso(self):
        url = self.config.get("url", "")
        dopo = url.find("://") + 3 if "://" in url else 0
        i = url.find("/", dopo)
        if i < 0:
            return url, ""
        return url[:i], url[i:].rstrip("/")

    def _richiesta(self, metodo, percorso, corpo: bytes, tipo, extra, destinatario):
        base, prefisso = self._base_e_percorso()
        firmato = prefisso + percorso
        solo, _, query = firmato.partition("?")
        intestazioni = [("Destinatario-Istanza", destinatario)] + list(extra)
        if corpo:
            intestazioni += [("Content-Type", tipo), ("Content-Digest", firma.content_digest(corpo))]
        msg = Messaggio(intestazioni={k.lower(): v for k, v in intestazioni},
                        metodo=metodo, percorso=solo, query=query)
        chiavi = self._chiavi()
        ingresso, valore = firma.firma(
            msg, firma.componenti_richiesta(bool(corpo)),
            firma.parametri_firma(chiavi.kid_firma(), int(time.time()), b64url(os.urandom(18))),
            chiavi.firma)
        intestazioni += [("Signature-Input", ingresso), ("Signature", valore)]
        msg.intestazioni["signature-input"] = ingresso
        msg.intestazioni["signature"] = valore
        return self._esegui(metodo, base + firmato, intestazioni, corpo), msg

    def _esegui(self, metodo, url, intestazioni, corpo):
        try:
            return self.trasporto(metodo, url, intestazioni, corpo)
        except Errore:
            raise
        except OSError as e:
            raise Errore(f"Gestionale non raggiungibile: {e}") from e

    def _verifica(self, r: Risposta, jwks: dict, richiesta=None):
        if not firma.verifica_digest(r.intestazioni.get("content-digest", ""), r.corpo):
            raise Errore("Risposta con Content-Digest assente o errato")
        msg = Messaggio(intestazioni=r.intestazioni, stato=r.stato, richiesta=richiesta)
        firma.verifica_risposta(msg, lambda kid: cripto.chiave_firma_in(jwks, kid), int(time.time()))

    @staticmethod
    def _json(r: Risposta):
        try:
            v = json.loads(r.corpo)
        except ValueError as e:
            raise Errore(f"Risposta non JSON (HTTP {r.stato})") from e
        if r.stato >= 400:
            dettaglio = (v.get("detail") or v.get("title") or "") if isinstance(v, dict) else ""
            raise Errore(f"HTTP {r.stato}: {dettaglio}")
        return v

    def scopri(self):
        """Descrizione e chiavi pubbliche del gestionale, verificate fra loro."""
        base = self.config.get("url", "")
        d = self._esegui("GET", base + WELL_KNOWN, [], b"")
        j = self._esegui("GET", base + WELL_KNOWN + "/jwks.json", [], b"")
        if d.stato != 200 or j.stato != 200:
            raise Errore(f"{base} non risponde come Gestione Associazione")
        descrizione, jwks = self._json(d), self._json(j)
        if "v1" not in (descrizione.get("versioni_api") or []):
            raise Errore("Il gestionale non offre l'API v1")
        self._verifica(d, jwks)
        self._verifica(j, jwks)
        return descrizione, jwks

    def abbina(self, invito: str) -> str:
        """Usa l'invito dell'amministratore; restituisce l'impronta da confrontare."""
        descrizione, jwks_g = self.scopri()
        istanza_g = descrizione.get("istanza", "")
        corpo = json_compatto({"istanza": self.config["istanza"], "nome": self.config["nome"],
                               "tipo": "integrazione", "jwks": self._chiavi().jwks()}).encode()
        r, msg = self._richiesta("POST", API + "/abbinamenti", corpo, "application/json",
                                 [("Invito", invito.strip())], istanza_g)
        self._verifica(r, jwks_g, msg)
        esito = self._json(r)
        impronta = cripto.impronta_abbinamento(self._chiavi().jwks(), jwks_g)
        if esito.get("impronta") != impronta:
            raise Errore("L'impronta delle due parti non coincide: abbinamento interrotto")
        self.config.update(istanza_gestionale=istanza_g, nome_gestionale=descrizione.get("nome"),
                           jwks_gestionale=jwks_g, impronta=impronta)
        self._salva_config()
        return impronta

    def chiama(self, metodo, percorso, corpo=None, cifra=False, extra=()):
        """Chiamata firmata (e, se `cifra`, con corpo JWE); restituisce il JSON (decifrato)."""
        jwks = self.config.get("jwks_gestionale")
        if jwks is None:
            raise Errore("Lettore non abbinato")
        destinatario = self.config.get("istanza_gestionale") or ""
        if corpo is None:
            dati, tipo = b"", "application/json"
        elif cifra:
            testo = json_compatto(corpo).encode()
            dati, tipo = cripto.cifra(testo, cripto.chiave_cifratura_in(jwks)).encode(), cripto.TIPO
        else:
            dati, tipo = json_compatto(corpo).encode(), "application/json"
        r, msg = self._richiesta(metodo, percorso, dati, tipo, extra, destinatario)
        self._verifica(r, jwks, msg)
        if r.intestazioni.get("content-type", "").startswith(cripto.TIPO) and r.stato < 400:
            chiavi = self._chiavi()
            chiaro = cripto.decifra(r.corpo.decode("ascii", "replace"), chiavi.cifratura,
                                    chiavi.kid_cifratura())
            try:
                return json.loads(chiaro)
            except ValueError as e:
                raise Errore("Contenuto cifrato non JSON") from e
        return self._json(r)

    def prova(self):
        return self.chiama("POST", API + "/prova", {})

    def postazioni(self) -> list:
        return self.chiama("GET", API + "/presenze/postazioni").get("postazioni") or []

    # --- letture dei badge con coda ---------------------------------------------------------

    def _coda(self) -> list:
        return self._leggi_json("coda") or []

    def _salva_coda(self, coda):
        self.archivio.scrivi("coda", json.dumps(coda, ensure_ascii=False).encode())

    def in_coda(self) -> int:
        return len(self._coda())

    def leggi(self, badge: str, verso: str = "automatico", postazione=None, momento=None) -> dict:
        """Mette la lettura in coda e prova subito a inviarla. `momento`: secondi Unix (None =
        adesso). Se il gestionale non risponde l'esito è `in_coda`."""
        badge = badge.strip()
        if not badge:
            raise Errore("Numero del badge vuoto")
        if verso not in ("automatico", "entrata", "uscita"):
            raise Errore("Verso non valido")
        lettura = {"id_locale": os.urandom(16).hex(), "badge": badge,
                   "momento": rfc3339(int(momento if momento is not None else time.time())),
                   "verso": verso}
        if postazione:
            lettura["postazione"] = postazione
        with self._blocco:
            coda = self._coda()
            coda.append(lettura)
            self._salva_coda(coda)
        try:
            esiti = self.invia()
        except Errore as e:
            return {"id_locale": lettura["id_locale"], "esito": "in_coda",
                    "messaggio": f"Lettura salvata, sarà inviata appena possibile ({e})"}
        return next((e for e in esiti if e.get("id_locale") == lettura["id_locale"]),
                    {"esito": "in_coda"})

    def invia(self) -> list:
        """Invia la coda a lotti; toglie le letture che hanno ricevuto un esito."""
        tutti = []
        with self._blocco:
            while True:
                coda = self._coda()
                if not coda:
                    return tutti
                lotto = coda[:LOTTO]
                chiave = hashlib.sha256("".join(l["id_locale"] for l in lotto).encode()).hexdigest()[:40]
                risposta = self.chiama("POST", API + "/presenze/timbrature", {"timbrature": lotto},
                                       cifra=True, extra=[("Idempotency-Key", chiave)])
                esiti = risposta.get("esiti") or []
                fatti = {e.get("id_locale") for e in esiti if e.get("id_locale")}
                self._salva_coda([l for l in self._coda() if l["id_locale"] not in fatti])
                tutti += esiti
                if len(lotto) < LOTTO:
                    return tutti

    # --- riunioni (ambito riunioni:presenze) ------------------------------------------------

    def riunioni(self) -> list:
        return self.chiama("GET", API + "/riunioni").get("riunioni") or []

    def foglio(self, riunione: int) -> dict:
        return self.chiama("GET", f"{API}/riunioni/{int(riunione)}/presenze")

    def _scrivi_riunione(self, riunione, azione, corpo):
        return self.chiama("POST", f"{API}/riunioni/{int(riunione)}/{azione}", corpo, cifra=True,
                           extra=[("Idempotency-Key", uuid.uuid4().hex)])

    def segna(self, riunione: int, modifiche: list) -> dict:
        return self._scrivi_riunione(riunione, "presenze", {"modifiche": modifiche})

    def badge_riunione(self, riunione: int, badge: str) -> dict:
        return self._scrivi_riunione(riunione, "badge", {"badge": badge.strip()})

    def convalida(self, riunione: int) -> dict:
        return self._scrivi_riunione(riunione, "convalida", {})
