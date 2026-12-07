/*
 * What the interface calls that the WebKit of macOS High Sierra lacks (Safari 11.1, which the
 * windows of an application use there whatever version of Safari is installed). The build writes
 * this file at the top of the script of the application (apps/web/classic-script.ts), as it is: it
 * is written in the JavaScript of Safari 11.1, and each function is installed only where it is
 * missing, so a recent WebKit keeps its own. The check of the bundle reads these installations
 * (`checkForPolyfills` of es-check), which they must keep the form of: `if (!X.y)` followed by one
 * `Object.defineProperty(X, "y", …)`.
 */

if (!Array.prototype.flat)
  Object.defineProperty(Array.prototype, "flat", {
    configurable: true,
    writable: true,
    value: function flat(depth) {
      const levels = depth === undefined ? 1 : Number(depth);
      const flatten = (items, level) =>
        items.reduce(
          (flat, item) =>
            flat.concat(Array.isArray(item) && level > 0 ? flatten(item, level - 1) : [item]),
          [],
        );
      return flatten(this, levels);
    },
  });

if (!Array.prototype.flatMap)
  Object.defineProperty(Array.prototype, "flatMap", {
    configurable: true,
    writable: true,
    value: function flatMap(callback, thisArgument) {
      return Array.prototype.map.call(this, callback, thisArgument).flat(1);
    },
  });

if (!Object.fromEntries)
  Object.defineProperty(Object, "fromEntries", {
    configurable: true,
    writable: true,
    value: function fromEntries(entries) {
      const object = {};
      for (const [key, value] of entries) {
        object[key] = value;
      }
      return object;
    },
  });

if (!Promise.allSettled)
  Object.defineProperty(Promise, "allSettled", {
    configurable: true,
    writable: true,
    value: function allSettled(promises) {
      return Promise.all(
        Array.from(promises, (promise) =>
          Promise.resolve(promise).then(
            (value) => ({ status: "fulfilled", value }),
            (reason) => ({ status: "rejected", reason }),
          ),
        ),
      );
    },
  });

if (!String.prototype.replaceAll)
  Object.defineProperty(String.prototype, "replaceAll", {
    configurable: true,
    writable: true,
    value: function replaceAll(searched, replacement) {
      if (searched instanceof RegExp) {
        if (!searched.global) {
          throw new TypeError("replaceAll must be called with a global RegExp");
        }
        return String(this).replace(searched, replacement);
      }
      const escaped = String(searched).replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      return String(this).replace(new RegExp(escaped, "g"), replacement);
    },
  });

if (!window.queueMicrotask)
  Object.defineProperty(window, "queueMicrotask", {
    configurable: true,
    writable: true,
    value: function queueMicrotask(callback) {
      Promise.resolve()
        .then(callback)
        .catch((error) =>
          setTimeout(() => {
            throw error;
          }, 0),
        );
    },
  });

// The plural rules of i18next: without them it takes one for 1 alone, where French takes one for 0
// and 1. Cardinal and ordinal; a language other than French takes one for 1 alone.
if (!Intl.PluralRules)
  Object.defineProperty(Intl, "PluralRules", {
    configurable: true,
    writable: true,
    value: function PluralRules(locales, options) {
      const locale = String([].concat(locales === undefined ? [] : locales)[0] || "fr");
      const type = options && options.type === "ordinal" ? "ordinal" : "cardinal";
      const isFrench = locale.toLowerCase().split(/[-_]/)[0] === "fr";
      return {
        select: (count) => {
          const number = Math.abs(Number(count));
          const isOne = type === "cardinal" && isFrench ? number < 2 : number === 1;
          return isOne ? "one" : "other";
        },
        resolvedOptions: () => ({ locale, type, pluralCategories: ["one", "other"] }),
      };
    },
  });
