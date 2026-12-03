import { fileURLToPath } from "node:url";
import { buildTargets } from "@comptoir/tooling/build-target";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import { productNamePlugin } from "./product-name.ts";

// The targets of the JavaScript and of the CSS, derived from the one target of the interface: the
// browserslist of the root package.json.
const targets = buildTargets(fileURLToPath(new URL("../..", import.meta.url)));

// The stage of the screens: a page of this package beside the one of the application, which the
// component tests of the screens open (src/testing/stage.ts). `pnpm check:component` and
// `pnpm component:native` build it beside the full output of the checks, never into `dist`, the
// folder the desktop application bundles, and serve the built files to the tests.
export default defineConfig({
  root: fileURLToPath(new URL("./src/testing/stage", import.meta.url)),
  plugins: [react(), productNamePlugin()],
  build: {
    ...targets,
    outDir: fileURLToPath(new URL("../../node_modules/.comptoir/stage", import.meta.url)),
    // The folder is outside the root of the page, so Vite empties it only when told to.
    emptyOutDir: true,
  },
});
