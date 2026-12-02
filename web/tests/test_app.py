# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Test dell'app web con il gestionale finto: PIN e freno, CSRF, abbinamento,
# *              timbrature con coda, foglio presenze (spunte, deleghe, badge, quorum, convalida)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
import re

import pytest

from presenze_web.accesso import Accesso
from presenze_web.app import crea_app
from presenze_web.lettore import Lettore
from presenze_web.rete import Cartella

from .finto import Gestionale

PIN = "246810"


@pytest.fixture
def ambiente(tmp_path):
    archivio = Cartella(tmp_path / "dati")
    accesso = Accesso(archivio)
    accesso.imposta_pin(PIN)
    gestionale = Gestionale()
    lettore = Lettore(archivio, gestionale)
    app = crea_app(lettore, accesso, archivio, svuota_ogni=0)
    app.config["TESTING"] = True
    return app.test_client(), gestionale, lettore, archivio


def _csrf(client, percorso="/collegamento"):
    pagina = client.get(percorso).get_data(as_text=True)
    return re.search(r'name="csrf" value="([^"]+)"', pagina).group(1)


def _entra(client):
    r = client.post("/accesso", data={"pin": PIN})
    assert r.status_code == 302


def _abbina(client):
    _entra(client)
    r = client.post("/collegamento/abbina", data={
        "csrf": _csrf(client), "url": "http://gestionale.prova", "nome": "Tablet",
        "consenti_http": "1", "invito": "ga1-prova"}, follow_redirects=True)
    assert "Abbinato" in r.get_data(as_text=True)


def test_serve_il_pin(ambiente):
    client, *_ = ambiente
    assert client.get("/").headers["Location"].startswith("/accesso")
    assert client.get("/salute").json["stato"] == "ok"
    r = client.post("/accesso", data={"pin": "0000"})
    assert "PIN errato" in r.get_data(as_text=True)
    _entra(client)
    assert client.get("/collegamento").status_code == 200
    pagina = client.get("/collegamento")
    assert "default-src 'self'" in pagina.headers["Content-Security-Policy"]
    assert pagina.headers["Cache-Control"] == "no-store"


def test_freno_ai_tentativi(ambiente):
    client, *_ = ambiente
    for _ in range(5):
        client.post("/accesso", data={"pin": "1111"})
    r = client.post("/accesso", data={"pin": PIN})  # anche quello giusto, durante l'attesa
    assert r.status_code == 429 and "Troppi tentativi" in r.get_data(as_text=True)


def test_csrf(ambiente):
    client, *_ = ambiente
    _entra(client)
    assert client.post("/collegamento/prova", data={}).status_code == 400


def test_cambio_pin_chiude_le_sessioni(ambiente):
    client, _, _, archivio = ambiente
    _entra(client)
    r = client.post("/collegamento/pin", data={"csrf": _csrf(client), "attuale": PIN,
                                               "nuovo": "13579", "ripeti": "13579"})
    assert r.headers["Location"].startswith("/accesso")
    assert client.get("/collegamento").status_code == 302
    assert Accesso(archivio).verifica("13579") and not Accesso(archivio).verifica(PIN)


def test_abbinamento_e_timbrature(ambiente):
    client, gestionale, lettore, archivio = ambiente
    _abbina(client)
    assert lettore.config["impronta"] and (archivio.percorso / "chiavi.json").stat().st_mode & 0o777 == 0o600
    pagina = client.get("/").get_data(as_text=True)
    assert "Sede (automatico)" in pagina
    r = client.post("/timbra", data={"csrf": _csrf(client, "/"), "badge": " 04a21f ",
                                     "verso": "entrata", "postazione": "sede"},
                    follow_redirects=True)
    assert "Ciao: entrata (04a21f)" in r.get_data(as_text=True)
    (t,) = gestionale.ricevute
    assert t["badge"] == "04a21f" and t["verso"] == "entrata" and t["postazione"] == "sede"
    # ora diversa, scelta dal browser
    client.post("/timbra", data={"csrf": _csrf(client, "/"), "badge": "X1", "verso": "automatico",
                                 "postazione": "sede", "altra_ora": "1", "momento": "1764576000"})
    assert gestionale.ricevute[-1]["momento"] == "2025-12-01T08:00:00Z"
    # senza rete la lettura resta in coda e parte con «Invia ora»
    gestionale.staccato = True
    r = client.post("/timbra", data={"csrf": _csrf(client, "/"), "badge": "X2",
                                     "verso": "uscita", "postazione": "sede"}, follow_redirects=True)
    assert "sarà inviata appena possibile" in r.get_data(as_text=True) and lettore.in_coda() == 1
    gestionale.staccato = False
    client.post("/invia", data={"csrf": _csrf(client, "/")})
    assert lettore.in_coda() == 0 and gestionale.ricevute[-1]["badge"] == "X2"
    r = client.post("/collegamento/prova", data={"csrf": _csrf(client)}, follow_redirects=True)
    assert "collegamento attiva" in r.get_data(as_text=True)


def test_foglio_presenze(ambiente):
    client, gestionale, *_ = ambiente
    _abbina(client)
    elenco = client.get("/riunioni").get_data(as_text=True)
    assert "Assemblea dei soci n. 2/2026" in elenco and "n. 2/2026" in elenco
    pagina = client.get("/riunioni/7").get_data(as_text=True)
    assert "Assemblea n. 2/2026" in pagina and "Socio 6" in pagina and "non raggiunto" in pagina
    for pid in (1, 3, 4):
        client.post("/riunioni/7/segna", data={"csrf": _csrf(client, "/riunioni/7"),
                                               "presenza": pid, "stato": "presente"})
    # delega: il 5 delega l'1 (massimo una per persona)
    client.post("/riunioni/7/segna", data={"csrf": _csrf(client, "/riunioni/7"), "presenza": 5,
                                           "stato": "delega", "delegato": "1"})
    r = client.post("/riunioni/7/segna", data={"csrf": _csrf(client, "/riunioni/7"),
                                               "presenza": 6, "stato": "delega", "delegato": "1"},
                    follow_redirects=True)
    assert "massimo 1" in r.get_data(as_text=True)
    # badge all'ingresso
    r = client.post("/riunioni/7/badge", data={"csrf": _csrf(client, "/riunioni/7"),
                                               "badge": "aaa1"}, follow_redirects=True)
    testo = r.get_data(as_text=True)
    assert "Socio 2: presente" in testo and "quorum raggiunto" in testo
    assert re.search(r'cifra">4</span> presenti', testo) and re.search(r'cifra">1</span> per delega', testo)
    r = client.post("/riunioni/7/badge", data={"csrf": _csrf(client, "/riunioni/7"),
                                               "badge": "ZZZ"}, follow_redirects=True)
    assert "Badge non riconosciuto" in r.get_data(as_text=True)
    # convalida: poi sola lettura
    r = client.post("/riunioni/7/convalida", data={"csrf": _csrf(client, "/riunioni/7")},
                    follow_redirects=True)
    testo = r.get_data(as_text=True)
    assert "Foglio presenze convalidato" in testo and 'name="stato"' not in testo
    assert "Convalida le presenze" not in testo


def test_errore_del_gestionale_diventa_un_messaggio(ambiente):
    client, *_ = ambiente
    _abbina(client)
    r = client.get("/riunioni/99", follow_redirects=True)
    assert r.status_code == 200 and "HTTP 404" in r.get_data(as_text=True)


def test_statici_con_impronta(ambiente):
    """CSS e JS con l'impronta del contenuto: dopo un aggiornamento il browser non usa la cache."""
    client, *_ = ambiente
    _entra(client)
    pagina = client.get("/collegamento").get_data(as_text=True)
    assert re.search(r"stile\.css\?v=[0-9a-f]{12}", pagina)
    assert re.search(r"app\.js\?v=[0-9a-f]{12}", pagina)
