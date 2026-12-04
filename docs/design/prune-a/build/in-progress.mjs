// Mockups being redrawn with Bram, on the canvas page "En cours" while it holds one: each block is a set of
// screens that will replace those of a milestone once Bram confirms it. Rows: [file, title, build, note].
import { FORECAST_NEXT } from "./screens-m4-next.mjs";

export const IN_PROGRESS = [
  { id: "m4", title: "M4, le prévisionnel refait depuis un tableur",
    intro: "Le prévisionnel redessiné le 4 déc. 2026 à partir d'un prévisionnel fait sur tableur : chaque vente prévue comme elle se vend, le calendrier des jours ouverts, les charges de l'année et du démarrage, les investissements et leur financement, les cotisations, trois ans. Il remplacera les écrans M4 de la page Jalons suivants une fois confirmé. Exemple fictif, sans TVA.",
    rows: FORECAST_NEXT },
];
