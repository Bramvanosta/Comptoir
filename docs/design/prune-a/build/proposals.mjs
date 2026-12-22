// Proposals to discuss with Bram before they go into the reference or the ideas: each one drawn apart, with its
// note, on the canvas page "À discuter", shown only while it holds one. Rows: [file, title, build, note, width, height].
// The last ones, where a recipe's allergens and values live, went into milestone AL on 2026-12-04 (screens-al.mjs).
import { RC3_2_PROPOSALS } from "./proposals-rc3-2.mjs";
import { RC5_PROPOSALS } from "./proposals-rc5.mjs";
import { RC3_PROPOSALS } from "./proposals-rc3.mjs";
import { RC3_3_PROPOSALS } from "./proposals-rc3-3.mjs";
import { CPT20_PROPOSALS } from "./proposals-cpt20.mjs";
import { CPT35_PROPOSALS } from "./proposals-cpt35.mjs";
import { CPT36_PROPOSALS } from "./proposals-cpt36.mjs";

export const PROPOSALS = [
  ...RC3_3_PROPOSALS,
  ...RC3_2_PROPOSALS,
  ...CPT36_PROPOSALS,
  ...CPT35_PROPOSALS,
  ...CPT20_PROPOSALS,
  ...RC5_PROPOSALS,
  ...RC3_PROPOSALS,
];
