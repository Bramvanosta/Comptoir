/** The paths of the web application, each a French word a person can read, declared here alone. */
export const Path = {
  /** The home page, the list of recipes (CPT-07.5): the entry Recettes leads there. */
  Home: "/",
  /**
   * A new recipe from the photo of its sheet (CPT-24.8): the menu of Nouvelle recette and the menu
   * Fichier lead there. Declared before the page of a recipe, whose identifier it is not.
   */
  RecipeFromAPhoto: "/recettes/depuis-une-photo",
  /** The page of one recipe (CPT-07.6), which its tile in the list opens. */
  Recipe: "/recettes/:id",
  /** The technical sheet of one recipe (CPT-07.7), the other mode of its page. */
  RecipeSheet: "/recettes/:id/fiche",
  /** The tab Étiquette of one recipe (CPT-26.9), its third mode: its allergens, values and label. */
  RecipeLabel: "/recettes/:id/etiquette",
  /** Articles (CPT-06.5, CPT-25.20), the first sub-entry of Achats: the entry Achats leads there. */
  Purchasing: "/achats",
  /** Fournisseurs (CPT-06.6), the second sub-entry of Achats. */
  Suppliers: "/achats/fournisseurs",
  /**
   * Factures (CPT-29.6), the invoices and their reading, the sub-entry of Achats after
   * Fournisseurs.
   */
  Invoices: "/achats/factures",
  /** The screen of one invoice (CPT-29.7), which its row in Factures opens. */
  Invoice: "/achats/factures/:id",
  /** Rapport (CPT-15.3), the supplier report, the last sub-entry of Achats. */
  SupplierReport: "/achats/rapport",
  /**
   * The page of one supplier in the report (CPT-15.12), which its row opens, "Rapport" staying
   * current; the day of "Depuis" kept as `?depuis=`.
   */
  SupplierReportOfASupplier: "/achats/rapport/fournisseurs/:id",
  /** Fournisseurs with one supplier selected in its inspector (CPT-15.12), which "Modifier" opens. */
  Supplier: "/achats/fournisseurs/:id",
  /** Articles with one article selected and in the inspector (CPT-25.20), which its row opens. */
  Article: "/achats/articles/:id",
  /**
   * The offers of one article compared (CPT-15.1), which "Comparer les offres" opens from the
   * report and from the inspector of the article, "Articles" staying current; the offer selected
   * kept as `?offre=`.
   */
  OfferComparison: "/achats/articles/:id/comparer",
  /**
   * Canaux (CPT-12.6, its screen CPT-13.5), the first entry of Rentabilité: the entry Rentabilité
   * and its item of Présentation (⌘3) lead there.
   */
  Channels: "/rentabilite/canaux",
  /** Établissement (CPT-12.6, its screen CPT-12.4), the second entry of Rentabilité. */
  Venue: "/rentabilite/etablissement",
  /** Appareils (CPT-12.6, its screen CPT-11.6), the third entry of Rentabilité. */
  Appliances: "/rentabilite/appareils",
  /**
   * Synthèse (CPT-27.10), the first entry of Prévisionnel: the entry Prévisionnel leads there, and
   * before the forecast is started it says what the forecast needs and starts it.
   */
  Forecast: "/previsionnel",
  /** Ventes, the sales of the forecast (CPT-27.11). */
  ForecastSales: "/previsionnel/ventes",
  /** L'année, the first year month by month (CPT-27.12). */
  ForecastYear: "/previsionnel/annee",
  /** Charges, the charges and the staff of the forecast (CPT-27.28), "Toi" kept as `?partie=toi`. */
  ForecastCharges: "/previsionnel/charges",
  /** Investissements (CPT-27.13). */
  ForecastInvestments: "/previsionnel/investissements",
  /** Financement, what pays the start (CPT-27.13). */
  ForecastFinancing: "/previsionnel/financement",
  /** Trésorerie, the cash plan of the first year (CPT-27.29). */
  ForecastCash: "/previsionnel/tresorerie",
  /** Sur 3 ans, the three years (CPT-27.29). */
  ForecastThreeYears: "/previsionnel/trois-ans",
  /** Scénarios (CPT-27.14). */
  ForecastScenarios: "/previsionnel/scenarios",
  /** The journal of changes (CPT-09.3): the entry Activité leads there. */
  Activity: "/activite",
  /**
   * The window Réglages (CPT-25.28), the settings of this station: the shell opens its own window
   * at this path (`tauri.conf.json`), on "Réglages" (⌘,) and from "Aller à".
   */
  Settings: "/reglages",
  /**
   * The window of the notes of an update (CPT-25.29): the shell opens its own window at this path
   * (`tauri.conf.json`), on "Nouveautés" and on "Rechercher les mises à jour".
   */
  UpdateNotes: "/mise-a-jour",
} as const;
export type Path = (typeof Path)[keyof typeof Path];

/**
 * The parameters of the home page that keep one group of the recipes, which the sub-entries of
 * Recettes lead to: `?a-regarder` the recipes to look at on the channel shown (CPT-14.4),
 * `?categorie=<id>` the recipes of one category.
 */
export const HomeParameter = { ToLookAt: "a-regarder", Category: "categorie" } as const;
export type HomeParameter = (typeof HomeParameter)[keyof typeof HomeParameter];

/**
 * The parameters of the supplier report and of the page of one of its suppliers (CPT-15.12):
 * `?depuis=<day>` the day "Depuis" chose, as the wire writes it, which back finds again;
 * `?fournisseur=<id>` the supplier whose page the report opened last, its row selected.
 */
export const ReportParameter = { Since: "depuis", Supplier: "fournisseur" } as const;
export type ReportParameter = (typeof ReportParameter)[keyof typeof ReportParameter];

/**
 * The parameter of the comparison of the offers of an article (CPT-15.1): `?offre=<id>` the offer
 * selected, the cheapest that is not the preferred one when none is given.
 */
export const ComparisonParameter = { Offer: "offre" } as const;
export type ComparisonParameter = (typeof ComparisonParameter)[keyof typeof ComparisonParameter];

/**
 * The parameter of the address of an article that opens the form of a new offer in its inspector,
 * as "Ajouter une offre" of the comparison of its offers does (CPT-15.1): `?nouvelle-offre`, its
 * value the variant the offer goes into, empty for an article without variants.
 */
export const ArticleParameter = { NewOffer: "nouvelle-offre" } as const;
export type ArticleParameter = (typeof ArticleParameter)[keyof typeof ArticleParameter];

/**
 * The parameters of Charges of the forecast: `?partie=toi` opens "Toi", where the contribution
 * rate and the pay aimed for are given, which "Les donner" opens (CPT-27.10); `?charge=<id>`
 * selects a charge, which a dated change of Sur 3 ans opens (CPT-27.29).
 */
export const ForecastChargesParameter = { Part: "partie", Charge: "charge" } as const;
export type ForecastChargesParameter =
  (typeof ForecastChargesParameter)[keyof typeof ForecastChargesParameter];

/** The parts of Charges of the forecast a path may open, by the value of `?partie=`. */
export const ForecastChargesPart = { You: "toi" } as const;
export type ForecastChargesPart = (typeof ForecastChargesPart)[keyof typeof ForecastChargesPart];
