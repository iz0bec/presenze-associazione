# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: PIN d'accesso all'app web (scrypt, confronto a tempo costante) e freno ai
# *              tentativi sbagliati (per indirizzo e in totale)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import base64
import hashlib
import hmac
import json
import os
import secrets
import threading
import time

from .cripto import Errore

N, R, P = 2**14, 8, 1
CIFRE_MIN, CIFRE_MAX = 4, 12


def _deriva(pin: str, sale: bytes) -> bytes:
    return hashlib.scrypt(pin.encode(), salt=sale, n=N, r=R, p=P, dklen=32)


class Accesso:
    """PIN e chiave delle sessioni, nel file `accesso.json` della cartella dei dati."""

    def __init__(self, archivio):
        self.archivio = archivio
        try:
            self.dati = json.loads(archivio.leggi("accesso") or b"{}")
        except ValueError:
            self.dati = {}
        if not self.dati.get("segreto"):
            self.dati["segreto"] = secrets.token_hex(32)
            self._salva()
        self.freno = Freno()

    def _salva(self):
        self.archivio.scrivi("accesso", json.dumps(self.dati).encode())

    @property
    def segreto(self) -> str:
        return self.dati["segreto"]

    def ha_pin(self) -> bool:
        return bool(self.dati.get("pin"))

    def imposta_pin(self, pin: str) -> None:
        pin = pin.strip()
        if not (pin.isdigit() and pin.isascii() and CIFRE_MIN <= len(pin) <= CIFRE_MAX):
            raise Errore(f"Il PIN è fatto di cifre, da {CIFRE_MIN} a {CIFRE_MAX}")
        sale = os.urandom(16)
        self.dati["pin"] = {"sale": base64.b64encode(sale).decode(),
                            "hash": base64.b64encode(_deriva(pin, sale)).decode()}
        # un PIN nuovo invalida tutte le sessioni aperte
        self.dati["segreto"] = secrets.token_hex(32)
        self._salva()

    def pin_casuale(self) -> str:
        pin = "".join(secrets.choice("0123456789") for _ in range(6))
        self.imposta_pin(pin)
        return pin

    def verifica(self, pin: str) -> bool:
        voce = self.dati.get("pin")
        if not voce:
            return False
        atteso = base64.b64decode(voce["hash"])
        return hmac.compare_digest(_deriva(pin.strip(), base64.b64decode(voce["sale"])), atteso)


class Freno:
    """Dopo 5 PIN sbagliati da un indirizzo: attesa che raddoppia (da 1 minuto a 1 ora). Dopo 30
    sbagliati in totale in 10 minuti: tutti fermi per 10 minuti (tentativi da più indirizzi)."""

    def __init__(self):
        self._blocco = threading.Lock()
        self._per_ip: dict = {}
        self._totale: list = []
        self._fermo_fino = 0.0

    def attesa(self, ip: str) -> int:
        """Secondi da aspettare prima di poter riprovare (0 = si può)."""
        adesso = time.monotonic()
        with self._blocco:
            fino = max(self._per_ip.get(ip, (0, 0.0))[1], self._fermo_fino)
            return max(0, int(fino - adesso + 0.999))

    def sbagliato(self, ip: str) -> None:
        adesso = time.monotonic()
        with self._blocco:
            n, _ = self._per_ip.get(ip, (0, 0.0))
            n += 1
            fino = adesso + min(3600, 60 * 2 ** (n - 5)) if n >= 5 else 0.0
            self._per_ip[ip] = (n, fino)
            self._totale = [t for t in self._totale if t > adesso - 600] + [adesso]
            if len(self._totale) >= 30:
                self._fermo_fino = adesso + 600
                self._totale.clear()

    def giusto(self, ip: str) -> None:
        with self._blocco:
            self._per_ip.pop(ip, None)
