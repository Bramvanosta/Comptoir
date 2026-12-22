import type { Page } from "@playwright/test";
import type {
  ApplianceOnItsPage,
  AppliancesOnTheirPage,
  ShownAppliance,
  ShownNameWithoutAnAppliance,
  Sidebar,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";
import { VENUE_NAME } from "./venue-of-the-mockup.ts";

// Examples: the screen Appareils of the fictional example data of M2 on 1 December 2026, the day
// of the mockups `Appareils` and `Rentabilite-appareil-relier`, as the core writes it (CPT-11.10):
// four appliances in the order of their names, the deck oven a step of the entremets names, the
// price of the kWh and the computation of the step whose energy is highest.

/** What separates a number from its unit, a space that never breaks. */
const NBSP = " ";

/** An appliance of the example as the core writes it, its power and utilisation in their fields. */
export function applianceOf(
  id: string,
  name: string,
  power: string,
  utilisation: string,
): ShownAppliance {
  return {
    id,
    name,
    power: `${power}${NBSP}kW`,
    powerValue: power,
    utilisation: `${utilisation}${NBSP}%`,
    utilisationValue: utilisation,
  };
}

/** An appliance as Appareils shows it: the recipes that use it said, and its bar drawn. */
export function onItsPage(
  appliance: ShownAppliance,
  usesShown: string,
  utilisationDrawn = appliance.utilisationValue,
): ApplianceOnItsPage {
  return { appliance, usesShown, utilisationDrawn };
}

export const MIXER = applianceOf(
  "00000000-0000-4000-8000-000000011601",
  "Batteur mélangeur",
  "0,8",
  "100",
);
export const CHILLER = applianceOf(
  "00000000-0000-4000-8000-000000011602",
  "Cellule de refroidissement",
  "1,2",
  "100",
);
export const OVEN = applianceOf("00000000-0000-4000-8000-000000011603", "Four ventilé", "6", "60");
export const HOB = applianceOf(
  "00000000-0000-4000-8000-000000011604",
  "Plaque à induction",
  "3,5",
  "100",
);

export const APPLIANCES: readonly ApplianceOnItsPage[] = [
  onItsPage(MIXER, "Sert dans 1 recette"),
  onItsPage(CHILLER, "Ne sert dans aucune recette"),
  onItsPage(OVEN, "Sert dans 5 recettes"),
  onItsPage(HOB, "Sert dans 2 recettes"),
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
