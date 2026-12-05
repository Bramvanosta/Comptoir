// The longest texts the core reads, in UTF-16 code units as `maxLength` counts them, so that a
// field never holds a text the core would refuse unread: each its longest and 80 for the spaces
// the core trims and makes one. A name of 120 characters, the name of a pack of 60, the noun of a
// piece of a yield of 40, the note of a component of 120, the text of a step of 2000, the brand,
// the range and the label of an offer of 60, its note of 120 and its link of 2000.
export const LONGEST_NAME = 200;
export const LONGEST_PACK_NAME = 140;
export const LONGEST_NOUN = 120;
export const LONGEST_NOTE = 200;
export const LONGEST_STEP_TEXT = 2080;
export const LONGEST_OFFER_DETAIL = 140;
export const LONGEST_OFFER_NOTE = 200;
export const LONGEST_LINK = 2080;
