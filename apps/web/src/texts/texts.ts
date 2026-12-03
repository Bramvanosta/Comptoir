import i18next from "i18next";
import { initReactI18next } from "react-i18next";
import { catalog } from "./catalog.ts";

const LANGUAGE = "fr";
const NAMESPACE = "translation";

// Gives the keys of the catalog to `t`, so that the type check refuses any other key, also when
// the call brings a default text. The lint refuses a text written between the tags of a component
// (`noJsxLiterals` in biome.json); nothing refuses one written in an attribute or as a string in
// braces, which the review looks for.
declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: typeof NAMESPACE;
    resources: { [NAMESPACE]: typeof catalog };
    strictKeyChecks: true;
  }
}

/** Loads the catalog, before the first component is rendered. */
export async function loadTexts(): Promise<void> {
  await i18next.use(initReactI18next).init({
    lng: LANGUAGE,
    defaultNS: NAMESPACE,
    resources: { [LANGUAGE]: { [NAMESPACE]: catalog } },
    // React escapes what it renders: escaping a second time would show the entities.
    interpolation: { escapeValue: false },
  });
}
