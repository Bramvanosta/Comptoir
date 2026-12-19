import type { Page } from "@playwright/test";
import type { ShownPurchasesOfSupplier, ShownSuppliers } from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";

// Examples: the purchases of two suppliers of the fictional example data set as the core answers
// them on the set's today, 30 November 2026 (`read_purchases_of_supplier`, CPT-15.8), read since
// the day the report was read, as the page of one supplier asks them (CPT-15.12); and the
// suppliers as Fournisseurs lists them (`list_suppliers`). Dumped once from the core on SQLite
// by a test not committed; a space that never breaks before "€" and "%".

/** The identifier of Laiterie exemple in the example data. */
export const LAITERIE = "10000000-0000-4000-8000-000000000002";
/** The identifier of Emballages exemple in the example data. */
export const EMBALLAGES = "10000000-0000-4000-8000-000000000006";

/**
 * Answers the purchases of a supplier since a day, as the page of one supplier reads them.
 */
export function answerThePurchases(
  page: Page,
  purchases: readonly {
    readonly supplierId: string;
    readonly since: string | null;
    readonly answer: ShownPurchasesOfSupplier;
  }[],
): void {
  for (const { supplierId, since, answer } of purchases) {
    answerCommand(page, {
      command: "readPurchasesOfSupplier",
      arguments: [supplierId, since],
      answer,
    });
  }
}

/** Laiterie exemple since 1 September 2026: the butter's three prices, the milk unchanged. */
export const LAITERIE_SINCE_SEPTEMBER: ShownPurchasesOfSupplier = {
  supplierId: "10000000-0000-4000-8000-000000000002",
  name: "Laiterie exemple",
  subtitle: "Minimum de commande : 60 €, 2 offres retenues",
  since: "2026-09-01",
  sinceShown: "le 1er sept.",
  offersShown: "2 offres",
  offers: [
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      articleId: "20000000-0000-4000-8000-000000000002",
      name: "Beurre doux 82 %",
      icon: "beurre",
      subtitle: "Ingrédient, 2 offres",
      pack: "Plaque de 1 kg",
      detail: "retenue, plaque de 1 kg à 9,40\u00a0€",
      price: "9,40\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 12 nov.",
      change: {
        shown: "+5,0\u00a0%",
        tone: "plain",
      },
      recipesShown: "6",
    },
    {
      offerId: "30000000-0000-4000-8000-000000000013",
      articleId: "20000000-0000-4000-8000-000000000013",
      name: "Lait entier",
      icon: "milk",
      subtitle: "Ingrédient",
      pack: "Brique de 1 l",
      detail: "retenue, brique de 1 l à 1,00\u00a0€",
      price: "1,00\u00a0€",
      per: "/ l",
      priceSince: "depuis le 17 nov.",
      change: {
        shown: "inchangé",
        tone: "muted",
      },
      recipesShown: "4",
    },
  ],
  curves: [
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      name: "Beurre doux 82 %",
      label: "Beurre doux 82 %, plaque de 1 kg, depuis le 1er sept.",
      prices: {
        prices: [
          {
            id: "40000000-0000-4000-8000-000000000001",
            standing: "past",
            amount: "8,95\u00a0€",
            value: "8,95",
            day: "4 sept. 2026",
            dayOfTheYear: "4 sept.",
            dayBeside: "4 sept.",
            shown: "8,95\u00a0€",
            change: null,
            drawnDay: 20700,
            drawnShown: 89500,
            source: null,
          },
          {
            id: "40000000-0000-4000-8000-000000000002",
            standing: "past",
            amount: "9,10\u00a0€",
            value: "9,10",
            day: "2 oct. 2026",
            dayOfTheYear: "2 oct.",
            dayBeside: "2 oct.",
            shown: "9,10\u00a0€",
            change: {
              way: "more",
              amount: "+0,15\u00a0€",
              percent: "+1,7\u00a0%",
            },
            drawnDay: 20728,
            drawnShown: 91000,
            source: null,
          },
          {
            id: "40000000-0000-4000-8000-000000000003",
            standing: "current",
            amount: "9,40\u00a0€",
            value: "9,40",
            day: "12 nov. 2026",
            dayOfTheYear: "12 nov.",
            dayBeside: "12 nov.",
            shown: "9,40\u00a0€",
            change: {
              way: "more",
              amount: "+0,30\u00a0€",
              percent: "+3,3\u00a0%",
            },
            drawnDay: 20769,
            drawnShown: 94000,
            source: null,
          },
        ],
        countShown: "3",
        per: "kg",
        today: "2026-11-30",
        todayShown: "30 nov. 2026",
        drawnToday: 20787,
        marks: [
          {
            drawnDay: 20711,
            day: "15 sept.",
            month: "sept.",
            monthOfTheYear: "sept. 2026",
            isFirstOfAMonth: false,
            drawnYear: 2026,
          },
          {
            drawnDay: 20727,
            day: "1 oct.",
            month: "oct.",
            monthOfTheYear: "oct. 2026",
            isFirstOfAMonth: true,
            drawnYear: 2026,
          },
          {
            drawnDay: 20741,
            day: "15 oct.",
            month: "oct.",
            monthOfTheYear: "oct. 2026",
            isFirstOfAMonth: false,
            drawnYear: 2026,
          },
          {
            drawnDay: 20758,
            day: "1 nov.",
            month: "nov.",
            monthOfTheYear: "nov. 2026",
            isFirstOfAMonth: true,
            drawnYear: 2026,
          },
          {
            drawnDay: 20772,
            day: "15 nov.",
            month: "nov.",
            monthOfTheYear: "nov. 2026",
            isFirstOfAMonth: false,
            drawnYear: 2026,
          },
        ],
      },
    },
  ],
  unchanged: null,
};

/** Laiterie exemple since 1 October 2026, the day chosen in "Depuis". */
export const LAITERIE_SINCE_OCTOBER: ShownPurchasesOfSupplier = {
  supplierId: "10000000-0000-4000-8000-000000000002",
  name: "Laiterie exemple",
  subtitle: "Minimum de commande : 60 €, 2 offres retenues",
  since: "2026-10-01",
  sinceShown: "le 1er oct.",
  offersShown: "2 offres",
  offers: [
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      articleId: "20000000-0000-4000-8000-000000000002",
      name: "Beurre doux 82 %",
      icon: "beurre",
      subtitle: "Ingrédient, 2 offres",
      pack: "Plaque de 1 kg",
      detail: "retenue, plaque de 1 kg à 9,40\u00a0€",
      price: "9,40\u00a0€",
      per: "/ kg",
      priceSince: "depuis le 12 nov.",
      change: {
        shown: "+5,0\u00a0%",
        tone: "plain",
      },
      recipesShown: "6",
    },
    {
      offerId: "30000000-0000-4000-8000-000000000013",
      articleId: "20000000-0000-4000-8000-000000000013",
      name: "Lait entier",
      icon: "milk",
      subtitle: "Ingrédient",
      pack: "Brique de 1 l",
      detail: "retenue, brique de 1 l à 1,00\u00a0€",
      price: "1,00\u00a0€",
      per: "/ l",
      priceSince: "depuis le 17 nov.",
      change: {
        shown: "inchangé",
        tone: "muted",
      },
      recipesShown: "4",
    },
  ],
  curves: [
    {
      offerId: "30000000-0000-4000-8000-000000000001",
      name: "Beurre doux 82 %",
      label: "Beurre doux 82 %, plaque de 1 kg, depuis le 1er oct.",
      prices: {
        prices: [
          {
            id: "40000000-0000-4000-8000-000000000001",
            standing: "past",
            amount: "8,95\u00a0€",
            value: "8,95",
            day: "4 sept. 2026",
            dayOfTheYear: "4 sept.",
            dayBeside: "4 sept.",
            shown: "8,95\u00a0€",
            change: null,
            drawnDay: 20700,
            drawnShown: 89500,
            source: null,
          },
          {
            id: "40000000-0000-4000-8000-000000000002",
            standing: "past",
            amount: "9,10\u00a0€",
            value: "9,10",
            day: "2 oct. 2026",
            dayOfTheYear: "2 oct.",
            dayBeside: "2 oct.",
            shown: "9,10\u00a0€",
            change: {
              way: "more",
              amount: "+0,15\u00a0€",
              percent: "+1,7\u00a0%",
            },
            drawnDay: 20728,
            drawnShown: 91000,
            source: null,
          },
          {
            id: "40000000-0000-4000-8000-000000000003",
            standing: "current",
            amount: "9,40\u00a0€",
            value: "9,40",
            day: "12 nov. 2026",
            dayOfTheYear: "12 nov.",
            dayBeside: "12 nov.",
            shown: "9,40\u00a0€",
            change: {
              way: "more",
              amount: "+0,30\u00a0€",
              percent: "+3,3\u00a0%",
            },
            drawnDay: 20769,
            drawnShown: 94000,
            source: null,
          },
        ],
        countShown: "3",
        per: "kg",
        today: "2026-11-30",
        todayShown: "30 nov. 2026",
        drawnToday: 20787,
        marks: [
          {
            drawnDay: 20711,
            day: "15 sept.",
            month: "sept.",
            monthOfTheYear: "sept. 2026",
            isFirstOfAMonth: false,
            drawnYear: 2026,
          },
          {
            drawnDay: 20727,
            day: "1 oct.",
            month: "oct.",
            monthOfTheYear: "oct. 2026",
            isFirstOfAMonth: true,
            drawnYear: 2026,
          },
          {
            drawnDay: 20741,
            day: "15 oct.",
            month: "oct.",
            monthOfTheYear: "oct. 2026",
            isFirstOfAMonth: false,
            drawnYear: 2026,
          },
          {
            drawnDay: 20758,
            day: "1 nov.",
            month: "nov.",
            monthOfTheYear: "nov. 2026",
            isFirstOfAMonth: true,
            drawnYear: 2026,
          },
          {
            drawnDay: 20772,
            day: "15 nov.",
            month: "nov.",
            monthOfTheYear: "nov. 2026",
            isFirstOfAMonth: false,
            drawnYear: 2026,
          },
        ],
      },
    },
  ],
  unchanged: null,
};

/** Emballages exemple since 1 September 2026: one price for each of its offers. */
export const EMBALLAGES_SINCE_SEPTEMBER: ShownPurchasesOfSupplier = {
  supplierId: "10000000-0000-4000-8000-000000000006",
  name: "Emballages exemple",
  subtitle: "Sans note, 3 offres retenues",
  since: "2026-09-01",
  sinceShown: "le 1er sept.",
  offersShown: "3 offres",
  offers: [
    {
      offerId: "30000000-0000-4000-8000-000000000008",
      articleId: "20000000-0000-4000-8000-000000000008",
      name: "Boîte à tartelette",
      icon: "boite",
      subtitle: "Emballage",
      pack: "Lot de 100 pièces",
      detail: "retenue, lot de 100 pièces à 28,00\u00a0€",
      price: "0,28\u00a0€",
      per: "/ pièce",
      priceSince: "depuis le 8 sept.",
      change: {
        shown: "inchangé",
        tone: "muted",
      },
      recipesShown: "0",
    },
    {
      offerId: "30000000-0000-4000-8000-000000000014",
      articleId: "20000000-0000-4000-8000-000000000014",
      name: "Gobelet à emporter",
      icon: "gobelet",
      subtitle: "Emballage",
      pack: "Lot de 100 pièces",
      detail: "retenue, lot de 100 pièces à 12,00\u00a0€",
      price: "0,12\u00a0€",
      per: "/ pièce",
      priceSince: "depuis le 3 nov.",
      change: {
        shown: "inchangé",
        tone: "muted",
      },
      recipesShown: "0",
    },
    {
      offerId: "30000000-0000-4000-8000-000000000011",
      articleId: "20000000-0000-4000-8000-000000000011",
      name: "Sachet kraft",
      icon: "shopping-bag",
      subtitle: "Emballage",
      pack: "Lot de 500 pièces",
      detail: "retenue, lot de 500 pièces à 25,00\u00a0€",
      price: "0,05\u00a0€",
      per: "/ pièce",
      priceSince: "depuis le 8 sept.",
      change: {
        shown: "inchangé",
        tone: "muted",
      },
      recipesShown: "0",
    },
  ],
  curves: [],
  unchanged: {
    title: "Aucun prix n'a changé",
    text: "Un seul prix par offre, depuis le 8 sept. 2026.",
  },
};

/** The suppliers of the example data as Fournisseurs lists them. */
export const SUPPLIERS_OF_THE_EXAMPLE: ShownSuppliers = {
  suppliers: [
    {
      id: "10000000-0000-4000-8000-000000000005",
      name: "Chocolatier exemple",
      note: null,
      offersShown: "2 offres",
      hasOffers: true,
    },
    {
      id: "10000000-0000-4000-8000-000000000006",
      name: "Emballages exemple",
      note: null,
      offersShown: "3 offres",
      hasOffers: true,
    },
    {
      id: "10000000-0000-4000-8000-000000000001",
      name: "Grossiste exemple",
      note: "Livraison le mardi et le vendredi",
      offersShown: "7 offres",
      hasOffers: true,
    },
    {
      id: "10000000-0000-4000-8000-000000000002",
      name: "Laiterie exemple",
      note: "Minimum de commande : 60 €",
      offersShown: "2 offres",
      hasOffers: true,
    },
    {
      id: "10000000-0000-4000-8000-000000000003",
      name: "Minoterie exemple",
      note: null,
      offersShown: "1 offre",
      hasOffers: true,
    },
    {
      id: "10000000-0000-4000-8000-000000000004",
      name: "Primeur exemple",
      note: "Au marché, le jeudi",
      offersShown: "2 offres",
      hasOffers: true,
    },
  ],
  countShown: "6 fournisseurs",
};
