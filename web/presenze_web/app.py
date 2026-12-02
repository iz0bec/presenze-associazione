# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: App web (Flask): accesso con PIN, timbrature con coda, foglio presenze delle
# *              riunioni (spunte, deleghe, badge, quorum, convalida), collegamento al gestionale
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import hashlib
import secrets
import threading
from collections import deque
from datetime import datetime, timedelta
from functools import wraps

from flask import (Flask, abort, flash, redirect, render_template, request, session,
                   url_for)

from . import __version__
from .cripto import Errore
from .lettore import esito_riuscito, testo_esito

STATI_BREVI = {"presente": "Presente", "collegato": "Collegato", "giustificato": "Giustificato",
               "assente": "Assente", "delega": "Delega"}


def crea_app(lettore, accesso, archivio, *, sicuro=False, durata_ore=12, svuota_ogni=60):
    app = Flask(__name__)
    app.config.update(
        SECRET_KEY=accesso.segreto,
        SESSION_COOKIE_NAME="presenze",
        SESSION_COOKIE_HTTPONLY=True,
        SESSION_COOKIE_SAMESITE="Strict",
        SESSION_COOKIE_SECURE=sicuro,
        PERMANENT_SESSION_LIFETIME=timedelta(hours=durata_ore),
        MAX_CONTENT_LENGTH=64 * 1024,
    )
    app.extensions["presenze"] = {"lettore": lettore, "accesso": accesso, "archivio": archivio}
    registro = deque(maxlen=50)
    blocco = threading.Lock()

    # --- sicurezza ---------------------------------------------------------------------------

    @app.before_request
    def controlli():
        if request.endpoint in ("static", "salute", "accesso_pin"):
            return None
        if not session.get("dentro"):
            return redirect(url_for("accesso_pin", dopo=request.full_path if request.method == "GET" else None))
        if request.method == "POST":
            token = request.form.get("csrf", "")
            if not token or not secrets.compare_digest(token, session.get("csrf", "")):
                abort(400, "Modulo scaduto: ricaricare la pagina")
        return None

    @app.after_request
    def intestazioni(risposta):
        risposta.headers["Content-Security-Policy"] = (
            "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; "
            "form-action 'self'; frame-ancestors 'none'; base-uri 'none'")
        risposta.headers["X-Content-Type-Options"] = "nosniff"
        risposta.headers["Referrer-Policy"] = "no-referrer"
        risposta.headers["X-Frame-Options"] = "DENY"
        if request.endpoint != "static":
            risposta.headers["Cache-Control"] = "no-store"
        if sicuro:
            risposta.headers["Strict-Transport-Security"] = "max-age=31536000"
        return risposta

    impronte = {}

    def statico(nome):
        """Indirizzo del file statico con l'impronta del contenuto: dopo un aggiornamento il
        browser riscarica CSS e JS anche se il numero di versione non è cambiato."""
        if nome not in impronte:
            try:
                with app.open_resource(f"static/{nome}") as f:
                    impronte[nome] = hashlib.sha256(f.read()).hexdigest()[:12]
            except OSError:
                impronte[nome] = __version__
        return url_for("static", filename=nome, v=impronte[nome])

    @app.context_processor
    def contesto():
        if "csrf" not in session and session.get("dentro"):
            session["csrf"] = secrets.token_urlsafe(32)
        return {"csrf": session.get("csrf", ""), "versione": __version__, "statico": statico,
                "abbinato": lettore.abbinato(), "gestionale": lettore.config.get("nome_gestionale"),
                "stati_brevi": STATI_BREVI}

    def con_errori(vista):
        """Un errore del gestionale diventa un messaggio, non una pagina d'errore."""
        @wraps(vista)
        def interna(*a, **k):
            try:
                return vista(*a, **k)
            except Errore as e:
                flash(str(e), "errore")
                return redirect(request.referrer or url_for("registrazione"))
        return interna

    # --- accesso -----------------------------------------------------------------------------

    @app.route("/salute")
    def salute():
        return {"stato": "ok", "versione": __version__}

    @app.route("/accesso", methods=["GET", "POST"])
    def accesso_pin():
        ip = request.remote_addr or "?"
        attesa = accesso.freno.attesa(ip)
        if request.method == "POST" and not attesa:
            if accesso.verifica(request.form.get("pin", "")):
                accesso.freno.giusto(ip)
                session.clear()
                session.permanent = True
                session["dentro"] = True
                session["csrf"] = secrets.token_urlsafe(32)
                dopo = request.args.get("dopo") or ""
                return redirect(dopo if dopo.startswith("/") and not dopo.startswith("//")
                                else url_for("registrazione"))
            accesso.freno.sbagliato(ip)
            attesa = accesso.freno.attesa(ip)
            flash("PIN errato", "errore")
        return render_template("accesso.html", attesa=attesa), (429 if attesa else 200)

    @app.post("/esci")
    def esci():
        session.clear()
        return redirect(url_for("accesso_pin"))

    # --- timbrature --------------------------------------------------------------------------

    @app.route("/")
    def registrazione():
        if not lettore.abbinato():
            return redirect(url_for("collegamento"))
        postazioni, errore = [], None
        try:
            postazioni = lettore.postazioni()
        except Errore as e:
            errore = f"Postazioni non disponibili: {e}"
        scelta = session.get("postazione") or ""
        if postazioni and scelta not in {p["codice"] for p in postazioni}:
            scelta = postazioni[0]["codice"]
        return render_template("registrazione.html", postazioni=postazioni, scelta=scelta,
                               errore=errore, registro=list(registro), in_coda=lettore.in_coda())

    @app.post("/timbra")
    def timbra():
        badge = request.form.get("badge", "").strip()
        verso = request.form.get("verso", "automatico")
        postazione = request.form.get("postazione", "")
        session["postazione"] = postazione
        if not badge:
            flash("Scrivere o leggere il numero del badge", "errore")
            return redirect(url_for("registrazione"))
        momento = None
        if request.form.get("altra_ora"):
            momento = _momento(request.form.get("momento"), request.form.get("ora"))
            if momento is None:
                flash("Ora non valida: scrivere HH:MM", "errore")
                return redirect(url_for("registrazione"))
        try:
            esito = lettore.leggi(badge, verso, postazione or None, momento)
        except Errore as e:
            esito = {"esito": "errore", "messaggio": str(e)}
        with blocco:
            registro.appendleft({"ora": datetime.now().strftime("%H:%M:%S"), "badge": badge,
                                 "esito": esito.get("esito", ""), "testo": testo_esito(esito),
                                 "bene": esito_riuscito(esito)})
        flash(testo_esito(esito), "bene" if esito_riuscito(esito) else "errore")
        return redirect(url_for("registrazione"))

    @app.post("/invia")
    @con_errori
    def invia():
        esiti = lettore.invia()
        flash(f"Inviate {len(esiti)} letture; in coda {lettore.in_coda()}", "bene")
        return redirect(url_for("registrazione"))

    # --- riunioni ----------------------------------------------------------------------------

    @app.route("/riunioni")
    def riunioni():
        if not lettore.abbinato():
            return redirect(url_for("collegamento"))
        elenco, errore = [], None
        try:
            elenco = lettore.riunioni()
        except Errore as e:
            errore = str(e)
            if "403" in errore:
                errore = ("Il collegamento non ha l'ambito «Riunioni: foglio presenze»: "
                          "l'amministratore lo aggiunge in Sistema → API")
        for r in elenco:
            r["quando"] = _data(r.get("prima_convocazione"))
        return render_template("riunioni.html", riunioni=elenco, errore=errore)

    @app.route("/riunioni/<int:rid>")
    @con_errori
    def riunione(rid):
        foglio = lettore.foglio(rid)
        return render_template("riunione.html", **_vista_foglio(foglio))

    @app.post("/riunioni/<int:rid>/segna")
    @con_errori
    def segna(rid):
        stato = request.form.get("stato", "")
        presenza = int(request.form.get("presenza", "0"))
        modifica = {"presenza": presenza, "stato": stato}
        if stato == "delega":
            delegato = request.form.get("delegato", "")
            if not delegato.isdigit():
                flash("Scegliere il delegato tra i presenti", "errore")
                return redirect(url_for("riunione", rid=rid) + f"#p{presenza}")
            modifica["delegato"] = int(delegato)
        lettore.segna(rid, [modifica])
        return redirect(url_for("riunione", rid=rid) + f"#p{presenza}")

    @app.post("/riunioni/<int:rid>/badge")
    @con_errori
    def badge_riunione(rid):
        badge = request.form.get("badge", "").strip()
        if badge:
            esito = lettore.badge_riunione(rid, badge)
            flash(esito.get("messaggio", ""), "bene" if esito.get("esito") in
                  ("registrata", "gia_presente") else "errore")
        return redirect(url_for("riunione", rid=rid))

    @app.post("/riunioni/<int:rid>/convalida")
    @con_errori
    def convalida(rid):
        lettore.convalida(rid)
        flash("Foglio presenze convalidato", "bene")
        return redirect(url_for("riunione", rid=rid))

    # --- collegamento ------------------------------------------------------------------------

    @app.route("/collegamento")
    def collegamento():
        return render_template("collegamento.html", config=lettore.config,
                               inizializzato=lettore.inizializzato())

    @app.post("/collegamento/abbina")
    @con_errori
    def abbina():
        url = request.form.get("url", "").strip().rstrip("/")
        nome = request.form.get("nome", "").strip() or "App web delle presenze"
        http = bool(request.form.get("consenti_http"))
        if not lettore.inizializzato() or lettore.config.get("url") != url:
            lettore.inizializza(url, nome, http)
        impronta = lettore.abbina(request.form.get("invito", ""))
        flash("Abbinato. Confronta questa impronta con l'amministratore, che poi attiva il "
              f"collegamento in Sistema → API: {impronta}", "bene")
        return redirect(url_for("collegamento"))

    @app.post("/collegamento/prova")
    @con_errori
    def prova():
        v = lettore.prova()
        flash(f"Firma {v.get('firma', '?')} · scarto dell'orologio "
              f"{(v.get('orologio') or {}).get('scarto_secondi', '?')} s · collegamento "
              f"{(v.get('controparte') or {}).get('stato', '?')}", "bene")
        return redirect(url_for("collegamento"))

    @app.post("/collegamento/azzera")
    def azzera():
        if request.form.get("conferma") != "CANCELLA":
            flash("Per cancellare il collegamento scrivere CANCELLA", "errore")
            return redirect(url_for("collegamento"))
        archivio.azzera()
        lettore.__init__(archivio, lettore.trasporto)
        flash("Collegamento cancellato: l'amministratore revochi il vecchio in Sistema → API", "bene")
        return redirect(url_for("collegamento"))

    @app.post("/collegamento/pin")
    def cambia_pin():
        if not accesso.verifica(request.form.get("attuale", "")):
            flash("PIN attuale errato", "errore")
            return redirect(url_for("collegamento"))
        nuovo = request.form.get("nuovo", "")
        if nuovo != request.form.get("ripeti", ""):
            flash("I due PIN nuovi non coincidono", "errore")
            return redirect(url_for("collegamento"))
        try:
            accesso.imposta_pin(nuovo)
        except Errore as e:
            flash(str(e), "errore")
            return redirect(url_for("collegamento"))
        session.clear()
        app.secret_key = accesso.segreto  # chiave nuova: le altre sessioni aperte decadono
        return redirect(url_for("accesso_pin"))

    # --- coda in sottofondo ------------------------------------------------------------------

    if svuota_ogni:
        def sottofondo():
            evento = threading.Event()
            while not evento.wait(svuota_ogni):
                try:
                    if lettore.abbinato() and lettore.in_coda():
                        lettore.invia()
                except Exception:  # noqa: BLE001 - si riprova al giro dopo
                    pass
        threading.Thread(target=sottofondo, name="coda", daemon=True).start()

    return app


def _momento(momento: str | None, ora: str | None):
    """Secondi Unix: dal browser (sua ora locale) o, in mancanza, HH:MM di oggi sul server."""
    if momento and momento.isdigit():
        return int(momento)
    try:
        t = datetime.strptime((ora or "").strip(), "%H:%M").time()
    except ValueError:
        return None
    return int(datetime.combine(datetime.now().date(), t).timestamp())


def _data(iso: str | None) -> str:
    if not iso:
        return ""
    try:
        return datetime.fromisoformat(iso).astimezone().strftime("%d/%m/%Y %H:%M")
    except ValueError:
        return iso


def _vista_foglio(foglio: dict) -> dict:
    r = foglio.get("riunione") or {}
    presenze = foglio.get("presenze") or []
    per_id = {p["id"]: p for p in presenze}
    for p in presenze:
        p["intervenuto"] = p["stato"] in ("presente", "collegato")
        p["nome_delegato"] = per_id.get(p.get("delegato"), {}).get("descrizione", "")
        p["deleghe_ricevute"] = sum(1 for x in presenze if x.get("delegato") == p["id"])
    convocazione = foglio.get("convocazione") or "prima"
    quorum = (foglio.get("quorum") or {}).get(convocazione) or (foglio.get("quorum") or {}).get("prima")
    return {
        "foglio": foglio, "r": r, "presenze": presenze, "quorum": quorum,
        "convocazione": convocazione,
        "intervenuti": [p for p in presenze if p["intervenuto"] and p["vota"]],
        "convalidata": bool(r.get("convalidate_il")),
        "convalidata_il": _data(r.get("convalidate_il")),
        "quando": _data(r.get("prima_convocazione")),
        "collegamento": r.get("modalita") in ("mista", "remoto"),
        "deleghe": bool(r.get("max_deleghe")),
    }
