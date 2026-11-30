# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Firma e verifica dei messaggi HTTP (RFC 9421, profilo ga-v1), come ga-api/src/firma.rs
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import hashlib
from dataclasses import dataclass, field
from typing import Callable, Optional

from cryptography.exceptions import InvalidSignature

from . import sf
from .cripto import Errore

ETICHETTA = "ga"
TAG = "ga-v1"
TOLLERANZA = 300


@dataclass
class Messaggio:
    """Vista neutra di un messaggio HTTP; intestazioni con il nome in minuscolo."""
    intestazioni: dict = field(default_factory=dict)
    metodo: str = ""
    percorso: str = ""
    query: str = ""
    stato: Optional[int] = None
    richiesta: Optional["Messaggio"] = None


def content_digest(corpo: bytes) -> str:
    return "sha-256=" + sf.scrivi_elemento(hashlib.sha256(corpo).digest())


def verifica_digest(intestazione: str, corpo: bytes) -> bool:
    try:
        d = sf.leggi_dizionario(intestazione)
    except sf.ErroreSf:
        return False
    atteso = hashlib.sha256(corpo).digest()
    return any(k == "sha-256" and isinstance(v, bytes) and v == atteso for k, (v, _) in d)


def componenti_richiesta(con_corpo: bool):
    c = [(n, []) for n in ("@method", "@path", "@query", "destinatario-istanza")]
    if con_corpo:
        c.append(("content-digest", []))
    return c


def componenti_risposta():
    return [("@status", []), ("content-digest", []),
            ("signature", [("req", True), ("key", ETICHETTA)])]


def parametri_firma(keyid: str, adesso: int, nonce: str):
    return [("created", adesso), ("expires", adesso + TOLLERANZA), ("nonce", nonce),
            ("keyid", keyid), ("alg", "ed25519"), ("tag", TAG)]


def _id(nome, param) -> str:
    return sf.scrivi_elemento(nome) + sf.scrivi_parametri(param)


def _valore_componente(msg: Messaggio, nome: str, parametri) -> str:
    chiave = None
    for n, v in parametri:
        if n == "req" and v is True:
            if msg.richiesta is None:
                raise Errore(f"{nome};req senza richiesta")
            msg = msg.richiesta
        elif n == "key" and isinstance(v, str):
            chiave = v
        else:
            raise Errore(f"Parametro non supportato su {nome}")
    if nome.startswith("@"):
        speciale = nome[1:]
        if speciale == "method":
            return msg.metodo
        if speciale == "path":
            return msg.percorso or "/"
        if speciale == "query":
            return "?" + msg.query
        if speciale == "status":
            if msg.stato is None:
                raise Errore("@status mancante")
            return str(msg.stato)
        raise Errore(f"Componente {nome} non supportato")
    if nome not in msg.intestazioni:
        raise Errore(f"Intestazione firmata mancante: {nome}")
    grezzo = msg.intestazioni[nome]
    if chiave is not None:
        try:
            d = sf.leggi_dizionario(grezzo)
        except sf.ErroreSf as e:
            raise Errore(f"{nome}: {e}") from e
        for n, (v, p) in d:
            if n == chiave:
                if isinstance(v, sf.Lista):
                    return sf.scrivi_lista_interna(v.elementi, p)
                return sf.scrivi_elemento(v) + sf.scrivi_parametri(p)
        raise Errore(f"{nome} senza la chiave {chiave}")
    return " ".join(r.strip() for r in grezzo.split("\n")).strip()


def base_firma(msg: Messaggio, componenti, parametri) -> bytes:
    righe = []
    for nome, param in componenti:
        if not isinstance(nome, str):
            raise Errore("Componente non valido")
        righe.append(f"{_id(nome, param)}: {_valore_componente(msg, nome, param)}")
    righe.append('"@signature-params": ' + sf.scrivi_lista_interna(componenti, parametri))
    return "\n".join(righe).encode()


def firma(msg: Messaggio, componenti, parametri, chiave) -> tuple[str, str]:
    """(Signature-Input, Signature) da aggiungere alla richiesta."""
    valore = chiave.sign(base_firma(msg, componenti, parametri))
    return (f"{ETICHETTA}={sf.scrivi_lista_interna(componenti, parametri)}",
            f"{ETICHETTA}={sf.scrivi_elemento(valore)}")


def verifica_risposta(msg: Messaggio, chiave_per_kid: Callable, adesso: int) -> None:
    """Verifica la firma `ga` di una risposta del gestionale, legata alla richiesta in msg.richiesta."""
    ingresso = msg.intestazioni.get("signature-input")
    firme = msg.intestazioni.get("signature")
    if ingresso is None or firme is None:
        raise Errore("Risposta non firmata")
    try:
        ingressi = dict(sf.leggi_dizionario(ingresso))
        valori = dict(sf.leggi_dizionario(firme))
    except sf.ErroreSf as e:
        raise Errore(f"Firma malformata: {e}") from e
    voce = ingressi.get(ETICHETTA)
    if voce is None or not isinstance(voce[0], sf.Lista):
        raise Errore("Manca la firma «ga» della risposta")
    componenti, parametri = list(voce[0].elementi), voce[1]
    voce = valori.get(ETICHETTA)
    if voce is None or not isinstance(voce[0], bytes):
        raise Errore("Manca la firma «ga» della risposta")
    valore = voce[0]
    coperti = [_id(v, p) for v, p in componenti]
    richiesti = componenti_risposta()
    if msg.richiesta is None:
        richiesti.pop()
    for v, p in richiesti:
        if _id(v, p) not in coperti:
            raise Errore(f"Componente non firmato: {_id(v, p)}")
    param = dict(parametri)
    creata, scade = param.get("created"), param.get("expires")
    if type(creata) is not int or type(scade) is not int:
        raise Errore("Firma senza created/expires")
    if abs(adesso - creata) > TOLLERANZA or adesso > scade:
        raise Errore("Firma della risposta scaduta: controllare l'orologio")
    if param.get("tag") != TAG or param.get("alg") != "ed25519":
        raise Errore("Profilo della firma non valido")
    kid = param.get("keyid")
    if not isinstance(kid, str):
        raise Errore("keyid mancante")
    chiave = chiave_per_kid(kid)
    if chiave is None:
        raise Errore(f"Chiave del gestionale sconosciuta: {kid}")
    base = base_firma(msg, componenti, parametri)
    if len(valore) != 64:
        raise Errore("Firma malformata")
    try:
        chiave.verify(valore, base)
    except InvalidSignature as e:
        raise Errore("Firma della risposta non valida") from e
