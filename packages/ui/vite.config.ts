import { fileURLToPath } from "node:url";
import { buildTargets } from "@comptoir/tooling/build-target";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// The targets of the JavaScript and of the CSS, derived from the one target of the interface: the
// browserslist of the root package.json.
const targets = buildTargets(fileURLToPath(new URL("../..", import.meta.url)));

// The gallery of the components: a page of this package alone, which no application ships.
// `pnpm gallery` serves it for a person; `pnpm check:component` builds it into `dist/gallery`
// (ignored by git) and serves the built files to the component tests.
export default defineConfig({
  root: fileURLToPath(new URL("./gallery", import.meta.url)),
  plugins: [react()],
  build: {
    ...targets,
    outDir: fileURLToPath(new URL("./dist/gallery", import.meta.url)),
    // The folder is outside the root of the page, so Vite empties it only when told to.
    emptyOutDir: true,
  },
});
