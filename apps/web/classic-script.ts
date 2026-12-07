import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import type { Plugin } from "vite";

// What the WebKit of High Sierra lacks, written at the top of the script, before the application.
const POLYFILLS = fileURLToPath(new URL("./polyfills.js", import.meta.url));

// The script of the application, as Vite writes it in the page: a module, fetched in CORS mode.
const MODULE_SCRIPT = /<script type="module" crossorigin src="([^"]+)"><\/script>/gu;
// The stylesheet, which Vite also asks for in CORS mode.
const CROSS_ORIGIN_STYLESHEET = /<link rel="stylesheet" crossorigin href=/gu;

/**
 * A plugin of Vite that ships the application as one classic script, run after the page is read
 * (`defer`, as a module would be), rather than as a module.
 *
 * The WebKit of macOS High Sierra refuses to load a module from the `tauri://` scheme of the
 * desktop application: the window stays blank, while the classic script of the page
 * (public/startup-check.js) and the stylesheet load. That WebKit is the one of Safari 11.1, whatever
 * version of Safari is installed: what it lacks of what the interface calls (polyfills.js) is
 * written at the top of the script. Only the build is concerned, and not the
 * one of the journeys (`--mode journeys`), which loads a second chunk and runs in a recent browser.
 */
export const classicScriptPlugin = (): Plugin => ({
  name: "comptoir-classic-script",
  apply: (_config, { command, mode }) => command === "build" && mode !== "journeys",
  config: () => ({
    build: {
      // One stylesheet beside the script: else Vite writes the styles from the script, in a
      // `<style>` that the policy of the window (`style-src 'self'`) refuses.
      cssCodeSplit: false,
      // The polyfill of the preloading of modules has nothing to preload in one classic script.
      modulePreload: { polyfill: false },
      rolldownOptions: { output: { format: "iife", postBanner: readFileSync(POLYFILLS, "utf8") } },
    },
  }),
  transformIndexHtml: {
    order: "post",
    handler: (html) => {
      const page = html
        .replaceAll(MODULE_SCRIPT, '<script defer src="$1"></script>')
        .replaceAll(CROSS_ORIGIN_STYLESHEET, '<link rel="stylesheet" href=');
      if (page.includes('type="module"')) {
        throw new Error("The page still loads a module: Vite changed how it writes the script.");
      }
      return page;
    },
  },
});
