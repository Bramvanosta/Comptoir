import { fileURLToPath } from "node:url";
import { PRODUCT_NAME } from "./src/product-name.ts";

// The configuration of the desktop application, which src/product-name.ts imports.
const CONFIGURATION = fileURLToPath(new URL("../../src-tauri/tauri.conf.json", import.meta.url));
// Where a page writes the product name, in its title.
const PLACEHOLDER = "%PRODUCT_NAME%";

const escapedForHtml = (text: string) =>
  text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");

/**
 * A plugin of Vite for the product name, `productName` of the configuration of the desktop
 * application (src/product-name.ts), in the build and in the dev server: it writes the name where
 * a page says `%PRODUCT_NAME%`, and gives the interface that configuration reduced to its
 * `productName`, so that the rest of it (the identifier, the policy of the window) is not shipped
 * with the page.
 */
export const productNamePlugin = () => ({
  name: "comptoir-product-name",
  // The dev server may follow the path with a query (`?import`).
  load: (id: string) =>
    id.split("?")[0] === CONFIGURATION ? JSON.stringify({ productName: PRODUCT_NAME }) : undefined,
  transformIndexHtml: (html: string) => html.replaceAll(PLACEHOLDER, escapedForHtml(PRODUCT_NAME)),
});
