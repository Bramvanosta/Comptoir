import type { Page } from "@playwright/test";
import type {
  ForecastInTheSidebar,
  ForecastNotStarted,
  ShownForecast,
  ShownForecastSummary,
  ShownScenarios,
  Sidebar,
} from "../api/bindings.ts";
import { answerCommand } from "./command-answers.ts";
import {
  CALENDAR,
  CALENDAR_OF_PRUDENT,
  SALES,
  SALES_OF_PRUDENT,
  SALON,
  SALON_OF_PRUDENT,
} from "./sales-of-the-forecast.ts";
import { YEAR, YEAR_OF_PRUDENT } from "./year-of-the-forecast.ts";

// Examples: the forecast of the fictional example data of M4 (CPT-27.19), its venue made not
// subject to VAT, as the core answers it on the set's today, 30 November 2026 (CPT-27.21 to
// CPT-27.24): without its forecast, what it needs; with it, its two scenarios and the summary of
// the base, of "Prudent", and of the base once "Commandes de fêtes" is added, whose cost leaves the
// purée de framboise and the oven of the entremets out (CPT-27.9). The figures are those the core's
// own tests assert (`forecast_reads_operations.rs`, `forecast_scenarios_operations.rs`): 54 614 €,
// 1 517 € a month, 283 € under the 1 800 € aimed for.

/** The example data without its forecast: what the forecast needs before it starts. */
export const NOT_STARTED: ForecastNotStarted & { readonly state: "not_started" } = {
  state: "not_started",
  toolbarSubtitle: "Aucun prévisionnel",
  title: "Pas encore de prévisionnel",
  text: "Il part des coûts de tes recettes, de tes canaux et de tes charges. Tu ajoutes ce que tu penses vendre, tes investissements et ce que tu veux te verser.",
  startLabel: "Commencer le prévisionnel 2027",
  firstMonth: "2027-01",
  needs: [
    {
      key: "recipes",
      title: "Recettes au coût complet",
      said: "14 sur 15",
      ready: false,
      readyShown: null,
      action: "Voir la recette incomplète",
      recipeId: "60000000-0000-4000-8000-000000000010",
    },
    {
      key: "channels",
      title: "Canaux et prix de vente",
      said: "4 canaux, 20 prix",
      ready: true,
      readyShown: "prêt",
      action: null,
      recipeId: null,
    },
    {
      key: "fixed_charges",
      title: "Charges fixes",
      said: "1\u202f035\u00a0€ par mois",
      ready: true,
      readyShown: "prêt",
      action: null,
      recipeId: null,
    },
    {
      key: "vat",
      title: "Sans TVA",
      said: "franchise en base, dans Établissement",
      ready: true,
      readyShown: "prêt",
      action: null,
      recipeId: null,
    },
    {
      key: "contributions",
      title: "Tes cotisations et ta rémunération",
      said: "un taux et un montant net à donner",
      ready: false,
      readyShown: null,
      action: "Les donner",
      recipeId: null,
    },
  ],
};

/** The example data with its forecast, started in January 2027. */
export const STARTED: ShownForecast = {
  changeOfTheSecondYear: "8",
  changeOfTheThirdYear: "5",
  contributionBase: "turnover",
  contributionRate: "13",
  contributionRateShown: "13\u00a0%",
  firstMonth: "2027-01",
  firstMonthShown: "janvier 2027",
  hours: ["115", "115", "115", "115", "115", "115", "115", "115", "115", "115", "115", "115"],
  id: "d1000000-0000-4000-8000-000000000001",
  missing: [],
  netPayAimedFor: "1\u202f800,00",
  netPayAimedForShown: "1\u202f800\u00a0€",
  ownContribution: "8\u202f000,00",
  purchasesVatRate: "5,5",
  state: "started",
  subjectToVat: false,
  vatPeriod: "month",
};

/** "Prudent" and "Ambitieux", the scenarios of the example data beside the base. */
export const SCENARIOS: ShownScenarios = {
  toolbar: {
    subtitle: "2 scénarios à côté de la base",
    title: "Scénarios",
  },
  scenarios: [
    {
      id: "db000000-0000-4000-8000-000000000001",
      name: "Prudent",
    },
    {
      id: "db000000-0000-4000-8000-000000000002",
      name: "Ambitieux",
    },
  ],
};

/** "Prudent", the first scenario. */
export const PRUDENT = "db000000-0000-4000-8000-000000000001";

/** The summary of the first year of the base scenario (`Previsionnel-synthese`). */
export const SUMMARY: ShownForecastSummary = {
  toolbar: {
    title: "Synthèse 2027",
    subtitle: "La première année, scénario de base",
  },
  incomplete: null,
  statement: {
    title: "La première année",
    subtitle: "en euros, sans TVA",
    lines: [
      {
        label: "Chiffre d'affaires",
        detail: "4 ventes sur 11 mois ouverts",
        value: "54\u202f614\u00a0€",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Matière, emballages et énergie",
        detail: "au coût des recettes",
        value: "\u2212\u00a06\u202f198\u00a0€",
        tone: "plain",
        total: false,
        part: "material",
      },
      {
        label: "Frais des canaux",
        detail:
          "emplacements, forfaits par pièce, carte bancaire 1,75\u00a0%, hygiène et entretien 1\u00a0%",
        value: "\u2212\u00a03\u202f306\u00a0€",
        tone: "plain",
        total: false,
        part: "channel_fees",
      },
      {
        label: "Marge sur coûts variables",
        detail: "82,6\u00a0% du chiffre d'affaires",
        value: "45\u202f111\u00a0€",
        tone: "plain",
        total: true,
        part: null,
      },
      {
        label: "Charges fixes et annuelles",
        detail: "celles de l'établissement, CFE, Contrôle des extincteurs",
        value: "\u2212\u00a013\u202f620\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Personnel",
        detail: "renfort d'été, extra du brunch, cotisations comprises",
        value: "\u2212\u00a03\u202f045\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Démarrage, amortissements, intérêts",
        detail: "12\u202f500\u00a0€ d'investissements, les intérêts",
        value: "\u2212\u00a03\u202f142\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Résultat avant cotisations",
        detail: null,
        value: "25\u202f304\u00a0€",
        tone: "plain",
        total: true,
        part: null,
      },
      {
        label: "Cotisations",
        detail: "13\u00a0% du chiffre d'affaires, le taux que tu as donné",
        value: "\u2212\u00a07\u202f100\u00a0€",
        tone: "plain",
        total: false,
        part: "contributions",
      },
      {
        label: "Ce qui te reste",
        detail: "1\u202f517\u00a0€ par mois en moyenne",
        value: "18\u202f204\u00a0€",
        tone: "warn",
        total: true,
        part: null,
      },
    ],
  },
  breakEven: {
    title: "Seuil de rentabilité",
    subtitle: "chiffre d'affaires sur l'année",
    value: "54\u202f614\u00a0€ prévus",
    tone: "warn",
    fill: "78.02",
    marks: [
      {
        label: "28\u202f459\u00a0€ sans te verser",
        at: "40.66",
      },
      {
        label: "59\u202f493\u00a0€ pour 1\u202f800\u00a0€ net par mois",
        at: "84.99",
      },
    ],
    said: "Il manque 4\u202f880\u00a0€ de ventes sur l'année pour te verser 1\u202f800\u00a0€ par mois.",
  },
  sales: {
    title: "Par vente",
    rows: [
      {
        id: "d2000000-0000-4000-8000-000000000001",
        name: "Salon de thé",
        way: "visitors_and_basket",
        wayShown: "Fréquentation × panier",
        turnover: "29\u202f908\u00a0€",
        variableCosts: "3\u202f070\u00a0€",
        marginRate: "90\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000002",
        name: "Marché du samedi",
        way: "by_market",
        wayShown: "Par marché",
        turnover: "15\u202f356\u00a0€",
        variableCosts: "5\u202f277\u00a0€",
        marginRate: "66\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000003",
        name: "Brunch du dimanche",
        way: "gathering",
        wayShown: "Rendez-vous",
        turnover: "5\u202f350\u00a0€",
        variableCosts: "529\u00a0€",
        marginRate: "90\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000004",
        name: "Goûters d'entreprise",
        way: "amount_over_the_year",
        wayShown: "Montant sur l'année",
        turnover: "4\u202f000\u00a0€",
        variableCosts: "628\u00a0€",
        marginRate: "84\u00a0%",
        marginTone: "good",
      },
    ],
  },
  whatIsLeft: {
    title: "Ce qui te reste",
    subtitle: "par mois en moyenne",
    value: "1\u202f517\u00a0€",
    bound: null,
    againstTheAim: {
      aim: "objectif 1\u202f800\u00a0€ net",
      said: "283\u00a0€ sous l'objectif",
      tone: "warn",
    },
    hourly: "Soit 13,19\u00a0€ de l'heure sur 115 h, pour 20,00\u00a0€ visés.",
    text: "Les amortissements sont comptés, ils ne sortent pas du compte.",
    missing: [],
  },
  busiestMonth: {
    title: "Le temps de travail",
    subtitle: "le mois le plus chargé",
    value: "57 h",
    unit: "en juillet, sur 115 h",
    fill: "49.31",
    barLabel: "57 h de travail sur 115 h",
    text: "Le travail des étapes de tes recettes et de tes rendez-vous, sans le service en salle.",
  },
  restsOn: {
    title: "Sur quoi il repose",
    subtitle: "au 30 nov. 2026",
    lines: [
      {
        label: "Coûts",
        detail: "au coût complet des recettes",
        value: "à jour",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Statut",
        detail: "sans TVA, Établissement",
        value: "franchise",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Ventes mesurées",
        detail: "sur tes ventes passées",
        value: "7\u00a0%",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Dépenses sur devis ou contrat",
        detail: "charges et investissements",
        value: "81\u00a0%",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Jours d'ouverture",
        detail: "janvier fermé",
        value: "251 jours",
        tone: "plain",
        total: false,
        part: null,
      },
    ],
  },
};

/** The summary of the first year of "Prudent". */
export const SUMMARY_OF_PRUDENT: ShownForecastSummary = {
  toolbar: {
    title: "Synthèse 2027",
    subtitle: "La première année, scénario Prudent",
  },
  incomplete: null,
  statement: {
    title: "La première année",
    subtitle: "en euros, sans TVA",
    lines: [
      {
        label: "Chiffre d'affaires",
        detail: "4 ventes sur 11 mois ouverts",
        value: "42\u202f891\u00a0€",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Matière, emballages et énergie",
        detail: "au coût des recettes",
        value: "\u2212\u00a04\u202f855\u00a0€",
        tone: "plain",
        total: false,
        part: "material",
      },
      {
        label: "Frais des canaux",
        detail:
          "emplacements, forfaits par pièce, carte bancaire 1,75\u00a0%, hygiène et entretien 1\u00a0%",
        value: "\u2212\u00a02\u202f622\u00a0€",
        tone: "plain",
        total: false,
        part: "channel_fees",
      },
      {
        label: "Marge sur coûts variables",
        detail: "82,6\u00a0% du chiffre d'affaires",
        value: "35\u202f414\u00a0€",
        tone: "plain",
        total: true,
        part: null,
      },
      {
        label: "Charges fixes et annuelles",
        detail: "celles de l'établissement, CFE, Contrôle des extincteurs",
        value: "\u2212\u00a013\u202f620\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Personnel",
        detail: "renfort d'été, extra du brunch, cotisations comprises",
        value: "\u2212\u00a03\u202f045\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Démarrage, amortissements, intérêts",
        detail: "12\u202f500\u00a0€ d'investissements, les intérêts",
        value: "\u2212\u00a03\u202f142\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Résultat avant cotisations",
        detail: null,
        value: "15\u202f607\u00a0€",
        tone: "plain",
        total: true,
        part: null,
      },
      {
        label: "Cotisations",
        detail: "13\u00a0% du chiffre d'affaires, le taux que tu as donné",
        value: "\u2212\u00a05\u202f576\u00a0€",
        tone: "plain",
        total: false,
        part: "contributions",
      },
      {
        label: "Ce qui te reste",
        detail: "836\u00a0€ par mois en moyenne",
        value: "10\u202f031\u00a0€",
        tone: "warn",
        total: true,
        part: null,
      },
    ],
  },
  breakEven: {
    title: "Seuil de rentabilité",
    subtitle: "chiffre d'affaires sur l'année",
    value: "42\u202f891\u00a0€ prévus",
    tone: "warn",
    fill: "61.27",
    marks: [
      {
        label: "28\u202f472\u00a0€ sans te verser",
        at: "40.67",
      },
      {
        label: "59\u202f521\u00a0€ pour 1\u202f800\u00a0€ net par mois",
        at: "85.03",
      },
    ],
    said: "Il manque 16\u202f630\u00a0€ de ventes sur l'année pour te verser 1\u202f800\u00a0€ par mois.",
  },
  sales: {
    title: "Par vente",
    rows: [
      {
        id: "d2000000-0000-4000-8000-000000000001",
        name: "Salon de thé",
        way: "visitors_and_basket",
        wayShown: "Fréquentation × panier",
        turnover: "23\u202f926\u00a0€",
        variableCosts: "2\u202f456\u00a0€",
        marginRate: "90\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000002",
        name: "Marché du samedi",
        way: "by_market",
        wayShown: "Par marché",
        turnover: "12\u202f285\u00a0€",
        variableCosts: "4\u202f222\u00a0€",
        marginRate: "66\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000003",
        name: "Brunch du dimanche",
        way: "gathering",
        wayShown: "Rendez-vous",
        turnover: "4\u202f280\u00a0€",
        variableCosts: "423\u00a0€",
        marginRate: "90\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000004",
        name: "Goûters d'entreprise",
        way: "amount_over_the_year",
        wayShown: "Montant sur l'année",
        turnover: "2\u202f400\u00a0€",
        variableCosts: "377\u00a0€",
        marginRate: "84\u00a0%",
        marginTone: "good",
      },
    ],
  },
  whatIsLeft: {
    title: "Ce qui te reste",
    subtitle: "par mois en moyenne",
    value: "836\u00a0€",
    bound: null,
    againstTheAim: {
      aim: "objectif 1\u202f800\u00a0€ net",
      said: "964\u00a0€ sous l'objectif",
      tone: "warn",
    },
    hourly: "Soit 7,27\u00a0€ de l'heure sur 115 h, pour 20,00\u00a0€ visés.",
    text: "Les amortissements sont comptés, ils ne sortent pas du compte.",
    missing: [],
  },
  busiestMonth: {
    title: "Le temps de travail",
    subtitle: "le mois le plus chargé",
    value: "45 h",
    unit: "en juillet, sur 115 h",
    fill: "39.52",
    barLabel: "45 h de travail sur 115 h",
    text: "Le travail des étapes de tes recettes et de tes rendez-vous, sans le service en salle.",
  },
  restsOn: {
    title: "Sur quoi il repose",
    subtitle: "au 30 nov. 2026",
    lines: [
      {
        label: "Coûts",
        detail: "au coût complet des recettes",
        value: "à jour",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Statut",
        detail: "sans TVA, Établissement",
        value: "franchise",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Ventes mesurées",
        detail: "sur tes ventes passées",
        value: "6\u00a0%",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Dépenses sur devis ou contrat",
        detail: "charges et investissements",
        value: "81\u00a0%",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Jours d'ouverture",
        detail: "janvier fermé",
        value: "251 jours",
        tone: "plain",
        total: false,
        part: null,
      },
    ],
  },
};

/**
 * The summary of the base once "Commandes de fêtes" is added, 3 600 € over the year on Commande,
 * the card taken on it (`Previsionnel-incomplet`): the identifier of the sale an example of the
 * stage, the core making one of its own.
 */
export const SUMMARY_INCOMPLETE: ShownForecastSummary = {
  toolbar: {
    title: "Synthèse 2027",
    subtitle: "La première année, scénario de base, 1 coût incomplet",
  },
  incomplete: {
    title: "Au plus 1\u202f699\u00a0€ par mois pour toi",
    text: "Le coût de «\u202fCommandes de fêtes\u202f» est compté sans ce qui manque.",
    missing: [
      {
        label: "Purée de framboise",
        detail: "aucune offre, donc aucun prix, dans Entremets framboise pistache",
        action: "Donner un prix",
        opens: "article",
        id: "20000000-0000-4000-8000-000000000010",
      },
      {
        label: "Four à sole",
        detail: "appareil inconnu, étape 3, dans Entremets framboise pistache",
        action: "Voir la recette",
        opens: "recipe",
        id: "60000000-0000-4000-8000-000000000010",
      },
    ],
  },
  statement: {
    title: "La première année",
    subtitle: "en euros, sans TVA",
    lines: [
      {
        label: "Chiffre d'affaires",
        detail: "5 ventes sur 11 mois ouverts",
        value: "58\u202f214\u00a0€",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Matière, emballages et énergie",
        detail:
          "au coût des recettes, sans «\u202fPurée de framboise\u202f» et «\u202fFour à sole\u202f»",
        value: "au moins \u2212\u00a07\u202f046\u00a0€",
        tone: "warn",
        total: false,
        part: "material",
      },
      {
        label: "Frais des canaux",
        detail:
          "emplacements, forfaits par pièce, carte bancaire 1,75\u00a0%, hygiène et entretien 1\u00a0%",
        value: "\u2212\u00a03\u202f405\u00a0€",
        tone: "plain",
        total: false,
        part: "channel_fees",
      },
      {
        label: "Marge sur coûts variables",
        detail: "au plus 82,0\u00a0% du chiffre d'affaires",
        value: "au plus 47\u202f764\u00a0€",
        tone: "warn",
        total: true,
        part: null,
      },
      {
        label: "Charges fixes et annuelles",
        detail: "celles de l'établissement, CFE, Contrôle des extincteurs",
        value: "\u2212\u00a013\u202f620\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Personnel",
        detail: "renfort d'été, extra du brunch, cotisations comprises",
        value: "\u2212\u00a03\u202f045\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Démarrage, amortissements, intérêts",
        detail: "12\u202f500\u00a0€ d'investissements, les intérêts",
        value: "\u2212\u00a03\u202f142\u00a0€",
        tone: "plain",
        total: false,
        part: "charges",
      },
      {
        label: "Résultat avant cotisations",
        detail: null,
        value: "au plus 27\u202f957\u00a0€",
        tone: "warn",
        total: true,
        part: null,
      },
      {
        label: "Cotisations",
        detail: "13\u00a0% du chiffre d'affaires, le taux que tu as donné",
        value: "\u2212\u00a07\u202f568\u00a0€",
        tone: "plain",
        total: false,
        part: "contributions",
      },
      {
        label: "Ce qui te reste",
        detail: "au plus 1\u202f699\u00a0€ par mois en moyenne",
        value: "au plus 20\u202f389\u00a0€",
        tone: "warn",
        total: true,
        part: null,
      },
    ],
  },
  breakEven: {
    title: "Seuil de rentabilité",
    subtitle: "chiffre d'affaires sur l'année",
    value: "58\u202f214\u00a0€ prévus",
    tone: "warn",
    fill: "83.16",
    marks: [
      {
        label: "au moins 28\u202f686\u00a0€ sans te verser",
        at: "40.98",
      },
      {
        label: "au moins 59\u202f968\u00a0€ pour 1\u202f800\u00a0€ net par mois",
        at: "85.67",
      },
    ],
    said: "Le seuil attend ce qui manque\u202f: sans lui, il ne peut qu'être plus haut.",
  },
  sales: {
    title: "Par vente",
    rows: [
      {
        id: "d2000000-0000-4000-8000-000000000001",
        name: "Salon de thé",
        way: "visitors_and_basket",
        wayShown: "Fréquentation × panier",
        turnover: "29\u202f908\u00a0€",
        variableCosts: "3\u202f070\u00a0€",
        marginRate: "90\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000002",
        name: "Marché du samedi",
        way: "by_market",
        wayShown: "Par marché",
        turnover: "15\u202f356\u00a0€",
        variableCosts: "5\u202f277\u00a0€",
        marginRate: "66\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000003",
        name: "Brunch du dimanche",
        way: "gathering",
        wayShown: "Rendez-vous",
        turnover: "5\u202f350\u00a0€",
        variableCosts: "529\u00a0€",
        marginRate: "90\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000004",
        name: "Goûters d'entreprise",
        way: "amount_over_the_year",
        wayShown: "Montant sur l'année",
        turnover: "4\u202f000\u00a0€",
        variableCosts: "628\u00a0€",
        marginRate: "84\u00a0%",
        marginTone: "good",
      },
      {
        id: "d2000000-0000-4000-8000-000000000005",
        name: "Commandes de fêtes",
        way: "amount_over_the_year",
        wayShown: "Montant sur l'année",
        turnover: "3\u202f600\u00a0€",
        variableCosts: "au moins 947\u00a0€",
        marginRate: "au plus 74\u00a0%",
        marginTone: "warn",
      },
    ],
  },
  whatIsLeft: {
    title: "Ce qui te reste",
    subtitle: "par mois en moyenne, incomplet",
    value: "1\u202f699\u00a0€",
    bound: "au plus",
    againstTheAim: null,
    hourly: null,
    text: "Comparé à l'objectif de 1\u202f800\u00a0€ net une fois le prix donné.",
    missing: [
      {
        label: "Purée de framboise",
        detail: "aucune offre, donc aucun prix, dans Entremets framboise pistache",
        action: "Donner un prix",
        opens: "article",
        id: "20000000-0000-4000-8000-000000000010",
      },
      {
        label: "Four à sole",
        detail: "appareil inconnu, étape 3, dans Entremets framboise pistache",
        action: "Voir la recette",
        opens: "recipe",
        id: "60000000-0000-4000-8000-000000000010",
      },
    ],
  },
  busiestMonth: {
    title: "Le temps de travail",
    subtitle: "le mois le plus chargé",
    value: "58 h",
    unit: "en juillet, sur 115 h",
    fill: "50.57",
    barLabel: "58 h de travail sur 115 h",
    text: "Le travail des étapes de tes recettes et de tes rendez-vous, sans le service en salle.",
  },
  restsOn: {
    title: "Sur quoi il repose",
    subtitle: "au 30 nov. 2026",
    lines: [
      {
        label: "Coûts",
        detail: "14 sur 15 recettes au coût complet",
        value: "2 manquent",
        tone: "warn",
        total: false,
        part: null,
      },
      {
        label: "Statut",
        detail: "sans TVA, Établissement",
        value: "franchise",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Ventes mesurées",
        detail: "sur tes ventes passées",
        value: "7\u00a0%",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Dépenses sur devis ou contrat",
        detail: "charges et investissements",
        value: "81\u00a0%",
        tone: "plain",
        total: false,
        part: null,
      },
      {
        label: "Jours d'ouverture",
        detail: "janvier fermé",
        value: "251 jours",
        tone: "plain",
        total: false,
        part: null,
      },
    ],
  },
};

/** The purée de framboise, the article "Donner un prix" opens. */
export const PUREE_DE_FRAMBOISE = "20000000-0000-4000-8000-000000000010";

/** The entremets framboise pistache, the recipe "Voir la recette incomplète" opens. */
export const ENTREMETS = "60000000-0000-4000-8000-000000000010";

/** What the sidebar counts of the forecast of the example data: 4 sales, 9 investments, 2 scenarios. */
export const COUNTED: ForecastInTheSidebar = {
  salesShown: "4",
  investmentsShown: "9",
  scenariosShown: "2",
};

/** The sidebar of the venue of the example data, its forecast counted, or none. */
export function sidebarWith(forecast: ForecastInTheSidebar | null): Sidebar {
  return {
    venueName: "Pâtisserie exemple",
    recipes: { toLookAtShown: "0", categories: [] },
    purchasing: { articlesShown: "0", suppliersShown: "0", invoicesShown: "0" },
    profitability: { channelsShown: "0", appliancesShown: "0" },
    activity: { requestsShown: "0" },
    forecast,
  };
}

/** Prévisionnel of the example data without its forecast: the sidebar and what the forecast needs. */
export function answerTheForecastNotStarted(page: Page): void {
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarWith(null) });
  answerCommand(page, { command: "readForecast", arguments: [null], answer: NOT_STARTED });
}

/**
 * Prévisionnel of the example data with its forecast: the sidebar counting it, the forecast, its
 * scenarios, and the summary of the base, or the one given, and of "Prudent"; Ventes and L'année
 * of both.
 */
export function answerTheForecast(page: Page, base: ShownForecastSummary = SUMMARY): void {
  answerCommand(page, { command: "readSidebar", arguments: [], answer: sidebarWith(COUNTED) });
  answerCommand(page, { command: "readForecast", arguments: [null], answer: STARTED });
  answerCommand(page, { command: "listScenarios", arguments: [], answer: SCENARIOS });
  answerCommand(page, { command: "readForecastSummary", arguments: [null], answer: base });
  answerCommand(page, {
    command: "readForecastSummary",
    arguments: [PRUDENT],
    answer: SUMMARY_OF_PRUDENT,
  });
  answerTheSalesOf(page, null);
  answerTheSalesOf(page, PRUDENT);
  answerCommand(page, { command: "readForecastYear", arguments: [null], answer: YEAR });
  answerCommand(page, {
    command: "readForecastYear",
    arguments: [PRUDENT],
    answer: YEAR_OF_PRUDENT,
  });
}

/**
 * Ventes of the base, `null`, or of "Prudent": its sales, its calendar and the inspector of the
 * salon, the first sale.
 */
export function answerTheSalesOf(page: Page, scenario: string | null): void {
  const isBase = scenario === null;
  answerCommand(page, {
    command: "listForecastSales",
    arguments: [scenario],
    answer: isBase ? SALES : SALES_OF_PRUDENT,
  });
  answerCommand(page, {
    command: "readCalendar",
    arguments: [scenario],
    answer: isBase ? CALENDAR : CALENDAR_OF_PRUDENT,
  });
  answerCommand(page, {
    command: "readForecastSale",
    arguments: [SALON.id, scenario],
    answer: isBase ? SALON : SALON_OF_PRUDENT,
  });
}
