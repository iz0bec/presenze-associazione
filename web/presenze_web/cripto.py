# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Chiavi del lettore, impronte RFC 7638, JWE ECDH-ES+A256KW/A256GCM con X25519
# *              (come ga-api/src/chiavi.rs e ga-api/src/jwe.rs)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import base64
import hashlib
import json
import os
import struct

from cryptography.hazmat.primitives import serialization
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives.asymmetric.x25519 import X25519PrivateKey, X25519PublicKey
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.keywrap import aes_key_unwrap, aes_key_wrap


class Errore(Exception):
    """Errore con un messaggio in italiano da mostrare all'operatore."""


RAW = serialization.Encoding.Raw
RAW_PUB = serialization.PublicFormat.Raw
RAW_PRIV = serialization.PrivateFormat.Raw
NESSUNA = serialization.NoEncryption()


def b64url(dati: bytes) -> str:
    return base64.urlsafe_b64encode(dati).rstrip(b"=").decode()


def b64url_decodifica(testo: str) -> bytes:
    testo = (testo or "").rstrip("=")
    try:
        return base64.urlsafe_b64decode(testo + "=" * (-len(testo) % 4))
    except Exception as e:
        raise Errore("base64url non valido") from e


def json_compatto(v) -> str:
    """JSON come lo scrive serde_json: chiavi in ordine, senza spazi, UTF-8 non sfuggito."""
    return json.dumps(v, separators=(",", ":"), sort_keys=True, ensure_ascii=False)


def thumbprint(jwk: dict) -> str:
    canonico = '{"crv":"%s","kty":"%s","x":"%s"}' % (jwk.get("crv", ""), jwk.get("kty", ""), jwk.get("x", ""))
    return b64url(hashlib.sha256(canonico.encode()).digest())


def impronta_abbinamento(a: dict, b: dict) -> str:
    """Le otto cifre di quattro caratteri che lettore e amministratore confrontano."""
    impronte = sorted(thumbprint(k) for jw in (a, b) for k in (jw.get("keys") or []) if "exp" not in k)
    esa = hashlib.sha256("\n".join(impronte).encode()).hexdigest().upper()[:32]
    return " ".join(esa[i:i + 4] for i in range(0, 32, 4))


class Chiavi:
    """Le due chiavi private del lettore (32 byte ciascuna)."""

    def __init__(self, firma: bytes, cifratura: bytes):
        self.seme_firma = bytes(firma)
        self.seme_cifratura = bytes(cifratura)
        self.firma = Ed25519PrivateKey.from_private_bytes(self.seme_firma)
        self.cifratura = X25519PrivateKey.from_private_bytes(self.seme_cifratura)

    @classmethod
    def genera(cls) -> "Chiavi":
        return cls(os.urandom(32), os.urandom(32))

    def esporta(self) -> dict:
        return {"firma": b64url(self.seme_firma), "cifratura": b64url(self.seme_cifratura)}

    @classmethod
    def importa(cls, v: dict) -> "Chiavi":
        a, b = b64url_decodifica(v.get("firma", "")), b64url_decodifica(v.get("cifratura", ""))
        if len(a) != 32 or len(b) != 32:
            raise Errore("Chiavi del lettore rovinate")
        return cls(a, b)

    def jwks(self) -> dict:
        sig = {"kty": "OKP", "crv": "Ed25519", "use": "sig",
               "x": b64url(self.firma.public_key().public_bytes(RAW, RAW_PUB))}
        enc = {"kty": "OKP", "crv": "X25519", "use": "enc",
               "x": b64url(self.cifratura.public_key().public_bytes(RAW, RAW_PUB))}
        sig["kid"] = thumbprint(sig)
        enc["kid"] = thumbprint(enc)
        return {"keys": [sig, enc]}

    def kid_firma(self) -> str:
        return self.jwks()["keys"][0]["kid"]

    def kid_cifratura(self) -> str:
        return self.jwks()["keys"][1]["kid"]


def chiave_firma_in(jwks: dict, kid: str):
    """Chiave pubblica Ed25519 del gestionale con quel kid, dalla sua JWKS."""
    for k in jwks.get("keys") or []:
        if k.get("kid") == kid and k.get("use") == "sig":
            try:
                return Ed25519PublicKey.from_public_bytes(b64url_decodifica(k.get("x", "")))
            except Exception:
                return None
    return None


def chiave_cifratura_in(jwks: dict) -> dict:
    """La chiave X25519 di cifratura in uso del gestionale (senza scadenza)."""
    for k in jwks.get("keys") or []:
        if k.get("use") == "enc" and "exp" not in k:
            return k
    raise Errore("Il gestionale non ha una chiave di cifratura")


# ---------------- JWE ----------------

ALG = "ECDH-ES+A256KW"
ENC = "A256GCM"
TIPO = "application/jose"


def _lunghezza(d: bytes) -> bytes:
    return struct.pack(">I", len(d)) + d


def _concat_kdf(z: bytes, apu: bytes, apv: bytes) -> bytes:
    """Concat KDF (NIST SP 800-56A) come in RFC 7518 §4.6.2, SHA-256, 256 bit."""
    altre = _lunghezza(ALG.encode()) + _lunghezza(apu) + _lunghezza(apv) + struct.pack(">I", 256)
    return hashlib.sha256(struct.pack(">I", 1) + z + altre).digest()


def _pubblica(x: str) -> X25519PublicKey:
    b = b64url_decodifica(x)
    if len(b) != 32:
        raise Errore("Chiave X25519 non valida")
    return X25519PublicKey.from_public_bytes(b)


def cifra(contenuto: bytes, destinatario: dict) -> str:
    """JWE compatto del contenuto per la chiave `enc` del destinatario (JWK X25519)."""
    if destinatario.get("crv") != "X25519":
        raise Errore("Serve la chiave di cifratura X25519 del destinatario")
    effimera = X25519PrivateKey.generate()
    z = effimera.exchange(_pubblica(destinatario.get("x", "")))
    kek = _concat_kdf(z, b"", b"")
    cek = os.urandom(32)
    testa = {"alg": ALG, "enc": ENC, "cty": "application/json", "kid": destinatario.get("kid", ""),
             "epk": {"kty": "OKP", "crv": "X25519",
                     "x": b64url(effimera.public_key().public_bytes(RAW, RAW_PUB))}}
    protetta = b64url(json_compatto(testa).encode())
    iv = os.urandom(12)
    cifrato = AESGCM(cek).encrypt(iv, contenuto, protetta.encode())
    testo, tag = cifrato[:-16], cifrato[-16:]
    return ".".join([protetta, b64url(aes_key_wrap(kek, cek)), b64url(iv), b64url(testo), b64url(tag)])


def decifra(jwe: str, privata: X25519PrivateKey, kid: str) -> bytes:
    """Contenuto in chiaro di un JWE per la nostra chiave X25519 (`kid` atteso)."""
    parti = jwe.strip().split(".")
    if len(parti) != 5:
        raise Errore("JWE compatto non valido")
    try:
        testa = json.loads(b64url_decodifica(parti[0]))
    except ValueError as e:
        raise Errore("Intestazione JWE non valida") from e
    if testa.get("alg") != ALG or testa.get("enc") != ENC:
        raise Errore("Algoritmi JWE non ammessi")
    if testa.get("kid") != kid:
        raise Errore("JWE per un'altra chiave")
    epk = testa.get("epk") or {}
    if epk.get("kty") != "OKP" or epk.get("crv") != "X25519":
        raise Errore("Chiave effimera non valida")
    try:
        z = privata.exchange(_pubblica(epk.get("x", "")))
    except ValueError as e:  # punto di ordine basso: segreto tutto a zero
        raise Errore("Chiave effimera non valida") from e
    if z == bytes(32):
        raise Errore("Chiave effimera non valida")
    kek = _concat_kdf(z, b64url_decodifica(testa.get("apu", "")), b64url_decodifica(testa.get("apv", "")))
    try:
        cek = aes_key_unwrap(kek, b64url_decodifica(parti[1]))
        dati = b64url_decodifica(parti[3]) + b64url_decodifica(parti[4])
        return AESGCM(cek).decrypt(b64url_decodifica(parti[2]), dati, parti[0].encode())
    except Exception as e:
        raise Errore("Decifratura non riuscita") from e
