/**
 * What a page leaves in the state of the location of a technical sheet it opens to print it: the
 * sheet prints once it shows, as its button "Imprimer" does (CPT-25.27).
 */
export const PRINT_ASKED = { printAsked: true } as const;

/** Whether the location was opened to print its sheet. */
export function asksThePrint(state: unknown): boolean {
  return typeof state === "object" && state !== null && "printAsked" in state;
}
