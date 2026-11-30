# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Compatibilità bit per bit con il gestionale (stessi vettori di ga-api): JWKS,
# *              impronta, firma della richiesta, verifica della risposta, JWE
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
import json
from pathlib import Path

import pytest

from presenze_web import cripto, firma
from presenze_web.cripto import Chiavi, Errore
from presenze_web.firma import Messaggio

V = json.loads((Path(__file__).parents[2] / "ga-api/tests/vettori/vettori.json").read_text())


def _lettore():
    return Chiavi(bytes(V["seed_firma_lettore"]), bytes(V["seed_cifratura_lettore"]))


def _gestionale():
    return Chiavi(bytes(V["seed_firma_gestionale"]), bytes(V["seed_cifratura_gestionale"]))


def _richiesta():
    r = V["richiesta"]
    return Messaggio(metodo="POST", percorso=r["percorso"],
                     intestazioni={"destinatario-istanza": r["destinatario"],
                                   "content-digest": r["content_digest"]})


def test_jwks_e_impronta():
    assert _lettore().jwks() == V["jwks_lettore"]
    assert _gestionale().jwks() == V["jwks_gestionale"]
    assert cripto.impronta_abbinamento(V["jwks_lettore"], V["jwks_gestionale"]) == V["impronta"]


def test_firma_della_richiesta_identica():
    r = V["richiesta"]
    assert firma.content_digest(r["corpo"].encode()) == r["content_digest"]
    k = _lettore()
    param = firma.parametri_firma(k.kid_firma(), r["created"], r["nonce"])
    comp = firma.componenti_richiesta(True)
    assert firma.base_firma(_richiesta(), comp, param).decode() == r["base"]
    assert firma.firma(_richiesta(), comp, param, k.firma) == (r["signature_input"], r["signature"])


def test_verifica_della_risposta():
    r = V["risposta"]
    req = _richiesta()
    req.intestazioni["signature-input"] = V["richiesta"]["signature_input"]
    req.intestazioni["signature"] = V["richiesta"]["signature"]
    risp = Messaggio(stato=201, richiesta=req, intestazioni={
        "content-digest": r["content_digest"], "signature-input": r["signature_input"],
        "signature": r["signature"]})
    assert firma.verifica_digest(risp.intestazioni["content-digest"], r["corpo"].encode())
    chiave = lambda kid: cripto.chiave_firma_in(V["jwks_gestionale"], kid)  # noqa: E731
    firma.verifica_risposta(risp, chiave, r["adesso"])
    risp.stato = 200
    with pytest.raises(Errore):
        firma.verifica_risposta(risp, chiave, r["adesso"])
    risp.stato = 201
    with pytest.raises(Errore, match="orologio"):
        firma.verifica_risposta(risp, chiave, r["adesso"] + 1000)


def test_jwe():
    k, g = _lettore(), _gestionale()
    chiaro = cripto.decifra(V["jwe_per_lettore"], k.cifratura, k.kid_cifratura())
    assert json.loads(chiaro) == V["jwe_contenuto"]
    testo = cripto.cifra(b'{"a":1}', V["jwks_gestionale"]["keys"][1])
    assert cripto.decifra(testo, g.cifratura, g.kid_cifratura()) == b'{"a":1}'
    with pytest.raises(Errore):
        cripto.decifra(testo, k.cifratura, g.kid_cifratura())
