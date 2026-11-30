# ******************************************************
# * Progetto:    Presenze Associazione
# * Autore:      Bartolomeo Santoro aka IZ0BEC
# * Email:       info@iz0bec.info
# * Descrizione: Immagine container dell'app web delle presenze (HTTPS sulla porta 8443, dati in /dati)
# * Licenza:     CC0 1.0 Universal (pubblico dominio)
# * SPDX-License-Identifier: CC0-1.0
# ******************************************************
FROM python:3.13-slim

LABEL org.opencontainers.image.title="presenze-web" \
      org.opencontainers.image.description="Presenze per Gestione Associazione: timbrature e foglio presenze delle riunioni da smartphone" \
      org.opencontainers.image.source="https://github.com/iz0bec/presenze-associazione" \
      org.opencontainers.image.licenses="CC0-1.0"

ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1 \
    PRESENZE_CARTELLA=/dati PRESENZE_HOST=0.0.0.0 PRESENZE_PORTA=8443

WORKDIR /app
COPY pyproject.toml README.md ./
COPY presenze_web ./presenze_web
RUN pip install --no-cache-dir . \
 && useradd --system --uid 10001 --home-dir /dati presenze \
 && mkdir -p /dati && chown presenze /dati

USER presenze
VOLUME ["/dati"]
EXPOSE 8443
HEALTHCHECK --interval=60s --timeout=5s \
  CMD python -c "import os,ssl,urllib.request as u; s='http' if os.environ.get('PRESENZE_TLS')=='no' else 'https'; u.urlopen(f'{s}://127.0.0.1:8443/salute', context=ssl._create_unverified_context(), timeout=4)"
CMD ["presenze-web", "avvia"]
