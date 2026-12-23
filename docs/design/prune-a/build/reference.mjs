// Every screen of the reference, milestone by milestone: M1 (and what of M2 and M3 was drawn with it) in
// screens.mjs, the later milestones ahead of their tickets in screens-<milestone>.mjs.
import { SCREENS } from "./screens.mjs";
import { SCREENS_M2 } from "./screens-m2.mjs";
import { SCREENS_M3 } from "./screens-m3.mjs";
import { SCREENS_S } from "./screens-s.mjs";
import { SCREENS_M4 } from "./screens-m4.mjs";
import { SCREENS_M5 } from "./screens-m5.mjs";
import { SCREENS_MOBILE } from "./screens-mobile.mjs";
import { SCREENS_AL } from "./screens-al.mjs";
import { VENUE_LOGO } from "./venue-logo.mjs";

// the row "Logo et couleur" of Réglages and its popover, validated by Bram on 2026-12-23 (CPT-27.25)
const SCREENS_VENUE_LOGO = VENUE_LOGO.rows.map(([key, title, build]) => [key, "Réglages", title, build, "M4"]);

// in the order Bram decided on 2026-12-03 (decisions.md, "The order of the milestones after M1"); the allergens and
// the nutrition values, first drawn as ideas, belong to milestone AL
export const MILESTONES = ["M1", "M2", "M3", "M4", "AL", "M5", "S", "Mobile"];
const rows = [...SCREENS, ...SCREENS_M2, ...SCREENS_M3, ...SCREENS_S, ...SCREENS_M4, ...SCREENS_VENUE_LOGO, ...SCREENS_M5, ...SCREENS_MOBILE, ...SCREENS_AL]
  .map(([key, area, title, build, milestone = "M1"]) => [key, area, title, build, milestone]);
// in the order of the milestones, each milestone's screens in the order they were written
export const REFERENCE = MILESTONES.flatMap((m) => rows.filter((r) => r[4] === m));
