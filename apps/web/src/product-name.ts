import configuration from "../../../src-tauri/tauri.conf.json" with { type: "json" };

/**
 * The name of the application, `productName` of the configuration of the desktop application, the
 * one place it is written. Imported rather than defined by the configuration of Vite, so that every
 * runner reads it the same way: the build, the dev server, Vitest and the component tests in Node.
 */
export const PRODUCT_NAME: string = configuration.productName;
