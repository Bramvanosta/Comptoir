import type {
  ForecastDossierChoice,
  ForecastExportChoice,
  ShownForecastExport,
} from "../api/bindings.ts";
import { SUMMARY_INCOMPLETE } from "./forecast-of-the-example.ts";

// Examples: the sheet "Exporter le prévisionnel" on the fictional example data of M4, its venue
// made not subject to VAT, as the core answers it on the set's today (CPT-27.15, CPT-27.16): every
// part checked but the full costs, every page of the dossier, the base and its two scenarios
// checked; and once "Commandes de fêtes" is added, what its cost leaves out. The core's own tests
// assert it (`forecast_workbook.rs`, `forecast_dossier.rs`).

/** The parts as the core offers them, every one checked but the full costs. */
const PARTS: ShownForecastExport["parts"] = [
  { key: "summary", label: "Synthèse", detail: null, checked: true },
  {
    key: "assumptions",
    label: "Hypothèses et leurs notes",
    detail: "ventes, calendrier, charges",
    checked: true,
  },
  { key: "income_statement", label: "Compte de résultat", detail: "3 ans", checked: true },
  { key: "cash_plan", label: "Plan de trésorerie", detail: "les 12 mois de 2027", checked: true },
  { key: "financing_plan", label: "Plan de financement", detail: "3 ans", checked: true },
  { key: "break_even", label: "Seuil de rentabilité", detail: null, checked: true },
  {
    key: "investments",
    label: "Investissements et amortissements",
    detail: null,
    checked: true,
  },
  { key: "loans", label: "Prêts", detail: "les échéanciers", checked: true },
  {
    key: "full_costs",
    label: "Coûts complets des recettes",
    detail: "le détail de chaque recette",
    checked: false,
  },
];

/** The pages of the dossier as the core offers them, each checked (CPT-27.16, CPT-27.33). */
const PAGES: ShownForecastExport["pages"] = [
  { key: "cover", label: "Couverture", detail: "les chiffres clés", checked: true },
  { key: "project", label: "Le projet", detail: "ta présentation", checked: true },
  { key: "sales", label: "Les ventes", detail: "une par une, puis mois par mois", checked: true },
  { key: "assumptions", label: "Hypothèses", detail: "écrites, avec leurs sources", checked: true },
  { key: "charges", label: "Les charges", detail: "fourchettes et sources", checked: true },
  { key: "income_statement", label: "Compte de résultat et seuil", detail: "3 ans", checked: true },
  { key: "cash_plan", label: "Plan de trésorerie", detail: "les 12 mois de 2027", checked: true },
  { key: "financing", label: "Financement", detail: "plan, investissements, prêts", checked: true },
  {
    key: "scenarios",
    label: "Scénarios et sensibilité",
    detail: "base, prudent, ambitieux, ventes ± 10 et 20 %",
    checked: true,
  },
];

/** The base and the two scenarios of the example, each checked. */
const SCENARIOS: ShownForecastExport["scenarios"] = [
  { id: null, name: "Base", checked: true },
  { id: "db000000-0000-4000-8000-000000000001", name: "Prudent", checked: true },
  { id: "db000000-0000-4000-8000-000000000002", name: "Ambitieux", checked: true },
];

/**
 * What the dossier says of the project before anything is typed (CPT-27.16): no presentation and
 * no fact, the activity and the opening the dossier writes without them.
 */
const PROJECT: ShownForecastExport["project"] = {
  presentation: null,
  activity: null,
  activityByDefault: "salon de thé, marché du samedi, brunch du dimanche, goûters d'entreprise",
  place: null,
  opening: null,
  openingByDefault: "février 2027",
  status: null,
};

/** The sheet as it opens (`Previsionnel-export`). */
export const EXPORT: ShownForecastExport = {
  incomplete: null,
  incompleteInTheDossier: null,
  project: PROJECT,
  parts: PARTS,
  pages: PAGES,
  scenarios: SCENARIOS,
};

/** The sheet once "Commandes de fêtes" is added (`Previsionnel-export-incomplet`). */
export const EXPORT_INCOMPLETE: ShownForecastExport = {
  incomplete: {
    title: "Un coût manque",
    text: "Le coût de « Commandes de fêtes » est compté sans ce qui manque. Le classeur le dit en note de la synthèse et de chaque chiffre qu'il touche.",
    missing: SUMMARY_INCOMPLETE.incomplete?.missing ?? [],
  },
  incompleteInTheDossier: {
    title: "Un coût manque",
    text: "Le coût de « Commandes de fêtes » est compté sans ce qui manque. Le dossier le dit en note de la couverture et de chaque chiffre qu'il touche.",
    missing: SUMMARY_INCOMPLETE.incomplete?.missing ?? [],
  },
  project: {
    ...PROJECT,
    activityByDefault: `${PROJECT.activityByDefault}, commandes de fêtes`,
  },
  parts: PARTS,
  pages: PAGES,
  scenarios: SCENARIOS,
};

/** What "Exporter" sends on "Dossier PDF" as it opens: every page, the base and both scenarios. */
export const DOSSIER_AS_IT_OPENS: ForecastDossierChoice = {
  pages: [
    "cover",
    "project",
    "sales",
    "assumptions",
    "charges",
    "income_statement",
    "cash_plan",
    "financing",
    "scenarios",
  ],
  scenarios: [null, "db000000-0000-4000-8000-000000000001", "db000000-0000-4000-8000-000000000002"],
};

/** What "Exporter" sends as the sheet opens: every part checked, the base and both scenarios. */
export const CHOSEN_AS_IT_OPENS: ForecastExportChoice = {
  parts: [
    "summary",
    "assumptions",
    "income_statement",
    "cash_plan",
    "financing_plan",
    "break_even",
    "investments",
    "loans",
  ],
  scenarios: [null, "db000000-0000-4000-8000-000000000001", "db000000-0000-4000-8000-000000000002"],
};
