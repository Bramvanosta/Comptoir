import type { CountedParts } from "../api/bindings.ts";

// Examples: the parts a cost counts as the screens ask the core for them.

/** Every part counted: what a station that chose nothing counts. */
export const COUNTING_EVERY_PART: CountedParts = { labour: true, energy: true, workshop: true };

/** Labour left out, the energy and the share of the workshop counted. */
export const COUNTING_NO_LABOUR: CountedParts = { labour: false, energy: true, workshop: true };
