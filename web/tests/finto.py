# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Gestionale finto per i test: verifica le firme del client, firma e cifra le
# *              risposte come il vero (well-known, abbinamento, postazioni, timbrature, riunioni)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
import json
import time
import uuid
from urllib.parse import urlsplit

from presenze_web import cripto, firma, sf
from presenze_web.cripto import Chiavi
from presenze_web.firma import Messaggio
from presenze_web.lettore import Risposta


class Gestionale:
    def __init__(self):
        self.chiavi = Chiavi.genera()
        self.istanza = str(uuid.uuid4())
        self.jwks_lettore = None
        self.staccato = False
        self.ricevute = []
        self.chiamate = []
        self.max_deleghe = 1
        self.convalidata = None
        self.presenze = [{"id": i, "descrizione": f"Socio {i}", "qualifica": f"socio n. {i}",
                          "vota": True, "stato": "assente", "delegato": None} for i in range(1, 7)]
        self.badge = {"AAA1": 2}

    # --- risposte firmate --------------------------------------------------------------------

    def _rispondi(self, stato, dati, richiesta=None, cifra=False):
        if cifra:
            enc = next(k for k in self.jwks_lettore["keys"] if k["use"] == "enc")
            corpo, tipo = cripto.cifra(cripto.json_compatto(dati).encode(), enc).encode(), cripto.TIPO
        else:
            corpo, tipo = json.dumps(dati).encode(), "application/json"
        intest = {"content-type": tipo, "content-digest": firma.content_digest(corpo)}
        msg = Messaggio(intestazioni=dict(intest), stato=stato, richiesta=richiesta)
        comp = firma.componenti_risposta()
        if richiesta is None:
            comp.pop()
        ingresso, valore = firma.firma(msg, comp, firma.parametri_firma(
            self.chiavi.kid_firma(), int(time.time()), "n"), self.chiavi.firma)
        intest["signature-input"], intest["signature"] = ingresso, valore
        return Risposta(stato, intest, corpo)

    def _problema(self, stato, testo, richiesta):
        return self._rispondi(stato, {"title": testo, "detail": testo, "status": stato}, richiesta)

    def _verifica_richiesta(self, msg, jwks):
        ingressi = dict(sf.leggi_dizionario(msg.intestazioni["signature-input"]))
        comp, param = ingressi["ga"]
        valore = dict(sf.leggi_dizionario(msg.intestazioni["signature"]))["ga"][0]
        assert dict(param)["keyid"] == cripto.thumbprint(jwks["keys"][0])
        chiave = cripto.chiave_firma_in(jwks, dict(param)["keyid"])
        chiave.verify(valore, firma.base_firma(msg, list(comp.elementi), param))
        assert msg.intestazioni["destinatario-istanza"] == self.istanza

    # --- trasporto ---------------------------------------------------------------------------

    def __call__(self, metodo, url, intestazioni, corpo):
        if self.staccato:
            raise OSError("rete assente")
        parti = urlsplit(url)
        intest = {k.lower(): v for k, v in intestazioni}
        msg = Messaggio(intestazioni=intest, metodo=metodo, percorso=parti.path, query=parti.query)
        self.chiamate.append((metodo, parti.path))
        if parti.path == "/.well-known/gestione-associazione":
            return self._rispondi(200, {"istanza": self.istanza, "nome": "Associazione di prova",
                                        "versioni_api": ["v1"]})
        if parti.path.endswith("/jwks.json"):
            return self._rispondi(200, self.chiavi.jwks())
        if corpo:
            assert firma.verifica_digest(intest["content-digest"], corpo)
        dati = {}
        if corpo and intest.get("content-type") == cripto.TIPO:
            dati = json.loads(cripto.decifra(corpo.decode(), self.chiavi.cifratura,
                                             self.chiavi.kid_cifratura()))
        elif corpo:
            dati = json.loads(corpo)
        p = parti.path.removeprefix("/api/v1")
        if p == "/abbinamenti":
            assert intest["invito"] == "ga1-prova"
            self.jwks_lettore = dati["jwks"]
            self._verifica_richiesta(msg, self.jwks_lettore)
            return self._rispondi(201, {"impronta": cripto.impronta_abbinamento(
                self.jwks_lettore, self.chiavi.jwks())}, msg)
        self._verifica_richiesta(msg, self.jwks_lettore)
        if p == "/prova":
            return self._rispondi(200, {"firma": "valida", "orologio": {"scarto_secondi": 0},
                                        "controparte": {"stato": "attiva"}}, msg)
        if p == "/presenze/postazioni":
            return self._rispondi(200, {"postazioni": [{"codice": "sede", "nome": "Sede",
                                                        "luogo": "", "modo": "automatico"}]}, msg)
        if p == "/presenze/timbrature":
            assert intest.get("idempotency-key")
            esiti = []
            for t in dati["timbrature"]:
                self.ricevute.append(t)
                esiti.append({"id_locale": t["id_locale"], "esito": "registrata",
                              "verso": "entrata", "messaggio": f"Ciao: entrata ({t['badge']})"})
            return self._rispondi(200, {"esiti": esiti}, msg, cifra=True)
        if p == "/riunioni":
            return self._rispondi(200, {"riunioni": [self._riunione()]}, msg)
        if p == "/riunioni/7/presenze" and metodo == "GET":
            return self._rispondi(200, self._foglio(), msg, cifra=True)
        if p.startswith("/riunioni/7/"):
            assert intest.get("idempotency-key") and intest["content-type"] == cripto.TIPO
            if self.convalidata:
                return self._problema(422, "Il foglio presenze è convalidato.", msg)
            azione = p.rsplit("/", 1)[1]
            if azione == "presenze":
                for m in dati["modifiche"]:
                    voce = next(x for x in self.presenze if x["id"] == m["presenza"])
                    if m["stato"] == "delega":
                        ricevute = sum(1 for x in self.presenze if x["delegato"] == m["delegato"])
                        if ricevute >= self.max_deleghe:
                            return self._problema(422, "Ha già 1 deleghe (massimo 1).", msg)
                    voce["stato"], voce["delegato"] = m["stato"], m.get("delegato")
                return self._rispondi(200, self._foglio(), msg, cifra=True)
            if azione == "badge":
                pid = self.badge.get(dati["badge"].upper())
                if pid is None:
                    return self._rispondi(200, {"esito": "badge_sconosciuto", "messaggio":
                                                "Badge non riconosciuto", **self._foglio()},
                                          msg, cifra=True)
                voce = next(x for x in self.presenze if x["id"] == pid)
                voce["stato"] = "presente"
                return self._rispondi(200, {"esito": "registrata", "messaggio":
                                            f"{voce['descrizione']}: presente", **self._foglio()},
                                      msg, cifra=True)
            if azione == "convalida":
                self.convalidata = "2026-12-01T18:30:00+01:00"
                return self._rispondi(200, self._foglio(), msg, cifra=True)
        return self._problema(404, "sconosciuto", msg)

    def _riunione(self):
        return {"id": 7, "titolo": "Assemblea dei soci n. 2/2026", "organo": "Assemblea dei soci",
                "tipo_organo": "assemblea", "assemblea": True, "numero": 2, "anno": 2026,
                "straordinaria": False, "prima_convocazione": "2026-12-01T18:00:00+01:00",
                "seconda_convocazione": None, "luogo": "Sede sociale", "modalita": "presenza",
                "max_deleghe": self.max_deleghe, "convalidate_il": self.convalidata,
                "convalidate_da": "Tablet (dispositivo)" if self.convalidata else ""}

    def _foglio(self):
        votanti = [p for p in self.presenze if p["vota"]]
        intervenuti = sum(1 for p in votanti if p["stato"] in ("presente", "collegato"))
        rappresentati = sum(1 for p in votanti if p["stato"] == "delega")
        richiesto = len(votanti) * 50 // 100 + 1
        q = {"aventi_diritto": len(votanti), "intervenuti": intervenuti,
             "rappresentati": rappresentati, "totale": intervenuti + rappresentati,
             "richiesto": richiesto, "percentuale": 50,
             "valido": intervenuti + rappresentati >= richiesto}
        return {"riunione": self._riunione(), "convocazione": "prima",
                "quorum": {"prima": q, "seconda": None},
                "stati": [{"valore": v, "etichetta": v} for v in
                          ("presente", "collegato", "delega", "giustificato", "assente")],
                "presenze": [dict(p) for p in self.presenze]}
