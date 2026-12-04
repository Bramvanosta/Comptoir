// Every screen of the reference, milestone by milestone: M1 (and what of M2 and M3 was drawn with it) in
// screens.mjs, the later milestones ahead of their tickets in screens-<milestone>.mjs.
import { SCREENS } from "./screens.mjs";
import { SCREENS_M2 } from "./screens-m2.mjs";
import { SCREENS_M3 } from "./screens-m3.mjs";
import { SCREENS_S } from "./screens-s.mjs";
import { SCREENS_M4 } from "./screens-m4.mjs";
import { SCREENS_M5 } from "./screens-m5.mjs";
import { SCREENS_MOBILE } from "./screens-mobile.mjs";
import { IDEAS_LABO } from "./ideas-labo.mjs";

// in the order Bram decided on 2026-12-03 (decisions.md, "The order of the milestones after M1"); the allergens,
// first drawn as an idea, belong to milestone AL
export const MILESTONES = ["M1", "M2", "M3", "M4", "AL", "M5", "S", "Mobile"];
export const IS_AL = (key) => key.startsWith("Labo-allergenes");
const AL = IDEAS_LABO.filter((r) => IS_AL(r[0])).map(([k, , t, b]) => [k, "Allergènes", t.replace(/, idée$/, ", proposé"), b, "AL"]);
const rows = [...SCREENS, ...SCREENS_M2, ...SCREENS_M3, ...SCREENS_S, ...SCREENS_M4, ...SCREENS_M5, ...SCREENS_MOBILE, ...AL]
  .map(([key, area, title, build, milestone = "M1"]) => [key, area, title, build, milestone]);
// in the order of the milestones, each milestone's screens in the order they were written
export const REFERENCE = MILESTONES.flatMap((m) => rows.filter((r) => r[4] === m));
