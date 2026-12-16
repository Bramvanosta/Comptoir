import type {
  CountedParts,
  ShownFullCost,
  ShownFullCostPart,
  ShownTimeOfTheSteps,
  StepCostOnItsPage,
  StepCostsOnItsPage,
  StepOnItsPage,
} from "../api/bindings.ts";
import { aStep } from "./recipe-builder.ts";
import { DARK_CHOCOLATE, FIFTY } from "./variants-of-the-mockup.ts";

// Examples: the full costs of the fictional tart and entremets of the mockups of M2
// (Recette-edition, Recette-sans-main-oeuvre, Recette-reglage-manquant, Recette-etape-inconnu),
// written as the core writes them, a space that never breaks before "€" and "%".

/** A figure as the core writes it: a space that never breaks before `€` and `%`. */
export const written = (text: string): string => text.replaceAll(" €", " €").replaceAll(" %", " %");

const part = (
  kind: ShownFullCostPart["part"],
  label: string,
  detail: string,
  value: string,
  share: readonly [shown: string, start: string, width: string] | null,
  { isCounted = true, isIncomplete = false } = {},
): ShownFullCostPart => ({
  part: kind,
  labelShown: label,
  detailShown: written(detail),
  valueShown: written(value),
  isCounted,
  isIncomplete,
  share:
    share === null
      ? null
      : { shown: written(share[0]), drawnStart: share[1], drawnWidth: share[2] },
});

/** The parts a full cost counts, as it echoes them, and what it says they leave out. */
type CountedOn = Pick<ShownFullCost, "countedParts" | "leftOutShown">;

/** Every part counted: what a station that chose nothing counts. */
export const EVERY_PART_COUNTED: CountedOn = {
  countedParts: { labour: true, energy: true, workshop: true },
  leftOutShown: null,
};

/** Labour left out, the energy and the share of the workshop counted. */
export const LABOUR_LEFT_OUT: CountedOn = {
  countedParts: { labour: false, energy: true, workshop: true },
  leftOutShown: "sans main d'oeuvre",
};

/** A complete full cost of a recipe, per piece, of the parts counted. */
function complete(
  recipeId: string,
  counted: CountedOn,
  amount: string,
  batch: string,
  parts: readonly ShownFullCostPart[],
  sharesShown: string,
): ShownFullCost {
  return {
    recipeId,
    ...counted,
    costShown: written(amount),
    amountShown: written(amount),
    perShown: "par pièce",
    batchShown: written(batch),
    yieldShown: "12 pièces",
    batchSaid: written(`${batch} la fournée de 12 pièces, avant les coûts de chaque canal.`),
    isIncomplete: false,
    parts: [...parts],
    sharesShown: written(sharesShown),
    totalLabelShown: "Par pièce",
    missing: [],
    atLeastSaid: null,
    incompleteSaid: null,
    causes: [],
  };
}

/** The full cost of the tart with labour, 3,74 € a piece (Recette-edition). */
export function fullCostOfTheTart(recipeId: string): ShownFullCost {
  return complete(
    recipeId,
    EVERY_PART_COUNTED,
    "3,74 €",
    "44,93 €",
    [
      part("material", "Matière", "9,60 € la fournée, au prix des offres retenues", "0,80 €", [
        "21 %",
        "0",
        "21.36",
      ]),
      part("labour", "Main d'oeuvre", "1 h 12 de travail à 20,00 € de l'heure", "2,00 €", [
        "53 %",
        "21.36",
        "53.42",
      ]),
      part("energy", "Énergie", "Four ventilé, Plaque à induction et Batteur mélangeur", "0,04 €", [
        "1 %",
        "74.78",
        "1.18",
      ]),
      part(
        "workshop",
        "Part de l'atelier",
        "1 h 12 à 9,00 € de l'heure, le coût de l'atelier",
        "0,90 €",
        ["24 %", "75.96", "24.04"],
      ),
    ],
    "Matière 21 %, Main d'oeuvre 53 %, Énergie 1 %, Part de l'atelier 24 %",
  );
}

/** The full cost of the tart without labour, 1,74 € a piece (Recette-sans-main-oeuvre). */
export function fullCostOfTheTartWithoutLabour(recipeId: string): ShownFullCost {
  return complete(
    recipeId,
    LABOUR_LEFT_OUT,
    "1,74 €",
    "20,93 €",
    [
      part("material", "Matière", "9,60 € la fournée, au prix des offres retenues", "0,80 €", [
        "46 %",
        "0",
        "45.87",
      ]),
      part("labour", "Main d'oeuvre", "1 h 12 de travail, hors du coût", "2,00 €", null, {
        isCounted: false,
      }),
      part("energy", "Énergie", "Four ventilé, Plaque à induction et Batteur mélangeur", "0,04 €", [
        "2 %",
        "45.87",
        "2.39",
      ]),
      part(
        "workshop",
        "Part de l'atelier",
        "1 h 12 à 9,00 € de l'heure, le coût de l'atelier",
        "0,90 €",
        ["52 %", "48.26", "51.74"],
      ),
    ],
    "Matière 46 %, Énergie 2 %, Part de l'atelier 52 %",
  );
}

/** The energy and the share of the workshop left out, labour counted. */
export const ENERGY_AND_WORKSHOP_LEFT_OUT: CountedOn = {
  countedParts: { labour: true, energy: false, workshop: false },
  leftOutShown: "sans énergie ni la part de l'atelier",
};

/**
 * The full cost of the tart with its energy and its share of the workshop left out, 2,80 € a
 * piece, as the core answers it on the example data (rc.2 counted parts).
 */
export function fullCostOfTheTartWithoutEnergyNorWorkshop(recipeId: string): ShownFullCost {
  return complete(
    recipeId,
    ENERGY_AND_WORKSHOP_LEFT_OUT,
    "2,80 €",
    "33,60 €",
    [
      part("material", "Matière", "9,60 € la fournée, au prix des offres retenues", "0,80 €", [
        "29 %",
        "0",
        "28.57",
      ]),
      part("labour", "Main d'oeuvre", "1 h 12 de travail à 20,00 € de l'heure", "2,00 €", [
        "71 %",
        "28.57",
        "71.43",
      ]),
      part(
        "energy",
        "Énergie",
        "Four ventilé, Plaque à induction et Batteur mélangeur, hors du coût",
        "0,04 €",
        null,
        { isCounted: false },
      ),
      part(
        "workshop",
        "Part de l'atelier",
        "1 h 12 à 9,00 € de l'heure, hors du coût",
        "0,90 €",
        null,
        { isCounted: false },
      ),
    ],
    "Matière 29 %, Main d'oeuvre 71 %",
  );
}

/** The full cost of the tart at a venue without a price of the kWh (Recette-reglage-manquant). */
export function fullCostOfTheTartWithoutAKwhPrice(recipeId: string): ShownFullCost {
  return {
    ...complete(
      recipeId,
      EVERY_PART_COUNTED,
      "3,70 €",
      "au moins 44,45 €",
      [
        part("material", "Matière", "9,60 € la fournée, au prix des offres retenues", "0,80 €", [
          "22 %",
          "0",
          "21.60",
        ]),
        part("labour", "Main d'oeuvre", "1 h 12 de travail à 20,00 € de l'heure", "2,00 €", [
          "54 %",
          "21.60",
          "54.07",
        ]),
        part("energy", "Énergie", "le prix du kWh manque", "0,00 €", ["0 %", "75.67", "0"], {
          isIncomplete: true,
        }),
        part("workshop", "Part de l'atelier", "1 h 12 à 9,00 € de l'heure", "0,90 €", [
          "24 %",
          "75.67",
          "24.33",
        ]),
      ],
      "Matière 22 %, Main d'oeuvre 54 %, Énergie 0 %, Part de l'atelier 24 %",
    ),
    costShown: written("au moins 3,70 €"),
    isIncomplete: true,
    totalLabelShown: "Au moins, par pièce",
    missing: [{ name: "Prix du kWh", saidShown: "réglage de l'établissement, non saisi" }],
    atLeastSaid: written("Au moins 3,70 € par pièce"),
    incompleteSaid: "Le prix du kWh manque : l'énergie de chaque recette n'est pas comptée.",
    causes: [
      {
        labelShown: "Prix du kWh",
        detailShown: "réglage de l'établissement, non saisi",
        action: { kind: "type_setting", setting: "kwh_price" },
      },
    ],
  };
}

/** The article of the purée de framboise of the entremets, which has no offer. */
export const RASPBERRY_PUREE = {
  id: "00000000-0000-4000-8000-0000000006b1",
  name: "Purée de framboise",
} as const;

/** The full cost of the entremets, its purée without an offer and its step 3 on "Four à sole". */
export function fullCostOfTheEntremets(recipeId: string): ShownFullCost {
  return {
    recipeId,
    ...EVERY_PART_COUNTED,
    costShown: written("au moins 16,65 €"),
    amountShown: written("16,65 €"),
    perShown: "par pièce",
    batchShown: written("au moins 33,30 €"),
    yieldShown: "2 pièces",
    batchSaid: written("au moins 33,30 € la fournée de 2 pièces, avant les coûts de chaque canal."),
    isIncomplete: true,
    parts: [
      part(
        "material",
        "Matière connue",
        "sans purée de framboise",
        "9,40 €",
        ["56 %", "0", "56.46"],
        {
          isIncomplete: true,
        },
      ),
      part("labour", "Main d'oeuvre", "30 min de travail à 20,00 € de l'heure", "5,00 €", [
        "30 %",
        "56.46",
        "30.03",
      ]),
      part(
        "energy",
        "Énergie",
        "sans l'étape 3, dont l'appareil est inconnu",
        "0,00 €",
        ["0 %", "86.49", "0"],
        { isIncomplete: true },
      ),
      part("workshop", "Part de l'atelier", "30 min à 9,00 € de l'heure", "2,25 €", [
        "14 %",
        "86.49",
        "13.51",
      ]),
    ],
    sharesShown: written("Matière 56 %, Main d'oeuvre 30 %, Énergie 0 %, Part de l'atelier 14 %"),
    totalLabelShown: "Au moins, par pièce",
    missing: [
      { name: RASPBERRY_PUREE.name, saidShown: "aucune offre" },
      { name: "Four à sole", saidShown: "appareil inconnu, étape 3" },
    ],
    atLeastSaid: written("Au moins 16,65 € par pièce"),
    incompleteSaid: "Deux choses manquent pour un coût complet.",
    causes: [
      {
        labelShown: RASPBERRY_PUREE.name,
        detailShown: "aucune offre, donc aucun prix",
        action: { kind: "give_price", articleId: RASPBERRY_PUREE.id },
      },
      {
        labelShown: "« Four à sole », étape 3",
        detailShown: "appareil inconnu",
        action: { kind: "link", name: "Four à sole" },
      },
    ],
  };
}

const time = (label: string, detail: string, value: string): ShownTimeOfTheSteps => ({
  labelShown: label,
  detailShown: written(detail),
  valueShown: value,
});

/** The six steps of the tart of the mockups (`Recette-edition`), each with its times. */
export const STEPS_OF_THE_TART: readonly StepOnItsPage[] = [
  aStep(
    "01",
    "1",
    "Abaisser la pâte sucrée à 2,5 mm entre deux feuilles et la laisser reposer 10 minutes au froid. Détailler douze disques de 10 cm, foncer les cercles de 8 cm, araser et piquer le fond.",
    { workingTime: ["15", "15 min"] },
  ),
  aStep(
    "02",
    "2",
    "Cuire à blanc à 160 °C, four ventilé, sur plaque perforée, jusqu'à une couleur blonde uniforme. Décercler et laisser refroidir sur grille.",
    { appliance: ["Four ventilé", ["25", "25 min"]] },
  ),
  aStep(
    "03",
    "3",
    "Détendre la crème citron au fouet. Garnir chaque fond à ras bord à la poche, puis lisser à la spatule coudée.",
    { workingTime: ["10", "10 min"] },
  ),
  aStep(
    "04",
    "4",
    "Laisser prendre au froid, à 4 °C, sans couvrir, pour que la surface croûte légèrement.",
    { restingTime: ["120", "2 h"] },
  ),
  aStep(
    "05",
    "5",
    "Pocher la meringue italienne en flammes serrées à la douille Saint-Honoré, en partant du bord. Colorer au chalumeau.",
    { workingTime: ["15", "15 min"] },
  ),
  aStep(
    "06",
    "6",
    "Au moment de servir, zester le citron vert à la râpe fine au-dessus de chaque tartelette.",
  ),
];

/** A cost of a step as the core writes it, its figure with the space that never breaks. */
const costOfAStep = (shown: string) => ({ shown: written(shown), isMissing: false });

/** What a step of the mockups costs: its labour, its energy and the line of its computation. */
const stepCost = (
  step: StepOnItsPage,
  {
    labour = null,
    energy = null,
    energyLine = null,
    unknownAppliance = null,
  }: Partial<Omit<StepCostOnItsPage, "id" | "number">> = {},
): StepCostOnItsPage => ({
  id: step.id,
  number: step.number,
  labour,
  energy,
  energyLine,
  unknownAppliance,
});

/** The line of the energy of step 2 of the tart, in the Four ventilé (`Recette-edition`). */
export const ENERGY_OF_THE_BAKING = written(
  "Énergie 0,38 € : 6\u00a0kW × 25 min × 60 % × 0,25 € le kWh",
);

/**
 * The costs of the steps of the tart, of the parts counted: each step's,
 * the heading of the steps, and the totals "Les temps" reads.
 */
export function stepCostsOfTheTart(counted: CountedParts): StepCostsOnItsPage {
  const isIncluded = counted.labour;
  const isEnergyCounted = counted.energy;
  const labourOf = (shown: string) => (isIncluded ? costOfAStep(shown) : null);
  const step = (place: number): StepOnItsPage => {
    const found = STEPS_OF_THE_TART[place];
    if (found === undefined) {
      throw new Error(`The tart has no step at ${place}.`);
    }
    return found;
  };
  return {
    steps: [
      stepCost(step(0), { labour: labourOf("Main d'oeuvre 5,00 €") }),
      isEnergyCounted
        ? stepCost(step(1), {
            energy: costOfAStep("Énergie 0,38 €"),
            energyLine: ENERGY_OF_THE_BAKING,
          })
        : stepCost(step(1)),
      stepCost(step(2), { labour: labourOf("Main d'oeuvre 3,33 €") }),
      stepCost(step(3)),
      stepCost(step(4), { labour: labourOf("Main d'oeuvre 5,00 €") }),
      stepCost(step(5)),
    ],
    heading: written(
      `6, avec 40 min de travail${isIncluded ? " à 13,33 €" : ""}, 25 min de Four ventilé${isEnergyCounted ? " à 0,38 €" : ""} et 2 h de repos`,
    ),
    times: [
      time("Travail", isIncluded ? "13,33 € la fournée" : "hors du coût", "40 min"),
      time("Four ventilé", isEnergyCounted ? "0,38 € d'énergie" : "hors du coût", "25 min"),
      time("Repos", "non compté", "2 h"),
    ],
  };
}

/** The three steps of the entremets of the mockups, the third on "Four à sole" (`Recette-etape-inconnu`). */
export const STEPS_OF_THE_ENTREMETS: readonly StepOnItsPage[] = [
  aStep(
    "11",
    "1",
    "Mixer la purée de framboise avec le sucre, chauffer à 40 °C et incorporer la gélatine.",
    { workingTime: ["15", "15 min"] },
  ),
  aStep("12", "2", "Monter la crème liquide mousseuse et l'incorporer en trois fois.", {
    workingTime: ["15", "15 min"],
  }),
  aStep(
    "13",
    "3",
    "Cuire le fond de pâte sucrée garni de pistache au four à sole, 35 min à 170 °C.",
    { appliance: ["Four à sole", ["35", "35 min"]] },
  ),
];

/** What the core says of the step of the entremets whose appliance the venue does not have. */
export const UNKNOWN_OVEN = {
  name: "Four à sole",
  said: "«\u202fFour à sole\u202f» n'est pas un appareil de l'établissement : l'énergie de cette étape n'est pas comptée.",
  createShown: "Créer «\u202fFour à sole\u202f»",
} as const;

/** The costs of the steps of the entremets: its work, and its oven the venue does not have. */
export const STEP_COSTS_OF_THE_ENTREMETS: StepCostsOnItsPage = {
  steps: STEPS_OF_THE_ENTREMETS.map((step, index) =>
    index < 2
      ? stepCost(step, { labour: costOfAStep("Main d'oeuvre 5,00 €") })
      : stepCost(step, { unknownAppliance: UNKNOWN_OVEN }),
  ),
  heading: written("3, avec 30 min de travail à 10,00 € et 35 min d'appareil inconnu"),
  times: [
    time("Travail", "10,00 € la fournée", "30 min"),
    time("Appareil inconnu", "non compté", "35 min"),
  ],
};

/** The article of the lime of the tart, whose offer chosen on the recipe has no price. */
export const LIME_OF_THE_TART = {
  id: "00000000-0000-4000-8000-0000000006a3",
  name: "Citron vert",
} as const;

/**
 * The full cost of the tart whose material misses one article, said by the core as its cause
 * (Offre-recette-choisie, Variante-recette-lignes): the parts already counted, the material known.
 */
function tartMissing(
  recipeId: string,
  materialSaid: string,
  incompleteSaid: string,
  cause: { readonly label: string; readonly detail: string; readonly articleId: string },
): ShownFullCost {
  return {
    ...complete(
      recipeId,
      EVERY_PART_COUNTED,
      "3,71 €",
      "au moins 44,45 €",
      [
        part("material", "Matière connue", materialSaid, "0,77 €", ["21 %", "0", "20.75"], {
          isIncomplete: true,
        }),
        part("labour", "Main d'oeuvre", "1 h 12 de travail à 20,00 € de l'heure", "2,00 €", [
          "54 %",
          "20.75",
          "53.91",
        ]),
        part(
          "energy",
          "Énergie",
          "Four ventilé, Plaque à induction et Batteur mélangeur",
          "0,04 €",
          ["1 %", "74.66", "1.08"],
        ),
        part("workshop", "Part de l'atelier", "1 h 12 à 9,00 € de l'heure", "0,90 €", [
          "24 %",
          "75.74",
          "24.26",
        ]),
      ],
      "Matière 21 %, Main d'oeuvre 54 %, Énergie 1 %, Part de l'atelier 24 %",
    ),
    costShown: written("au moins 3,71 €"),
    isIncomplete: true,
    totalLabelShown: "Au moins, par pièce",
    missing: [{ name: cause.label, saidShown: cause.detail }],
    atLeastSaid: written("Au moins 3,71 € par pièce"),
    incompleteSaid,
    causes: [
      {
        labelShown: cause.label,
        detailShown: cause.detail,
        action: { kind: "give_price", articleId: cause.articleId },
      },
    ],
  };
}

/** The tart whose lime is pinned on an offer without a price (Offre-recette-choisie, G-rc5-2). */
export const fullCostOfTheTartWithAnOfferWithoutAPrice = (recipeId: string): ShownFullCost =>
  tartMissing(
    recipeId,
    "sans citron vert, 2 offres choisies sur la recette",
    "L'offre choisie n'a pas de prix : le coût ne prend jamais une autre offre à sa place.",
    { label: LIME_OF_THE_TART.name, detail: "offre sans prix", articleId: LIME_OF_THE_TART.id },
  );

/** The tart whose chocolate asks a variant without an offer (Variante-recette-lignes, G-rc5-8). */
export const fullCostOfTheTartWithAVariantWithoutAnOffer = (recipeId: string): ShownFullCost =>
  tartMissing(
    recipeId,
    "sans chocolat noir, 1 variante demandée sur la recette",
    "La variante demandée n'a aucune offre : le coût ne prend jamais une autre variante à sa place.",
    {
      label: written(`${DARK_CHOCOLATE.name} ${FIFTY.name}`),
      detail: "aucune offre",
      articleId: DARK_CHOCOLATE.id,
    },
  );
