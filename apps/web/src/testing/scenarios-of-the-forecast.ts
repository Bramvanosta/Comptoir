import type {
  ErrorDto,
  ShownBaseScenario,
  ShownForecastSummary,
  ShownScenario,
  ShownScenarioChoices,
  ShownScenarios,
} from "../api/bindings.ts";

// Examples: the scenarios of the forecast of the fictional example data of M4 (CPT-27.19), its venue
// made not subject to VAT, as the core answers them on the set's today, 30 November 2026 (CPT-27.24,
// CPT-27.14), dumped once from the core on SQLite by a test not committed: the base chosen,
// "Prudent" and "Ambitieux", the summary of "Ambitieux", what a change can set, the change of the
// goûters removed, "Sans marché" created then its market at 0 a month, "Prudent" deleted then
// brought back, and two refusals.

/** "Ambitieux", the second scenario. */
export const AMBITIEUX = "db000000-0000-4000-8000-000000000002";

/** "Sans marché", the scenario created. */
export const SANS_MARCHE_ID = "db000000-0000-4000-8000-000000000003";

/** The change of the goûters in "Prudent". */
export const GOUTERS_CHANGE = "dc000000-0000-4000-8000-000000000002";

/** The base chosen: it changes nothing; 1 517 € a month, 283 € under the aim, at its lowest 5 754 € at the end of March. */
export const BASE_SCENARIO: ShownBaseScenario = {
  changes: {
    rows: [],
    subtitle: "aucun changement",
    title: "Ce qui change",
  },
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin mars",
        part: null,
        tone: "plain",
        total: false,
        value: "5\u202f754\u00a0€",
      },
      subtitle: "base",
      text: "Avec tes prélèvements. Un scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "283\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, base",
      title: "Ce qui te reste",
      tone: "plain",
      value: "1\u202f517\u00a0€",
    },
  },
  said: "La base est ton prévisionnel tel que tu l'as écrit\u202f: elle ne change rien. Un scénario en est une copie avec ce qu'il change, comparée à elle ligne à ligne.",
  scenarios: {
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
    toolbar: {
      subtitle: "2 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** "Prudent": every sale at 80 % and the goûters at 3 000 €; − 11 723 € of turnover, 836 € a month, 964 € under the aim. */
export const PRUDENT_SCENARIO: ShownScenario = {
  changes: {
    rows: [
      {
        after: "80\u00a0%",
        before: "100\u00a0%",
        id: "dc000000-0000-4000-8000-000000000001",
        objectId: null,
        of: "every_sale",
        subtitle: "clients, volumes, participants",
        title: "Toutes les ventes",
        tone: "bad",
        way: null,
      },
      {
        after: "3\u202f000\u00a0€",
        before: "4\u202f000\u00a0€",
        id: "dc000000-0000-4000-8000-000000000002",
        objectId: "d2000000-0000-4000-8000-000000000004",
        of: "sale",
        subtitle: "montant sur l'année",
        title: "Goûters d'entreprise",
        tone: "bad",
        way: "amount_over_the_year",
      },
    ],
    subtitle: "2 changements",
    title: "Ce qui change",
  },
  comparison: {
    columns: ["Base", "Prudent", "Écart"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "42\u202f891\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a011\u202f723\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "7\u202f477\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a02\u202f026\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "5\u202f576\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f524\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "836\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0681\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Ce qui te reste, par mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "281\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a05\u202f473\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Trésorerie au plus bas",
        total: false,
      },
    ],
    subtitle: "la première année",
    title: "Comparé à la base",
  },
  id: "db000000-0000-4000-8000-000000000001",
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin décembre",
        part: null,
        tone: "plain",
        total: false,
        value: "281\u00a0€",
      },
      subtitle: "prudent",
      text: "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "964\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, prudent",
      title: "Ce qui te reste",
      tone: "plain",
      value: "836\u00a0€",
    },
  },
  name: "Prudent",
  scenarios: {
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
    toolbar: {
      subtitle: "2 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** "Ambitieux", the second scenario. */
export const AMBITIEUX_SCENARIO: ShownScenario = {
  changes: {
    rows: [
      {
        after: "115\u00a0%",
        before: "100\u00a0%",
        id: "dc000000-0000-4000-8000-000000000003",
        objectId: null,
        of: "every_sale",
        subtitle: "clients, volumes, participants",
        title: "Toutes les ventes",
        tone: "good",
        way: null,
      },
    ],
    subtitle: "1 changement",
    title: "Ce qui change",
  },
  comparison: {
    columns: ["Base", "Ambitieux", "Écart"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "62\u202f806\u00a0€",
            tone: "plain",
          },
          {
            text: "+\u00a08\u202f192\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "10\u202f929\u00a0€",
            tone: "plain",
          },
          {
            text: "+\u00a01\u202f425\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "8\u202f165\u00a0€",
            tone: "plain",
          },
          {
            text: "+\u00a01\u202f065\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "1\u202f992\u00a0€",
            tone: "plain",
          },
          {
            text: "+\u00a0475\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Ce qui te reste, par mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "6\u202f551\u00a0€",
            tone: "plain",
          },
          {
            text: "+\u00a0797\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Trésorerie au plus bas",
        total: false,
      },
    ],
    subtitle: "la première année",
    title: "Comparé à la base",
  },
  id: "db000000-0000-4000-8000-000000000002",
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin mars",
        part: null,
        tone: "plain",
        total: false,
        value: "6\u202f551\u00a0€",
      },
      subtitle: "ambitieux",
      text: "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "192\u00a0€ au-dessus",
        tone: "good",
      },
      subtitle: "par mois, ambitieux",
      title: "Ce qui te reste",
      tone: "plain",
      value: "1\u202f992\u00a0€",
    },
  },
  name: "Ambitieux",
  scenarios: {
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
    toolbar: {
      subtitle: "2 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** The summary of the first year of "Ambitieux". */
export const SUMMARY_OF_AMBITIEUX: ShownForecastSummary = {
  breakEven: {
    fill: "78.51",
    marks: [
      {
        at: "35.57",
        label: "28\u202f459\u00a0€ sans te verser",
      },
      {
        at: "74.37",
        label: "59\u202f493\u00a0€ pour 1\u202f800\u00a0€ net par mois",
      },
    ],
    said: "Au-dessus du seuil de 3\u202f313\u00a0€ sur l'année.",
    subtitle: "chiffre d'affaires sur l'année",
    title: "Seuil de rentabilité",
    tone: "good",
    value: "62\u202f806\u00a0€ prévus",
  },
  busiestMonth: {
    barLabel: "64 h de travail sur 115 h",
    fill: "55.93",
    subtitle: "le mois le plus chargé",
    text: "Le travail des étapes de tes recettes et de tes rendez-vous, sans le service en salle.",
    title: "Le temps de travail",
    unit: "en juillet, sur 115 h",
    value: "64 h",
  },
  incomplete: null,
  restsOn: {
    lines: [
      {
        detail: "au coût complet des recettes",
        label: "Coûts",
        part: null,
        tone: "plain",
        total: false,
        value: "à jour",
      },
      {
        detail: "sans TVA, Établissement",
        label: "Statut",
        part: null,
        tone: "plain",
        total: false,
        value: "franchise",
      },
      {
        detail: "sur tes ventes passées",
        label: "Ventes mesurées",
        part: null,
        tone: "plain",
        total: false,
        value: "7\u00a0%",
      },
      {
        detail: "charges et investissements",
        label: "Dépenses sur devis ou contrat",
        part: null,
        tone: "plain",
        total: false,
        value: "81\u00a0%",
      },
      {
        detail: "janvier fermé",
        label: "Jours d'ouverture",
        part: null,
        tone: "plain",
        total: false,
        value: "251 jours",
      },
    ],
    subtitle: "au 30 nov. 2026",
    title: "Sur quoi il repose",
  },
  sales: {
    rows: [
      {
        id: "d2000000-0000-4000-8000-000000000001",
        marginRate: "90\u00a0%",
        marginTone: "good",
        name: "Salon de thé",
        turnover: "34\u202f394\u00a0€",
        variableCosts: "3\u202f531\u00a0€",
        way: "visitors_and_basket",
        wayShown: "Fréquentation × panier",
      },
      {
        id: "d2000000-0000-4000-8000-000000000002",
        marginRate: "66\u00a0%",
        marginTone: "good",
        name: "Marché du samedi",
        turnover: "17\u202f659\u00a0€",
        variableCosts: "6\u202f068\u00a0€",
        way: "by_market",
        wayShown: "Par marché",
      },
      {
        id: "d2000000-0000-4000-8000-000000000003",
        marginRate: "90\u00a0%",
        marginTone: "good",
        name: "Brunch du dimanche",
        turnover: "6\u202f153\u00a0€",
        variableCosts: "608\u00a0€",
        way: "gathering",
        wayShown: "Rendez-vous",
      },
      {
        id: "d2000000-0000-4000-8000-000000000004",
        marginRate: "84\u00a0%",
        marginTone: "good",
        name: "Goûters d'entreprise",
        turnover: "4\u202f600\u00a0€",
        variableCosts: "722\u00a0€",
        way: "amount_over_the_year",
        wayShown: "Montant sur l'année",
      },
    ],
    title: "Par vente",
  },
  statement: {
    lines: [
      {
        detail: "4 ventes sur 11 mois ouverts",
        label: "Chiffre d'affaires",
        part: null,
        tone: "plain",
        total: false,
        value: "62\u202f806\u00a0€",
      },
      {
        detail: "au coût des recettes",
        label: "Matière, emballages et énergie",
        part: "material",
        tone: "plain",
        total: false,
        value: "\u2212\u00a07\u202f127\u00a0€",
      },
      {
        detail:
          "emplacements, forfaits par pièce, carte bancaire 1,75\u00a0%, hygiène et entretien 1\u00a0%",
        label: "Frais des canaux",
        part: "channel_fees",
        tone: "plain",
        total: false,
        value: "\u2212\u00a03\u202f801\u00a0€",
      },
      {
        detail: "82,6\u00a0% du chiffre d'affaires",
        label: "Marge sur coûts variables",
        part: null,
        tone: "plain",
        total: true,
        value: "51\u202f877\u00a0€",
      },
      {
        detail: "celles de l'établissement, CFE, Contrôle des extincteurs",
        label: "Charges fixes et annuelles",
        part: "charges",
        tone: "plain",
        total: false,
        value: "\u2212\u00a013\u202f620\u00a0€",
      },
      {
        detail: "renfort d'été, extra du brunch, cotisations comprises",
        label: "Personnel",
        part: "charges",
        tone: "plain",
        total: false,
        value: "\u2212\u00a03\u202f045\u00a0€",
      },
      {
        detail: "12\u202f500\u00a0€ d'investissements, les intérêts",
        label: "Démarrage, amortissements, intérêts",
        part: "charges",
        tone: "plain",
        total: false,
        value: "\u2212\u00a03\u202f142\u00a0€",
      },
      {
        detail: null,
        label: "Résultat avant cotisations",
        part: null,
        tone: "plain",
        total: true,
        value: "32\u202f070\u00a0€",
      },
      {
        detail: "13\u00a0% du chiffre d'affaires, le taux que tu as donné",
        label: "Cotisations",
        part: "contributions",
        tone: "plain",
        total: false,
        value: "\u2212\u00a08\u202f165\u00a0€",
      },
      {
        detail: "1\u202f992\u00a0€ par mois en moyenne",
        label: "Ce qui te reste",
        part: null,
        tone: "plain",
        total: true,
        value: "23\u202f906\u00a0€",
      },
    ],
    subtitle: "en euros, sans TVA",
    title: "La première année",
  },
  toolbar: {
    subtitle: "La première année, scénario Ambitieux",
    title: "Synthèse 2027",
  },
  whatIsLeft: {
    againstTheAim: {
      aim: "objectif 1\u202f800\u00a0€ net",
      said: "192\u00a0€ au-dessus",
      tone: "good",
    },
    bound: null,
    hourly: "Soit 17,32\u00a0€ de l'heure sur 115 h, pour 20,00\u00a0€ visés.",
    missing: [],
    subtitle: "par mois en moyenne",
    text: "Les amortissements sont comptés, ils ne sortent pas du compte.",
    title: "Ce qui te reste",
    value: "1\u202f992\u00a0€",
  },
};

/** What a change can set, each value beside its value in the base. */
export const CHOICES: ShownScenarioChoices = {
  subjects: [
    {
      objectId: null,
      of: "every_sale",
      title: "Toutes les ventes",
      values: [
        {
          before: "100\u00a0%",
          label: "clients, volumes, participants",
          lineId: null,
          saleValue: null,
          typed: "percentage",
        },
      ],
      way: null,
    },
    {
      objectId: "d2000000-0000-4000-8000-000000000001",
      of: "sale",
      title: "Salon de thé",
      values: [
        {
          before: "12",
          label: "clients par jour en hiver",
          lineId: null,
          saleValue: "visitors_in_winter",
          typed: "number",
        },
        {
          before: "18",
          label: "clients par jour en été",
          lineId: null,
          saleValue: "visitors_in_summer",
          typed: "number",
        },
        {
          before: "1",
          label: "thé vert sencha par client",
          lineId: "d3000000-0000-4000-8000-000000000001",
          saleValue: "basket_line",
          typed: "number",
        },
        {
          before: "0,5",
          label: "tartelette citron meringuée par client",
          lineId: "d3000000-0000-4000-8000-000000000002",
          saleValue: "basket_line",
          typed: "number",
        },
      ],
      way: "visitors_and_basket",
    },
    {
      objectId: "d2000000-0000-4000-8000-000000000002",
      of: "sale",
      title: "Marché du samedi",
      values: [
        {
          before: "24",
          label: "tartelette citron meringuée par marché",
          lineId: "d4000000-0000-4000-8000-000000000001",
          saleValue: "market_pieces",
          typed: "number",
        },
        {
          before: "40",
          label: "financier noisette par marché",
          lineId: "d4000000-0000-4000-8000-000000000002",
          saleValue: "market_pieces",
          typed: "number",
        },
        {
          before: "30",
          label: "thé vert sencha par marché",
          lineId: "d4000000-0000-4000-8000-000000000003",
          saleValue: "market_pieces",
          typed: "number",
        },
        {
          before: "20",
          label: "limonade 33 cl par marché",
          lineId: "d4000000-0000-4000-8000-000000000004",
          saleValue: "market_pieces",
          typed: "number",
        },
        {
          before: "44",
          label: "marchés sur l'année",
          lineId: null,
          saleValue: "markets",
          typed: "months",
        },
      ],
      way: "by_market",
    },
    {
      objectId: "d2000000-0000-4000-8000-000000000003",
      of: "sale",
      title: "Brunch du dimanche",
      values: [
        {
          before: "14",
          label: "participants en hiver",
          lineId: null,
          saleValue: "people_in_winter",
          typed: "number",
        },
        {
          before: "26",
          label: "participants en été",
          lineId: null,
          saleValue: "people_in_summer",
          typed: "number",
        },
        {
          before: "11",
          label: "dates sur l'année",
          lineId: null,
          saleValue: "dates",
          typed: "months",
        },
      ],
      way: "gathering",
    },
    {
      objectId: "d2000000-0000-4000-8000-000000000004",
      of: "sale",
      title: "Goûters d'entreprise",
      values: [
        {
          before: "4\u202f000\u00a0€",
          label: "montant sur l'année",
          lineId: null,
          saleValue: "amount",
          typed: "amount",
        },
      ],
      way: "amount_over_the_year",
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000001",
      of: "charge",
      title: "Loyer",
      values: [
        {
          before: "400\u00a0€",
          label: "montant retenu par mois",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000002",
      of: "charge",
      title: "Électricité et eau",
      values: [
        {
          before: "180\u00a0€",
          label: "montant retenu par mois",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000003",
      of: "charge",
      title: "Assurances",
      values: [
        {
          before: "170\u00a0€",
          label: "montant retenu par mois",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000004",
      of: "charge",
      title: "Comptable, caisse, banque",
      values: [
        {
          before: "190\u00a0€",
          label: "montant retenu par mois",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000005",
      of: "charge",
      title: "Autres charges",
      values: [
        {
          before: "140\u00a0€",
          label: "montant retenu par mois",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000006",
      of: "charge",
      title: "CFE",
      values: [
        {
          before: "600\u00a0€",
          label: "montant retenu par an",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000007",
      of: "charge",
      title: "Contrôle des extincteurs",
      values: [
        {
          before: "60\u00a0€",
          label: "montant retenu par an",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000010",
      of: "charge",
      title: "Dépôt de garantie",
      values: [
        {
          before: "800\u00a0€",
          label: "montant au démarrage",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000011",
      of: "charge",
      title: "Stock de départ",
      values: [
        {
          before: "600\u00a0€",
          label: "montant au démarrage",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d5000000-0000-4000-8000-000000000012",
      of: "charge",
      title: "Frais de création",
      values: [
        {
          before: "250\u00a0€",
          label: "montant au démarrage",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000001",
      of: "investment",
      title: "Peinture et électricité",
      values: [
        {
          before: "1\u202f800\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000002",
      of: "investment",
      title: "Compt\u006fir et rangements",
      values: [
        {
          before: "1\u202f400\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000003",
      of: "investment",
      title: "Machine à café, d'occasion",
      values: [
        {
          before: "2\u202f400\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000004",
      of: "investment",
      title: "Vitrine réfrigérée, d'occasion",
      values: [
        {
          before: "1\u202f800\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000005",
      of: "investment",
      title: "Lave-vaisselle",
      values: [
        {
          before: "1\u202f900\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000006",
      of: "investment",
      title: "Vitrine sèche",
      values: [
        {
          before: "400\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000007",
      of: "investment",
      title: "Vaisselle et service",
      values: [
        {
          before: "1\u202f600\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000008",
      of: "investment",
      title: "Caisse et imprimante",
      values: [
        {
          before: "700\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d8000000-0000-4000-8000-000000000009",
      of: "investment",
      title: "Ordinateur portable",
      values: [
        {
          before: "500\u00a0€",
          label: "montant retenu",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d9000000-0000-4000-8000-000000000001",
      of: "loan",
      title: "Emprunt bancaire",
      values: [
        {
          before: "10\u202f000\u00a0€",
          label: "montant emprunté",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: "d9000000-0000-4000-8000-000000000002",
      of: "loan",
      title: "Prêt d'honneur",
      values: [
        {
          before: "4\u202f000\u00a0€",
          label: "montant emprunté",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
    {
      objectId: null,
      of: "net_pay_aimed_for",
      title: "Rémunération visée",
      values: [
        {
          before: "1\u202f800\u00a0€",
          label: "net par mois",
          lineId: null,
          saleValue: null,
          typed: "amount",
        },
      ],
      way: null,
    },
  ],
};

/** "Prudent" once the change of the goûters is removed. */
export const PRUDENT_WITHOUT_GOUTERS: ShownScenario = {
  changes: {
    rows: [
      {
        after: "80\u00a0%",
        before: "100\u00a0%",
        id: "dc000000-0000-4000-8000-000000000001",
        objectId: null,
        of: "every_sale",
        subtitle: "clients, volumes, participants",
        title: "Toutes les ventes",
        tone: "bad",
        way: null,
      },
    ],
    subtitle: "1 changement",
    title: "Ce qui change",
  },
  comparison: {
    columns: ["Base", "Prudent", "Écart"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "43\u202f691\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a010\u202f923\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "7\u202f603\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f901\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "5\u202f680\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f420\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "883\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0634\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Ce qui te reste, par mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "851\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a04\u202f903\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Trésorerie au plus bas",
        total: false,
      },
    ],
    subtitle: "la première année",
    title: "Comparé à la base",
  },
  id: "db000000-0000-4000-8000-000000000001",
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin décembre",
        part: null,
        tone: "plain",
        total: false,
        value: "851\u00a0€",
      },
      subtitle: "prudent",
      text: "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "917\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, prudent",
      title: "Ce qui te reste",
      tone: "plain",
      value: "883\u00a0€",
    },
  },
  name: "Prudent",
  scenarios: {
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
    toolbar: {
      subtitle: "2 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** "Sans marché" created, without a change (its identifier made by the core replaced by one easier to read). */
export const SANS_MARCHE: ShownScenario = {
  changes: {
    rows: [],
    subtitle: "aucun changement",
    title: "Ce qui change",
  },
  comparison: {
    columns: ["Base", "Sans marché", "Écart"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "aucun",
            tone: "muted",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "aucun",
            tone: "muted",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "aucun",
            tone: "muted",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "aucun",
            tone: "muted",
          },
        ],
        detail: null,
        label: "Ce qui te reste, par mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "aucun",
            tone: "muted",
          },
        ],
        detail: null,
        label: "Trésorerie au plus bas",
        total: false,
      },
    ],
    subtitle: "la première année",
    title: "Comparé à la base",
  },
  id: "db000000-0000-4000-8000-000000000003",
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin mars",
        part: null,
        tone: "plain",
        total: false,
        value: "5\u202f754\u00a0€",
      },
      subtitle: "sans marché",
      text: "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "283\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, sans marché",
      title: "Ce qui te reste",
      tone: "plain",
      value: "1\u202f517\u00a0€",
    },
  },
  name: "Sans marché",
  scenarios: {
    scenarios: [
      {
        id: "db000000-0000-4000-8000-000000000001",
        name: "Prudent",
      },
      {
        id: "db000000-0000-4000-8000-000000000002",
        name: "Ambitieux",
      },
      {
        id: "db000000-0000-4000-8000-000000000003",
        name: "Sans marché",
      },
    ],
    toolbar: {
      subtitle: "3 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** "Sans marché" once the markets of the market are set to 0 a month. */
export const SANS_MARCHE_WITHOUT_MARKET: ShownScenario = {
  changes: {
    rows: [
      {
        after: "0",
        before: "44",
        id: "01a29f58-f688-714b-9595-96b46872f146",
        objectId: "d2000000-0000-4000-8000-000000000002",
        of: "sale",
        subtitle: "marchés sur l'année",
        title: "Marché du samedi",
        tone: "bad",
        way: "by_market",
      },
    ],
    subtitle: "1 changement",
    title: "Ce qui change",
  },
  comparison: {
    columns: ["Base", "Sans marché", "Écart"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "39\u202f258\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a015\u202f356\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "4\u202f226\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a05\u202f277\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "5\u202f104\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f996\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "843\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0674\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Ce qui te reste, par mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "371\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a05\u202f383\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Trésorerie au plus bas",
        total: false,
      },
    ],
    subtitle: "la première année",
    title: "Comparé à la base",
  },
  id: "db000000-0000-4000-8000-000000000003",
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin décembre",
        part: null,
        tone: "plain",
        total: false,
        value: "371\u00a0€",
      },
      subtitle: "sans marché",
      text: "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "957\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, sans marché",
      title: "Ce qui te reste",
      tone: "plain",
      value: "843\u00a0€",
    },
  },
  name: "Sans marché",
  scenarios: {
    scenarios: [
      {
        id: "db000000-0000-4000-8000-000000000001",
        name: "Prudent",
      },
      {
        id: "db000000-0000-4000-8000-000000000002",
        name: "Ambitieux",
      },
      {
        id: "db000000-0000-4000-8000-000000000003",
        name: "Sans marché",
      },
    ],
    toolbar: {
      subtitle: "3 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** The scenarios once "Sans marché" is created. */
export const SCENARIOS_WITH_SANS_MARCHE: ShownScenarios = {
  scenarios: [
    {
      id: "db000000-0000-4000-8000-000000000001",
      name: "Prudent",
    },
    {
      id: "db000000-0000-4000-8000-000000000002",
      name: "Ambitieux",
    },
    {
      id: "db000000-0000-4000-8000-000000000003",
      name: "Sans marché",
    },
  ],
  toolbar: {
    subtitle: "3 scénarios à côté de la base",
    title: "Scénarios",
  },
};

/** The scenarios once "Prudent" is deleted. */
export const SCENARIOS_WITHOUT_PRUDENT: ShownScenarios = {
  scenarios: [
    {
      id: "db000000-0000-4000-8000-000000000002",
      name: "Ambitieux",
    },
  ],
  toolbar: {
    subtitle: "1 scénario à côté de la base",
    title: "Scénarios",
  },
};

/** The base once "Prudent" is deleted. */
export const BASE_WITHOUT_PRUDENT: ShownBaseScenario = {
  changes: {
    rows: [],
    subtitle: "aucun changement",
    title: "Ce qui change",
  },
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin mars",
        part: null,
        tone: "plain",
        total: false,
        value: "5\u202f754\u00a0€",
      },
      subtitle: "base",
      text: "Avec tes prélèvements. Un scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "283\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, base",
      title: "Ce qui te reste",
      tone: "plain",
      value: "1\u202f517\u00a0€",
    },
  },
  said: "La base est ton prévisionnel tel que tu l'as écrit\u202f: elle ne change rien. Un scénario en est une copie avec ce qu'il change, comparée à elle ligne à ligne.",
  scenarios: {
    scenarios: [
      {
        id: "db000000-0000-4000-8000-000000000002",
        name: "Ambitieux",
      },
    ],
    toolbar: {
      subtitle: "1 scénario à côté de la base",
      title: "Scénarios",
    },
  },
};

/** The scenarios once "Prudent" is brought back by its banner, listed last. */
export const SCENARIOS_PRUDENT_BACK: ShownScenarios = {
  scenarios: [
    {
      id: "db000000-0000-4000-8000-000000000002",
      name: "Ambitieux",
    },
    {
      id: "db000000-0000-4000-8000-000000000001",
      name: "Prudent",
    },
  ],
  toolbar: {
    subtitle: "2 scénarios à côté de la base",
    title: "Scénarios",
  },
};

/** "Prudent" brought back with its two changes. */
export const PRUDENT_BACK: ShownScenario = {
  changes: {
    rows: [
      {
        after: "80\u00a0%",
        before: "100\u00a0%",
        id: "dc000000-0000-4000-8000-000000000001",
        objectId: null,
        of: "every_sale",
        subtitle: "clients, volumes, participants",
        title: "Toutes les ventes",
        tone: "bad",
        way: null,
      },
      {
        after: "3\u202f000\u00a0€",
        before: "4\u202f000\u00a0€",
        id: "dc000000-0000-4000-8000-000000000002",
        objectId: "d2000000-0000-4000-8000-000000000004",
        of: "sale",
        subtitle: "montant sur l'année",
        title: "Goûters d'entreprise",
        tone: "bad",
        way: "amount_over_the_year",
      },
    ],
    subtitle: "2 changements",
    title: "Ce qui change",
  },
  comparison: {
    columns: ["Base", "Prudent", "Écart"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54\u202f614\u00a0€",
            tone: "plain",
          },
          {
            text: "42\u202f891\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a011\u202f723\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "9\u202f503\u00a0€",
            tone: "plain",
          },
          {
            text: "7\u202f477\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a02\u202f026\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "7\u202f100\u00a0€",
            tone: "plain",
          },
          {
            text: "5\u202f576\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f524\u00a0€",
            tone: "good",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "1\u202f517\u00a0€",
            tone: "plain",
          },
          {
            text: "836\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0681\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Ce qui te reste, par mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5\u202f754\u00a0€",
            tone: "plain",
          },
          {
            text: "281\u00a0€",
            tone: "plain",
          },
          {
            text: "\u2212\u00a05\u202f473\u00a0€",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Trésorerie au plus bas",
        total: false,
      },
    ],
    subtitle: "la première année",
    title: "Comparé à la base",
  },
  id: "db000000-0000-4000-8000-000000000001",
  inspector: {
    cash: {
      lowest: {
        detail: null,
        label: "Au plus bas, fin décembre",
        part: null,
        tone: "plain",
        total: false,
        value: "281\u00a0€",
      },
      subtitle: "prudent",
      text: "Avec les mêmes prélèvements. Le scénario dit combien baisser, ou combien emprunter de plus.",
      title: "La trésorerie",
    },
    left: {
      againstTheAim: {
        aim: "objectif 1\u202f800\u00a0€ net",
        said: "964\u00a0€ sous l'objectif",
        tone: "bad",
      },
      subtitle: "par mois, prudent",
      title: "Ce qui te reste",
      tone: "plain",
      value: "836\u00a0€",
    },
  },
  name: "Prudent",
  scenarios: {
    scenarios: [
      {
        id: "db000000-0000-4000-8000-000000000002",
        name: "Ambitieux",
      },
      {
        id: "db000000-0000-4000-8000-000000000001",
        name: "Prudent",
      },
    ],
    toolbar: {
      subtitle: "2 scénarios à côté de la base",
      title: "Scénarios",
    },
  },
};

/** A scenario named as another is refused. */
export const NAME_TAKEN: ErrorDto = {
  data: {
    field: "name",
  },
  kind: "name_taken",
  message: "Another scenario of the forecast has this name.",
};

/** A percentage below zero is refused on its field. */
export const BELOW_ZERO: ErrorDto = {
  data: {
    field: "percentage",
  },
  kind: "invalid_change",
  message: "A change of a scenario sets a percentage or a value of 0 or more, such as 80 %.",
};
