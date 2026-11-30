# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Comando presenze-web: avvio del server (HTTPS con certificato proprio o creato da
# *              sé), PIN, stato del collegamento
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
from __future__ import annotations

import argparse
import datetime
import getpass
import hashlib
import ipaddress
import os
import socket
import sys
from pathlib import Path

from . import __version__
from .accesso import Accesso
from .cripto import Errore
from .lettore import Lettore
from .rete import Cartella, Trasporto


def _indirizzi_locali() -> list[str]:
    trovati = {"127.0.0.1"}
    try:
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        s.connect(("192.0.2.1", 9))  # nessun pacchetto: serve solo a scegliere l'interfaccia
        trovati.add(s.getsockname()[0])
        s.close()
    except OSError:
        pass
    return sorted(trovati)


def certificato_proprio(cartella: Path, nomi: list[str]) -> tuple[Path, Path]:
    """Certificato autofirmato (10 anni) per l'HTTPS in rete locale; lo crea la prima volta."""
    from cryptography import x509
    from cryptography.hazmat.primitives import hashes, serialization
    from cryptography.hazmat.primitives.asymmetric import ec
    from cryptography.x509.oid import NameOID

    cartella.mkdir(parents=True, exist_ok=True)
    cert, chiave = cartella / "certificato.pem", cartella / "chiave.pem"
    if cert.exists() and chiave.exists():
        return cert, chiave
    privata = ec.generate_private_key(ec.SECP256R1())
    nome = x509.Name([x509.NameAttribute(NameOID.COMMON_NAME, "Presenze web")])
    alternativi = []
    for n in nomi:
        try:
            alternativi.append(x509.IPAddress(ipaddress.ip_address(n)))
        except ValueError:
            alternativi.append(x509.DNSName(n))
    adesso = datetime.datetime.now(datetime.timezone.utc)
    certificato = (
        x509.CertificateBuilder().subject_name(nome).issuer_name(nome)
        .public_key(privata.public_key()).serial_number(x509.random_serial_number())
        .not_valid_before(adesso - datetime.timedelta(days=1))
        .not_valid_after(adesso + datetime.timedelta(days=3650))
        .add_extension(x509.SubjectAlternativeName(alternativi), critical=False)
        .add_extension(x509.BasicConstraints(ca=False, path_length=None), critical=True)
        .sign(privata, hashes.SHA256())
    )
    fd = os.open(chiave, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "wb") as f:
        f.write(privata.private_bytes(serialization.Encoding.PEM,
                                      serialization.PrivateFormat.PKCS8,
                                      serialization.NoEncryption()))
    cert.write_bytes(certificato.public_bytes(serialization.Encoding.PEM))
    return cert, chiave


def _impronta(cert: Path) -> str:
    from cryptography import x509
    from cryptography.hazmat.primitives import serialization

    der = x509.load_pem_x509_certificate(cert.read_bytes()).public_bytes(serialization.Encoding.DER)
    esa = hashlib.sha256(der).hexdigest().upper()
    return ":".join(esa[i:i + 2] for i in range(0, len(esa), 2))


def _pin_iniziale(accesso: Accesso) -> None:
    if accesso.ha_pin():
        return
    da_ambiente = os.environ.get("PRESENZE_PIN", "").strip()
    if da_ambiente:
        accesso.imposta_pin(da_ambiente)
        print("PIN impostato da PRESENZE_PIN.", flush=True)
        return
    pin = accesso.pin_casuale()
    print("=" * 60 + f"\n  PIN d'accesso creato: {pin}\n  (si cambia dalla pagina Collegamento"
          " o con «presenze-web pin»)\n" + "=" * 60, flush=True)


def avvia(a) -> None:
    from cheroot import wsgi
    from werkzeug.middleware.proxy_fix import ProxyFix

    from .app import crea_app

    archivio = Cartella(a.cartella) if a.cartella else Cartella.predefinita()
    accesso = Accesso(archivio)
    _pin_iniziale(accesso)
    lettore = Lettore(archivio, Trasporto(ca=a.ca or os.environ.get("PRESENZE_CA") or None))
    tls = a.tls != "no"
    app = crea_app(lettore, accesso, archivio, sicuro=tls or a.proxy, durata_ore=a.durata)
    wsgi_app = ProxyFix(app.wsgi_app, x_for=1, x_proto=1, x_host=1) if a.proxy else app.wsgi_app
    server = wsgi.Server((a.host, a.porta), wsgi_app, numthreads=8,
                         server_name="presenze-web", timeout=30)
    if tls:
        from cheroot.ssl.builtin import BuiltinSSLAdapter

        if a.certificato and a.chiave:
            cert, chiave = Path(a.certificato), Path(a.chiave)
        else:
            nomi = _indirizzi_locali() + [socket.gethostname(), "localhost"] + list(a.nome or [])
            cert, chiave = certificato_proprio(archivio.percorso / "tls", nomi)
            print(f"Certificato creato da sé: al primo accesso il browser avvisa. Impronta "
                  f"SHA-256 da confrontare:\n  {_impronta(cert)}", flush=True)
        server.ssl_adapter = BuiltinSSLAdapter(str(cert), str(chiave))
    schema = "https" if tls else "http"
    print(f"Presenze web {__version__}: {schema}://{a.host}:{a.porta}/ (dati in "
          f"{archivio.percorso})", flush=True)
    for ip in _indirizzi_locali():
        if a.host in ("0.0.0.0", "::") and ip != "127.0.0.1":
            print(f"  dallo smartphone: {schema}://{ip}:{a.porta}/", flush=True)
    try:
        server.start()
    except KeyboardInterrupt:
        server.stop()


def main(argv=None) -> None:
    p = argparse.ArgumentParser(prog="presenze-web", description="App web delle presenze "
                                "(timbrature e riunioni) per Gestione Associazione")
    p.add_argument("--versione", action="version", version=__version__)
    p.add_argument("--cartella", help="cartella dei dati (predefinita: PRESENZE_CARTELLA o "
                   "~/.local/share/presenze-web)")
    sotto = p.add_subparsers(dest="comando")
    s = sotto.add_parser("avvia", help="avvia il server (comando predefinito)")
    s.add_argument("--host", default=os.environ.get("PRESENZE_HOST", "0.0.0.0"))
    s.add_argument("--porta", type=int, default=int(os.environ.get("PRESENZE_PORTA", "8443")))
    s.add_argument("--tls", choices=["auto", "no"], default=os.environ.get("PRESENZE_TLS", "auto"),
                   help="auto: HTTPS con --certificato/--chiave o con un certificato creato da sé; "
                   "no: HTTP (solo dietro un proxy HTTPS o in prova)")
    s.add_argument("--certificato", default=os.environ.get("PRESENZE_CERTIFICATO"))
    s.add_argument("--chiave", default=os.environ.get("PRESENZE_CHIAVE"))
    s.add_argument("--nome", action="append", help="nome o IP in più nel certificato creato da sé")
    s.add_argument("--proxy", action="store_true",
                   default=os.environ.get("PRESENZE_PROXY", "") in ("1", "si", "sì", "true"),
                   help="dietro un proxy inverso (fidarsi di X-Forwarded-For/Proto)")
    s.add_argument("--ca", help="certificato PEM in più di cui fidarsi verso il gestionale")
    s.add_argument("--durata", type=int, default=int(os.environ.get("PRESENZE_DURATA_ORE", "12")),
                   help="ore di validità di uno sblocco col PIN")
    sotto.add_parser("pin", help="imposta un nuovo PIN")
    sotto.add_parser("stato", help="mostra il collegamento e la coda")
    a = p.parse_args(argv)
    if a.comando in (None, "avvia"):
        if a.comando is None:
            a = p.parse_args([*(sys.argv[1:] if argv is None else argv), "avvia"])
        avvia(a)
        return
    archivio = Cartella(a.cartella) if a.cartella else Cartella.predefinita()
    if a.comando == "pin":
        pin = getpass.getpass("PIN nuovo (da 4 a 12 cifre): ")
        if pin != getpass.getpass("Ripeti il PIN: "):
            sys.exit("I due PIN non coincidono.")
        try:
            Accesso(archivio).imposta_pin(pin)
        except Errore as e:
            sys.exit(str(e))
        print("PIN cambiato. Riavviare il server perché chiuda le sessioni aperte.")
    elif a.comando == "stato":
        l = Lettore(archivio, Trasporto())  # noqa: E741
        c = l.config
        print(f"Dati: {archivio.percorso}\nGestionale: {c.get('url', '-')} "
              f"({c.get('nome_gestionale') or 'non abbinato'})\nImpronta: {c.get('impronta') or '-'}"
              f"\nIn coda: {l.in_coda()}\nPIN impostato: {'sì' if Accesso(archivio).ha_pin() else 'no'}")


if __name__ == "__main__":
    main()
