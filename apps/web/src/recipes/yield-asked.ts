/**
 * What the technical sheet leaves in the state of the location of the editing of its recipe when
 * "Saisir" asks for the weight of a piece after baking (CPT-26.7, `AL-M1-colonne`): the form of the
 * yield opens once the page shows, as "Imprimer" does for a sheet asked to print (AL, choice 13).
 */
export const YIELD_ASKED = { yieldAsked: true } as const;

/** Whether the location was opened to type the yield of its recipe. */
export function asksTheYield(state: unknown): boolean {
  return typeof state === "object" && state !== null && "yieldAsked" in state;
}
