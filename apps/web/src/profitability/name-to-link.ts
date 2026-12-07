/**
 * The state Appareils is opened with from the cost of a recipe (CPT-14.3): the name a step holds
 * without an appliance, which "Relier" asks to link.
 */
export const NAME_TO_LINK = (name: string) => ({ nameToLink: name });

/** The name to link Appareils was opened with, from the state of its path. */
export function nameToLinkIn(state: unknown): string | undefined {
  if (typeof state !== "object" || state === null || !("nameToLink" in state)) {
    return undefined;
  }
  const { nameToLink } = state;
  return typeof nameToLink === "string" ? nameToLink : undefined;
}
