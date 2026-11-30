/* ******************************************************
 * Progetto:    Presenze Associazione
 * Autore:      Bartolomeo Santoro aka IZ0BEC
 * Email:       info@iz0bec.info
 * Descrizione: Piccoli aiuti dell'app web (la pagina funziona anche senza): ricerca nel foglio
 *              presenze, ora locale del browser, conferma della convalida, scorrimento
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
});
