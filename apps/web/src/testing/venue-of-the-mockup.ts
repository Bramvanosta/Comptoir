import type { Page } from "@playwright/test";
import type {
  ChargePeriod,
  HeldStanding,
  ShownFixedCharge,
  ShownFixedChargeAmount,
  ShownFixedCharges,
  ShownHours,
  ShownKwhPrice,
  ShownRate,
  ShownTimeZone,
  ShownVenue,
  ShownWorkSettings,
  ShownWorkshopHourlyCost,
  Sidebar,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";

// Examples: the fictional venue of the mockups `Etablissement`, `Rentabilite-taux-date`,
// `Rentabilite-charge-nouvelle` and `Reglages-etablissement`, its work, its hours, its price of the
// kWh and its fixed charges on 1 December 2026, as the core writes them (CPT-12.8), and a few time
// zones.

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

/** The colours of the venue the core offers, in its order (CPT-27.25). */
export const VENUE_COLOURS: ShownVenue["colours"] = [
  { key: "plum", name: "Prune", hex: "#5b2350" },
  { key: "raspberry", name: "Framboise", hex: "#a3294f" },
  { key: "brick", name: "Brique", hex: "#a0361c" },
  { key: "caramel", name: "Caramel", hex: "#8a5a12" },
  { key: "olive", name: "Olive", hex: "#5e6118" },
  { key: "forest", name: "Sapin", hex: "#2e6b45" },
  { key: "teal", name: "Canard", hex: "#136a73" },
  { key: "navy", name: "Marine", hex: "#2a4f8f" },
];

export const THE_VENUE: ShownVenue = {
  id: "00000000-0000-4000-8000-0000000012a4",
  name: VENUE_NAME,
  timeZone: PARIS.name,
  timeZoneShown: PARIS.shown,
  subjectToVat: true,
  logo: "cupcake",
  colour: "plum",
  mark: {
    icon: "cupcake",
    letter: null,
    colour: "plum",
    hex: "#5b2350",
    said: "Logo\u202f: Cupcake, sur Prune",
  },
  colours: VENUE_COLOURS,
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

/** The price of the kWh of the mockup `Reglages-etablissement`: 0,25 € since 1 August 2026. */
export const THE_KWH: ShownKwhPrice = {
  day: "2026-12-01",
  amount: "0,25\u00a0€",
  values: [
    {
      id: "00000000-0000-4000-8000-000000011701",
      date: "2026-08-01",
      amount: "0,25\u00a0€",
      value: "0,25",
      held: "depuis le 1er août 2026",
      standing: "current",
    },
    {
      id: "00000000-0000-4000-8000-000000011702",
      date: "2026-01-01",
      amount: "0,22\u00a0€",
      value: "0,22",
      held: "du 1er janv. au 31 juil.",
      standing: "past",
    },
  ],
};

/** The hourly cost of the workshop of the mockup, 1 035 € of charges a month over 115 h. */
export const THE_WORKSHOP: ShownWorkshopHourlyCost = THE_WORK.workshopHourlyCost;

/** The hourly cost of the workshop from a total of charges a month, over the 115 h of the mockup. */
export function workshopOf(total: string, perHour: string): ShownWorkshopHourlyCost {
  return {
    ...THE_WORKSHOP,
    perHour: `${perHour}\u00a0€`,
    fixedChargesPerMonth: `${total}\u00a0€`,
    explanation: `${total}\u00a0€ de charges fixes par mois ÷ 115 h de production`,
  };
}

/** An amount of a charge, as the core writes it: its amount typed, its period, its days. */
export function chargeAmount(
  id: string,
  {
    date,
    day,
    value,
    period = "month",
    perMonth = value,
    held = `depuis le ${day}`,
    standing = "current",
  }: {
    readonly date: string;
    readonly day: string;
    readonly value: string;
    readonly period?: ChargePeriod;
    readonly perMonth?: string;
    readonly held?: string;
    readonly standing?: HeldStanding;
  },
): ShownFixedChargeAmount {
  const amount = `${value}\u00a0€`;
  return {
    id,
    date,
    day,
    amount,
    value,
    period,
    label: `${amount} ${period === "month" ? "par mois" : "par an"}`,
    perMonth: `${perMonth}\u00a0€`,
    held,
    standing,
  };
}

/** A charge of one amount since 1 September 2026, as the mockup's monthly charges are. */
function sinceSeptember(id: string, name: string, value: string): ShownFixedCharge {
  return {
    id,
    name,
    perMonth: `${value}\u00a0€`,
    said: "depuis le 1er sept. 2026",
    amounts: [
      chargeAmount(`${id.slice(0, -1)}9`, { date: "2026-09-01", day: "1er sept. 2026", value }),
    ],
  };
}

/** A charge of one amount a year since 1 September 2026, said by its amount of a year. */
function yearlySinceSeptember(
  id: string,
  name: string,
  value: string,
  perMonth: string,
): ShownFixedCharge {
  const amount = chargeAmount(`${id.slice(0, -1)}9`, {
    date: "2026-09-01",
    day: "1er sept. 2026",
    value,
    period: "year",
    perMonth,
  });
  return { id, name, perMonth: amount.perMonth, said: amount.label, amounts: [amount] };
}

export const SUBSCRIPTIONS = sinceSeptember(
  "00000000-0000-4000-8000-000000012901",
  "Abonnements",
  "35,00",
);
export const INSURANCE = yearlySinceSeptember(
  "00000000-0000-4000-8000-000000012902",
  "Assurance",
  "576,00",
  "48,00",
);
export const BANK = {
  id: "00000000-0000-4000-8000-000000012903",
  name: "Banque et terminal",
  perMonth: "100,00\u00a0€",
  said: "depuis le 1er nov., 90\u00a0€ avant",
  amounts: [
    chargeAmount("00000000-0000-4000-8000-000000012913", {
      date: "2026-11-01",
      day: "1er nov. 2026",
      value: "100,00",
    }),
    chargeAmount("00000000-0000-4000-8000-000000012923", {
      date: "2026-09-01",
      day: "1er sept. 2026",
      value: "90,00",
      held: "du 1er sept. au 31 oct.",
      standing: "past",
    }),
  ],
} as const satisfies ShownFixedCharge;
export const WATER = sinceSeptember("00000000-0000-4000-8000-000000012904", "Eau", "22,00");
export const ELECTRICITY = sinceSeptember(
  "00000000-0000-4000-8000-000000012905",
  "Électricité",
  "55,00",
);
export const ACCOUNTANT = yearlySinceSeptember(
  "00000000-0000-4000-8000-000000012906",
  "Expert-comptable",
  "1\u202f140,00",
  "95,00",
);
export const RENT = sinceSeptember(
  "00000000-0000-4000-8000-000000012907",
  "Loyer du laboratoire",
  "680,00",
);

/** The seven charges of the mockup, in the order of their names, as the core lists them. */
export const THE_CHARGES: ShownFixedCharges = {
  day: "2026-12-01",
  totalPerMonth: "1\u202f035\u00a0€",
  totalSaid: "1\u202f035\u00a0€ par mois",
  charges: [SUBSCRIPTIONS, INSURANCE, BANK, WATER, ELECTRICITY, ACCOUNTANT, RENT],
  workshopHourlyCost: THE_WORKSHOP,
};

/**
 * Answers what Établissement reads as it opens, from now on: the venue, its work, its fixed
 * charges and the sidebar with the venue's name.
 */
export function answerTheVenueScreen(
  page: Page,
  {
    venue = THE_VENUE,
    work = THE_WORK,
    charges = THE_CHARGES,
  }: { venue?: ShownVenue; work?: ShownWorkSettings; charges?: ShownFixedCharges } = {},
): void {
  const sidebar: Sidebar = {
    venueName: venue.name,
    recipes: { toLookAtShown: "0", categories: [] },
    purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
    profitability: { channelsShown: "0", appliancesShown: "0" },
    activity: { requestsShown: "0" },
    forecast: null,
  };
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebar });
  answerCommand(page, { command: "readVenue", arguments: [], answer: venue });
  answerCommand(page, { command: "readWorkSettings", arguments: [], answer: work });
  answerCommand(page, { command: "listFixedCharges", arguments: [], answer: charges });
}

/**
 * Answers what the pane Établissement of Réglages reads as it opens, from now on: the venue, its
 * work, the price of the kWh and the time zones.
 */
export function answerTheVenuePane(
  page: Page,
  {
    venue = THE_VENUE,
    work = THE_WORK,
    kwh = THE_KWH,
  }: { venue?: ShownVenue; work?: ShownWorkSettings; kwh?: ShownKwhPrice } = {},
): void {
  answerCommand(page, { command: "readVenue", arguments: [], answer: venue });
  answerCommand(page, { command: "readWorkSettings", arguments: [], answer: work });
  answerCommand(page, { command: "readKwhPrice", arguments: [], answer: kwh });
  answerCommand(page, { command: "listTimeZones", arguments: [], answer: [...TIME_ZONES] });
}
