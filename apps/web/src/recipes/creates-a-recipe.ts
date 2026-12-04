/**
 * The state the list of recipes is opened with to show the creation of a recipe at once:
 * "Nouvelle recette" (⌘N) in the menu Fichier, from any screen.
 */
export const CREATES_A_RECIPE = { createsARecipe: true } as const;

/** Whether the state the list was opened with asks for the creation of a recipe. */
export function asksTheCreation(state: unknown): boolean {
  return typeof state === "object" && state !== null && "createsARecipe" in state;
}
