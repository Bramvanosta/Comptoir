import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { productNamePlugin } from "../product-name.ts";
import { NOT_ANSWERED_MESSAGE } from "./api/desktop-client.ts";
import { PRODUCT_NAME } from "./product-name.ts";
import { catalog } from "./texts/catalog.ts";

const CONFIGURATION = fileURLToPath(new URL("../../../src-tauri/tauri.conf.json", import.meta.url));

async function productNameOfTheConfiguration(): Promise<unknown> {
  const configuration: unknown = JSON.parse(await readFile(CONFIGURATION, "utf8"));
  return typeof configuration === "object" &&
    configuration !== null &&
    "productName" in configuration
    ? configuration.productName
    : undefined;
}

describe("the product name of the interface", () => {
  it("is productName of the configuration of the desktop application", async () => {
    expect(PRODUCT_NAME).toBe(await productNameOfTheConfiguration());
  });

  it("is the one the texts that name the application say", () => {
    expect(catalog.productName).toBe(PRODUCT_NAME);
    expect(catalog.recipes.creation.unreachable.startsWith(`${PRODUCT_NAME} ne répond pas.`)).toBe(
      true,
    );
    expect(NOT_ANSWERED_MESSAGE.startsWith(`${PRODUCT_NAME} n'a pas pu répondre`)).toBe(true);
  });
});

describe("the plugin of Vite for the product name", () => {
  const plugin = productNamePlugin();

  it("writes it in the title of a page", () => {
    expect(plugin.transformIndexHtml("<title>%PRODUCT_NAME%</title>")).toBe(
      `<title>${PRODUCT_NAME}</title>`,
    );
  });

  it("gives the interface the configuration reduced to its productName, with or without a query", () => {
    const reduced = JSON.stringify({ productName: PRODUCT_NAME });

    expect(plugin.load(CONFIGURATION)).toBe(reduced);
    expect(plugin.load(`${CONFIGURATION}?import`)).toBe(reduced);
    expect(
      plugin.load(fileURLToPath(new URL("./product-name.ts", import.meta.url))),
    ).toBeUndefined();
  });
});
