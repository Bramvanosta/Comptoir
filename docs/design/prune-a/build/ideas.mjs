// The ideas of docs/product/catalog.md that no milestone carries yet, drawn to judge them, apart from the
// reference: the second page of the viewer and the page "idees" of the canvas. Nothing here is decided.
import { IDEAS_VENTE } from "./ideas-vente.mjs";
import { IDEAS_LABO } from "./ideas-labo.mjs";
import { IDEAS_PILOTAGE } from "./ideas-pilotage.mjs";
// the allergens and the nutrition values left the ideas for milestone AL (reference.mjs)

export const FAMILIES = ["Vente", "Labo et conformité", "Coûts et pilotage"];
const rows = [...IDEAS_VENTE, ...IDEAS_LABO, ...IDEAS_PILOTAGE];
export const IDEAS = FAMILIES.flatMap((f) => rows.filter((r) => r[4] === f));
