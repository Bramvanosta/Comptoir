import { fileURLToPath } from "node:url";
import { buildTargets } from "@comptoir/tooling/build-target";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { classicScriptPlugin } from "./classic-script.ts";
import { productNamePlugin } from "./product-name.ts";

// The targets of the JavaScript and of the CSS, derived from the one target of the interface: the
// browserslist of the root package.json.
const targets = buildTargets(fileURLToPath(new URL("../..", import.meta.url)));

// The build writes `dist`, the folder the desktop application bundles (`frontendDist` of
// src-tauri/tauri.conf.json): the page at its root and, under `assets`, files named after their
// content.
export default defineConfig({
  plugins: [react(), productNamePlugin(), classicScriptPlugin()],
  build: { ...targets },
});
