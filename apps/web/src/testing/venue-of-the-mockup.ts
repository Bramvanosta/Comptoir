import type { Page } from "@playwright/test";
import type {
  ShownHours,
  ShownRate,
  ShownTimeZone,
  ShownVenue,
  ShownWorkSettings,
  Sidebar,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";

// Examples: the fictional venue of the mockups `Etablissement` and `Rentabilite-taux-date`, its
// work and its hours on 1 December 2026, as the core writes them (CPT-12.8), and a few time zones.

export const VENUE_NAME = "Pâtisserie exemple";

export const PARIS: ShownTimeZone = {
  name: "Europe/Paris",
  shown: "Europe/Paris, heure de Paris",
};
export const LISBON: ShownTimeZone = {
  name: "Europe/Lisbon",
  shown: "Europe/Lisbon, heure de Lisbon",
};
export const TIME_ZONES: readonly ShownTimeZone[] = [
  { name: "America/New_York", shown: "America/New_York, heure de New York" },
  LISBON,
  PARIS,
];

export const THE_VENUE: ShownVenue = {
  id: "00000000-0000-4000-8000-0000000012a4",
  name: VENUE_NAME,
  timeZone: PARIS.name,
  timeZoneShown: PARIS.shown,
  subjectToVat: true,
};

export const RATE_OF_NOVEMBER: ShownRate = {
  id: "00000000-0000-4000-8000-000000009301",
  date: "2026-11-01",
  amount: "20,00\u00a0€",
  value: "20,00",
  label: "20,00\u00a0€ de l'heure",
  held: "depuis le 1er nov. 2026",
  standing: "current",
};

export const RATE_OF_SEPTEMBER: ShownRate = {
  id: "00000000-0000-4000-8000-000000009302",
  date: "2026-09-01",
  amount: "18,00\u00a0€",
  value: "18,00",
  label: "18,00\u00a0€ de l'heure",
  held: "du 1er sept. au 31 oct.",
  standing: "past",
};

export const HOURS_OF_SEPTEMBER: ShownHours = {
  id: "00000000-0000-4000-8000-000000009401",
  date: "2026-09-01",
  hoursPerWeek: "30",
  weeksPerYear: "46",
  label: "30 h par semaine, 46 semaines par an",
  held: "depuis le 1er sept. 2026",
  standing: "current",
};

export const HOURS_EXPLAINED =
  "30 h par semaine × 46 semaines travaillées ÷ 12 mois. Les semaines de fermeture ne produisent rien, mais le loyer court quand même : elles comptent dans le coût de l'atelier.";

export const THE_WORK: ShownWorkSettings = {
  day: "2026-12-01",
  dayShown: "1er déc. 2026",
  targetHourlyRate: {
    amount: "20,00\u00a0€",
    missing: null,
    values: [RATE_OF_NOVEMBER, RATE_OF_SEPTEMBER],
  },
  productionHours: {
    perMonth: "115 h",
    explanation: HOURS_EXPLAINED,
    missing: null,
    values: [HOURS_OF_SEPTEMBER],
  },
  workshopHourlyCost: {
    day: "2026-12-01",
    dayShown: "1er déc. 2026",
    perHour: "9,00\u00a0€",
    fixedChargesPerMonth: "1\u202f035\u00a0€",
    productionHoursPerMonth: "115 h",
    explanation: "1\u202f035\u00a0€ de charges fixes par mois ÷ 115 h de production",
    missing: null,
  },
};

/**
 * Answers what Établissement reads as it opens, from now on: the venue, its work, the time zones
 * and the sidebar with the venue's name.
 */
export function answerTheVenueScreen(
  page: Page,
  { venue = THE_VENUE, work = THE_WORK }: { venue?: ShownVenue; work?: ShownWorkSettings } = {},
): void {
  const sidebar: Sidebar = {
    venueName: venue.name,
    recipes: { toCompleteShown: "0", categories: [] },
    purchasing: { articlesShown: "0", suppliersShown: "0" },
  };
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebar });
  answerCommand(page, { command: "readVenue", arguments: [], answer: venue });
  answerCommand(page, { command: "readWorkSettings", arguments: [], answer: work });
  answerCommand(page, { command: "listTimeZones", arguments: [], answer: [...TIME_ZONES] });
}
