# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Campi strutturati HTTP (RFC 8941), quanto serve alle firme (come ga-api/src/sf.rs)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
"""Valori: int, str, Token, bytes, bool e liste interne (Lista). Parametri: lista di (nome, valore)."""

from __future__ import annotations

import base64
from dataclasses import dataclass


@dataclass(frozen=True)
class Token:
    testo: str


@dataclass(frozen=True)
class Lista:
    elementi: tuple  # tuple di (valore, parametri)


Parametri = list  # [(nome, valore)]


def scrivi_elemento(v) -> str:
    if isinstance(v, bool):
        return "?1" if v else "?0"
    if isinstance(v, int):
        return str(v)
    if isinstance(v, str):
        return '"' + v.replace("\\", "\\\\").replace('"', '\\"') + '"'
    if isinstance(v, Token):
        return v.testo
    if isinstance(v, (bytes, bytearray)):
        return ":" + base64.b64encode(bytes(v)).decode() + ":"
    if isinstance(v, Lista):
        return scrivi_lista_interna(v.elementi, [])
    raise TypeError(f"valore non supportato: {v!r}")


def scrivi_parametri(p) -> str:
    return "".join(f";{n}" if v is True else f";{n}={scrivi_elemento(v)}" for n, v in p)


def scrivi_lista_interna(elementi, parametri) -> str:
    interno = " ".join(scrivi_elemento(v) + scrivi_parametri(p) for v, p in elementi)
    return f"({interno}){scrivi_parametri(parametri)}"


class ErroreSf(ValueError):
    pass


_CHIAVE_INIZIO = set("abcdefghijklmnopqrstuvwxyz*")
_CHIAVE = _CHIAVE_INIZIO | set("0123456789_-.")
_TOKEN = set("!#$%&'*+-.^_`|~:/")


class _Lettore:
    def __init__(self, testo: str):
        self.s = testo
        self.i = 0

    def c(self, off: int = 0):
        j = self.i + off
        return self.s[j] if j < len(self.s) else None

    def spazi(self):
        while self.c() in (" ", "\t"):
            self.i += 1

    def chiave(self) -> str:
        inizio = self.i
        if self.c() is None or self.c() not in _CHIAVE_INIZIO:
            raise ErroreSf("chiave non valida")
        self.i += 1
        while self.c() is not None and self.c() in _CHIAVE:
            self.i += 1
        return self.s[inizio:self.i]

    def parametri(self):
        p = []
        while self.c() == ";":
            self.i += 1
            self.spazi()
            k = self.chiave()
            if self.c() == "=":
                self.i += 1
                v = self.elemento()
            else:
                v = True
            p = [(n, x) for n, x in p if n != k]
            p.append((k, v))
        return p

    def elemento_o_lista(self):
        if self.c() == "(":
            self.i += 1
            elementi = []
            while True:
                self.spazi()
                if self.c() == ")":
                    self.i += 1
                    return Lista(tuple(elementi))
                v = self.elemento()
                p = self.parametri()
                elementi.append((v, p))
                if self.c() not in (" ", ")"):
                    raise ErroreSf("lista interna non valida")
        return self.elemento()

    def elemento(self):
        c = self.c()
        if c == '"':
            self.i += 1
            out = []
            while True:
                c = self.c()
                if c == "\\":
                    if self.c(1) is None:
                        raise ErroreSf("stringa troncata")
                    out.append(self.c(1))
                    self.i += 2
                elif c == '"':
                    self.i += 1
                    return "".join(out)
                elif c is not None and 0x20 <= ord(c) <= 0x7E:
                    out.append(c)
                    self.i += 1
                else:
                    raise ErroreSf("stringa non valida")
        if c == ":":
            self.i += 1
            fine = self.s.find(":", self.i)
            if fine < 0:
                fine = len(self.s)
            testo = self.s[self.i:fine]
            self.i = fine + 1
            try:
                return base64.b64decode(testo, validate=True)
            except Exception as e:
                raise ErroreSf("byte non validi") from e
        if c == "?":
            v = self.c(1)
            if v not in ("0", "1"):
                raise ErroreSf("booleano non valido")
            self.i += 2
            return v == "1"
        if c is not None and (c.isdigit() or c == "-"):
            inizio = self.i
            self.i += 1
            while self.c() is not None and self.c().isdigit():
                self.i += 1
            try:
                return int(self.s[inizio:self.i])
            except ValueError as e:
                raise ErroreSf("intero non valido") from e
        if c is not None and (c.isascii() and c.isalpha() or c == "*"):
            inizio = self.i
            while self.c() is not None and (self.c().isascii() and self.c().isalnum() or self.c() in _TOKEN):
                self.i += 1
            return Token(self.s[inizio:self.i])
        raise ErroreSf("elemento non valido")


def leggi_dizionario(testo: str):
    """Membri di un dizionario: lista di (nome, (valore, parametri)), nell'ordine del testo."""
    l = _Lettore(testo.strip(" "))
    ris: list = []
    if not l.s:
        return ris
    while True:
        chiave = l.chiave()
        if l.c() == "=":
            l.i += 1
            v = l.elemento_o_lista()
            membro = (v, l.parametri())
        else:
            membro = (True, l.parametri())
        ris = [(k, m) for k, m in ris if k != chiave]
        ris.append((chiave, membro))
        l.spazi()
        if l.i >= len(l.s):
            return ris
        if l.c() != ",":
            raise ErroreSf("virgola attesa")
        l.i += 1
        l.spazi()
        if l.i >= len(l.s):
            raise ErroreSf("virgola finale")
