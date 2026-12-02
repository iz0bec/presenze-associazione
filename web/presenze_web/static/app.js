/* ******************************************************
 * Progetto:    Presenze Associazione
 * Autore:      Bartolomeo Santoro aka IZ0BEC
 * Email:       info@iz0bec.info
 * Descrizione: Piccoli aiuti dell'app web (la pagina funziona anche senza): ricerca nel foglio
 *              presenze, ora locale del browser, conferma della convalida, scorrimento, lettura
 *              del QR del badge con la fotocamera (BarcodeDetector o jsQR)
 * Licenza:     CC0 1.0 Universal (pubblico dominio)
 * SPDX-License-Identifier: CC0-1.0
 * ****************************************************** */
"use strict";
document.addEventListener("DOMContentLoaded", () => {
  // ricerca nell'elenco degli aventi diritto (ricordata mentre si segnano le presenze)
  document.querySelectorAll("[data-cerca]").forEach((campo) => {
    const elenco = document.querySelector(campo.dataset.cerca);
    const chiave = "cerca:" + location.pathname;
    const filtra = () => {
      const t = campo.value.trim().toLowerCase();
      try { sessionStorage.setItem(chiave, campo.value); } catch (e) { /* privato */ }
      elenco.querySelectorAll("li[data-testo]").forEach((li) => { li.hidden = t !== "" && !li.dataset.testo.includes(t); });
    };
    try { campo.value = sessionStorage.getItem(chiave) || ""; } catch (e) { /* privato */ }
    campo.addEventListener("input", filtra);
    filtra();
  });
  // «ora diversa»: il browser manda l'ora nel proprio fuso (secondi Unix)
  document.querySelectorAll("[data-timbra]").forEach((modulo) => {
    const spunta = modulo.querySelector("[data-altra-ora]");
    const ora = modulo.querySelector("[data-ora]");
    const aggiorna = () => { ora.disabled = !spunta.checked; if (spunta.checked && !ora.value) { const d = new Date(); ora.value = String(d.getHours()).padStart(2, "0") + ":" + String(d.getMinutes()).padStart(2, "0"); } };
    spunta.addEventListener("change", aggiorna);
    aggiorna();
    modulo.addEventListener("submit", () => {
      const campo = modulo.querySelector("[name=momento]");
      campo.value = "";
      if (spunta.checked && /^\d{2}:\d{2}$/.test(ora.value)) {
        const [h, m] = ora.value.split(":").map(Number);
        const d = new Date(); d.setHours(h, m, 0, 0);
        campo.value = String(Math.floor(d.getTime() / 1000));
      }
    });
  });
  document.querySelectorAll("[data-conferma]").forEach((modulo) => {
    modulo.addEventListener("submit", (e) => { if (!confirm(modulo.dataset.conferma)) e.preventDefault(); });
  });
  // un solo invio per modulo (doppio tocco sullo smartphone)
  document.querySelectorAll("form").forEach((modulo) => {
    modulo.addEventListener("submit", (e) => {
      if (e.defaultPrevented) return;
      if (modulo.dataset.inviato) { e.preventDefault(); return; }
      modulo.dataset.inviato = "1";
    });
  });
  // QR del badge con la fotocamera: il codice letto va nel campo e si timbra in automatico.
  // BarcodeDetector del browser se legge i QR, altrimenti jsQR (static/jsQR.js, caricato qui).
  document.querySelectorAll("[data-leggi-qr]").forEach((pulsante) => {
    const modulo = pulsante.closest("form");
    const riquadro = modulo.querySelector("[data-riquadro-qr]");
    const video = riquadro.querySelector("video");
    const esito = riquadro.querySelector("[data-esito-qr]");
    let stato = null;
    const ferma = () => {
      if (!stato) return;
      stato.fermo = true;
      if (stato.flusso) stato.flusso.getTracks().forEach((t) => t.stop());
      riquadro.hidden = true;
      stato = null;
    };
    const jsqr = () => new Promise((fatto) => {
      if (window.jsQR) return fatto();
      const s = document.createElement("script");
      s.src = pulsante.dataset.jsqr;
      s.onload = () => fatto();
      document.head.appendChild(s);
    });
    const rivelatore = async () => {
      if ("BarcodeDetector" in window) {
        try {
          if ((await BarcodeDetector.getSupportedFormats()).includes("qr_code")) {
            return new BarcodeDetector({ formats: ["qr_code"] });
          }
        } catch (e) { /* si usa jsQR */ }
      }
      await jsqr();
      return null;
    };
    pulsante.addEventListener("click", async () => {
      if (stato) return ferma();
      riquadro.hidden = false;
      if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
        esito.textContent = "Fotocamera non disponibile (serve HTTPS).";
        return;
      }
      const mio = { fermo: false, flusso: null };
      stato = mio;
      const r = await rivelatore();
      try {
        mio.flusso = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment" }, audio: false });
      } catch (e) {
        esito.textContent = "Fotocamera non disponibile o permesso negato.";
        return;
      }
      if (mio.fermo) return ferma();
      video.srcObject = mio.flusso;
      esito.textContent = "Cerco il QR… tienilo dentro il riquadro, a 15-30 cm dalla fotocamera.";
      const tela = document.createElement("canvas");
      const ctx = tela.getContext("2d", { willReadFrequently: true });
      const letto = (testo) => {
        ferma();
        modulo.querySelector("[name=badge]").value = testo;
        modulo.requestSubmit(modulo.querySelector("button[value=automatico]"));
      };
      const giro = async () => {
        if (mio.fermo) return;
        if (video.readyState >= 2 && video.videoWidth) {
          if (r) {
            try {
              const codici = await r.detect(video);
              if (codici.length) return letto(codici[0].rawValue);
            } catch (e) { /* fotogramma non leggibile */ }
          } else {
            tela.width = video.videoWidth;
            tela.height = video.videoHeight;
            ctx.drawImage(video, 0, 0);
            const img = ctx.getImageData(0, 0, tela.width, tela.height);
            const q = window.jsQR(img.data, img.width, img.height, { inversionAttempts: "dontInvert" });
            if (q && q.data) return letto(q.data);
          }
        }
        requestAnimationFrame(giro);
      };
      requestAnimationFrame(giro);
    });
  });
});
