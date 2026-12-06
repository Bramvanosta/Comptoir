/*
 * The check of the start of the interface, a classic script run before the script of the
 * application, in JavaScript the WebKit of Safari 11.1 runs: on a WebKit that cannot run the
 * interface (High Sierra without the update of Safari 13.1.2, or a feature the bundle misses), the
 * window would stay blank. It keeps the errors of the page and, when the interface has drawn
 * nothing after a few seconds, writes them in the window with what the WebKit offers, so that the
 * cause can be read and sent.
 */
(() => {
  const errors = [];
  const keep = (text) => {
    if (errors.length < 20) {
      errors.push(String(text));
    }
  };
  // What a thrown value says: its stack, else its message, else itself.
  const said = (value) => {
    if (value === null || typeof value !== "object") {
      return String(value);
    }
    return value.stack || value.message || String(value);
  };
  window.addEventListener("error", (event) => {
    const where = event.filename ? ` (${event.filename}:${event.lineno}:${event.colno})` : "";
    const thrown = event.error === undefined ? "" : `\n${said(event.error)}`;
    keep(`${event.message || "Erreur"}${where}${thrown}`);
  });
  // A script or a stylesheet that fails to load: its event does not bubble, so it is caught on the
  // way down.
  window.addEventListener(
    "error",
    (event) => {
      const target = event.target;
      if (target !== window && target !== null && (target.src || target.href)) {
        keep(`Chargement refusé : ${target.src || target.href}`);
      }
    },
    true,
  );
  window.addEventListener("unhandledrejection", (event) => {
    keep(`Promesse rejetée : ${said(event.reason)}`);
  });
  const consoleError = window.console.error;
  window.console.error = (...parts) => {
    keep(`console.error : ${parts.map(said).join(" ")}`);
    return consoleError.apply(window.console, parts);
  };
  const has = (present) => (present ? "oui" : "non");
  window.setTimeout(() => {
    const root = document.getElementById("root");
    if (root === null || root.childNodes.length > 0) {
      return;
    }
    const lines = [
      "Comptoir n'a pas pu afficher son interface.",
      "",
      `Adresse : ${window.location.href}`,
      `Navigateur : ${window.navigator.userAgent}`,
      `ResizeObserver (Safari 13.1) : ${has(typeof window.ResizeObserver === "function")}`,
      `String.prototype.replaceAll (Safari 13.1) : ${has(typeof String.prototype.replaceAll === "function")}`,
      `Promise.allSettled (Safari 13) : ${has(typeof Promise.allSettled === "function")}`,
      `Modules : ${has("noModule" in document.createElement("script"))}`,
      `Script de l'application lancé : ${has(document.documentElement.hasAttribute("data-application-ran"))}`,
      `Feuilles de style : ${document.styleSheets.length}`,
      "",
      errors.length === 0 ? "Aucune erreur relevée." : "Erreurs :",
    ].concat(errors);
    const report = document.createElement("pre");
    report.setAttribute(
      "style",
      "margin:24px;white-space:pre-wrap;font:12px/1.5 Menlo,monospace;color:#2a1d2e;-webkit-user-select:text;user-select:text",
    );
    report.textContent = lines.join("\n");
    root.appendChild(report);
  }, 6000);
})();
