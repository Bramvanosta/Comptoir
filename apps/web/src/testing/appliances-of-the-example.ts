import type { Page } from "@playwright/test";
import type {
  ApplianceOnItsPage,
  AppliancesOnTheirPage,
  ShownAppliance,
  ShownNameWithoutAnAppliance,
  ShownUseOfAnAppliance,
  Sidebar,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";
import { VENUE_NAME } from "./venue-of-the-mockup.ts";

// Examples: the screen Appareils of the fictional example data of M2 on 1 December 2026, the day
// of the mockups `Appareils-table` and `Rentabilite-appareil-relier`, as the core writes it
// (CPT-11.10, CPT-39): four appliances in the order of their names, each with its icon and the
// recipes it serves in, the deck oven a step of the entremets names, the price of the kWh and the
// computation of the step whose energy is highest.

/** What separates a number from its unit, a space that never breaks. */
const NBSP = " ";

/** An appliance of the example as the core writes it, its power and utilisation in their fields,
 * and the key of its icon. */
export function applianceOf(
  id: string,
  name: string,
  power: string,
  utilisation: string,
  icon = "flame",
): ShownAppliance {
  return {
    id,
    name,
    power: `${power}${NBSP}kW`,
    powerValue: power,
    utilisation: `${utilisation}${NBSP}%`,
    utilisationValue: utilisation,
    icon,
  };
}

/** A number written with its comma, as the core writes it: `3,6`, `0,90`. */
const written = (value: number, decimals?: number): string =>
  (decimals === undefined ? String(value) : value.toFixed(decimals)).replace(".", ",");

/** A figure of a field read as a number: `0,8` is 0.8. */
const read = (value: string): number => Number(value.replace(",", "."));

/** The recipes counted as the column "Sert dans" counts them: `5 recettes`, `aucune recette`. */
const recipesCounted = (count: number): string =>
  count === 0 ? "aucune recette" : count === 1 ? "1 recette" : `${count} recettes`;

/**
 * An appliance as Appareils shows it, with the recipes that use it counted and, when given, listed:
 * what its row, the head of its inspector and what an hour of it costs at 0,25 € the kWh say, as
 * the core writes them, and its bar drawn.
 */
export function onItsPage(
  appliance: ShownAppliance,
  count: number,
  uses: readonly ShownUseOfAnAppliance[] = [],
): ApplianceOnItsPage {
  const servesIn =
    count === 0 ? "ne sert dans aucune recette" : `sert dans ${recipesCounted(count)}`;
  const kwh = (read(appliance.powerValue) * read(appliance.utilisationValue)) / 100;
  return {
    appliance,
    usesShown: `${servesIn.charAt(0).toUpperCase()}${servesIn.slice(1)}`,
    recipesShown: recipesCounted(count),
    said: `${appliance.power} à ${appliance.utilisation}, ${servesIn}`,
    hourSaid: `Une heure de marche : ${appliance.power} × ${appliance.utilisation} = ${written(kwh)}${NBSP}kWh, soit ${written(kwh * 0.25, 2)}${NBSP}€ à 0,25${NBSP}€ le kWh. Chaque étape qui le nomme en paie sa durée.`,
    uses: [...uses],
    usesMeta: count === 0 ? null : `${recipesCounted(count)}, par fournée`,
    utilisationDrawn: appliance.utilisationValue,
  };
}

/** A recipe that uses an appliance, as its inspector lists it: its time and its energy. */
function usedBy(idEnd: string, name: string, said: string): ShownUseOfAnAppliance {
  return { recipeId: `00000000-0000-4000-8000-0000000116${idEnd}`, name, said };
}

export const MIXER = applianceOf(
  "00000000-0000-4000-8000-000000011601",
  "Batteur mélangeur",
  "0,8",
  "100",
  "batteur",
);
export const CHILLER = applianceOf(
  "00000000-0000-4000-8000-000000011602",
  "Cellule de refroidissement",
  "1,2",
  "100",
  "cellule-refroidissement",
);
export const OVEN = applianceOf(
  "00000000-0000-4000-8000-000000011603",
  "Four ventilé",
  "6",
  "60",
  "four",
);
export const HOB = applianceOf(
  "00000000-0000-4000-8000-000000011604",
  "Plaque à induction",
  "3,5",
  "100",
  "plaque-cuisson",
);

/** The recipes whose steps use the oven, in the order of their names, at 0,25 € the kWh. */
export const OVEN_USES: readonly ShownUseOfAnAppliance[] = [
  usedBy("21", "Cookie chocolat noisette", `12 min, 0,18${NBSP}€`),
  usedBy("22", "Financier noisette", `15 min, 0,23${NBSP}€`),
  usedBy("23", "Flan vanille", `50 min, 0,75${NBSP}€`),
  usedBy("24", "Paris-brest individuel", `40 min, 0,60${NBSP}€`),
  usedBy("25", "Tartelette citron meringuée", `25 min, 0,38${NBSP}€`),
];

export const APPLIANCES: readonly ApplianceOnItsPage[] = [
  onItsPage(MIXER, 1, [usedBy("26", "Paris-brest individuel", `8 min, 0,03${NBSP}€`)]),
  onItsPage(CHILLER, 0),
  onItsPage(OVEN, 5, OVEN_USES),
  onItsPage(HOB, 2, [
    usedBy("23", "Flan vanille", `10 min, 0,15${NBSP}€`),
    usedBy("27", "Pâte à choux", `6 min, 0,09${NBSP}€`),
  ]),
];

/** The name a step of the entremets holds, which matches no appliance. */
export const DECK_OVEN: ShownNameWithoutAnAppliance = {
  name: "Four à sole",
  nameShown: "« Four à sole »",
  steps: [
    {
      recipeId: "00000000-0000-4000-8000-000000011611",
      stepId: "00000000-0000-4000-8000-000000011612",
      said: "Étape 3 de Entremets framboise pistache, 35 min",
    },
  ],
};

export const SUBTITLE = "4 appareils dont l'énergie se compte à l'étape";

export const EXAMPLE_STEP = `Étape 2 de Flan vanille : 6${NBSP}kW × 50 min × 60${NBSP}% × 0,25${NBSP}€ = 0,75${NBSP}€ pour la fournée`;

export const THE_APPLIANCES: AppliancesOnTheirPage = {
  subtitle: SUBTITLE,
  dayShown: "1er déc. 2026",
  namesWithoutAnAppliance: [DECK_OVEN],
  namesCountShown: "1",
  appliances: [...APPLIANCES],
  kwhPrice: { amount: `0,25${NBSP}€`, held: "depuis le 1er août 2026" },
  exampleStep: EXAMPLE_STEP,
};

/** The sidebar of the venue of the example, its appliances counted as the core writes them. */
export function sidebarCounting(appliancesShown: string): Sidebar {
  return {
    venueName: VENUE_NAME,
    recipes: { toLookAtShown: "0", categories: [] },
    purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
    profitability: { channelsShown: "0", appliancesShown },
    activity: { requestsShown: "0" },
    forecast: null,
  };
}

/**
 * Answers what Appareils reads: the screen as the core writes it, and the sidebar counting its
 * appliances; returns the calls of the screen.
 */
export function answerTheAppliancesScreen(
  page: Page,
  appliances: AppliancesOnTheirPage = THE_APPLIANCES,
): readonly unknown[] {
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCounting(String(appliances.appliances.length)),
  });
  return answerCommand(page, { command: "readAppliancesPage", arguments: [], answer: appliances });
}
