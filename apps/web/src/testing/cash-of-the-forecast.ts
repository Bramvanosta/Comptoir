import type {
  ErrorDto,
  ShownForecast,
  ShownForecastCash,
  ShownForecastThreeYears,
  ShownForecastYear,
} from "../api/bindings.ts";

// Examples: Trésorerie and Sur 3 ans of the forecast of the fictional example data of M4
// (CPT-27.19), its venue made not subject to VAT unless said, as the core answers it on the set's
// today, 30 November 2026 (CPT-27.23, CPT-27.29), dumped once from the core on SQLite by a test not
// committed: the cash plan of the base, of "Prudent", with a pay of 3 000 € and with VAT; the three
// years of the base and of "Prudent"; then, one after the other, 2028 typed − 150 % and refused,
// 2028 given + 12 %, and the first month moved to March 2027, each write's answer and what is read
// after it.

/** The cash plan of the base: its lowest point at the end of March, over zero. */
export const CASH: ShownForecastCash = {
  callout: {
    text: "Les mois d'hiver ne couvrent pas tes 1 800 € de prélèvement ; l'été les rattrape.",
    title: "Au plus bas fin mars : 5 754 €",
    tone: "info",
  },
  table: {
    columns: [
      "janv.",
      "févr.",
      "mars",
      "avr.",
      "mai",
      "juin",
      "juil.",
      "août",
      "sept.",
      "oct.",
      "nov.",
      "déc.",
    ],
    head: "Le compte",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "6 770",
            tone: "plain",
          },
          {
            text: "6 219",
            tone: "plain",
          },
          {
            text: "5 754",
            tone: "plain",
          },
          {
            text: "6 833",
            tone: "plain",
          },
          {
            text: "7 798",
            tone: "plain",
          },
          {
            text: "8 931",
            tone: "plain",
          },
          {
            text: "9 149",
            tone: "plain",
          },
          {
            text: "9 285",
            tone: "plain",
          },
          {
            text: "10 281",
            tone: "plain",
          },
          {
            text: "9 907",
            tone: "plain",
          },
          {
            text: "9 387",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Début du mois",
        total: false,
      },
      {
        cells: [
          {
            text: "7 850",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: "apport, prêts, achats",
        label: "Démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1 500",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Aides",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3 814",
            tone: "plain",
          },
          {
            text: "4 005",
            tone: "plain",
          },
          {
            text: "3 989",
            tone: "plain",
          },
          {
            text: "5 800",
            tone: "plain",
          },
          {
            text: "6 024",
            tone: "plain",
          },
          {
            text: "6 327",
            tone: "plain",
          },
          {
            text: "6 327",
            tone: "plain",
          },
          {
            text: "5 960",
            tone: "plain",
          },
          {
            text: "4 165",
            tone: "plain",
          },
          {
            text: "3 974",
            tone: "plain",
          },
          {
            text: "4 229",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ventes encaissées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 735",
            tone: "plain",
          },
          {
            text: "− 755",
            tone: "plain",
          },
          {
            text: "− 758",
            tone: "plain",
          },
          {
            text: "− 947",
            tone: "plain",
          },
          {
            text: "− 974",
            tone: "plain",
          },
          {
            text: "− 1 014",
            tone: "plain",
          },
          {
            text: "− 1 014",
            tone: "plain",
          },
          {
            text: "− 972",
            tone: "plain",
          },
          {
            text: "− 780",
            tone: "plain",
          },
          {
            text: "− 760",
            tone: "plain",
          },
          {
            text: "− 795",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 140",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 680",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges payées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 496",
            tone: "plain",
          },
          {
            text: "− 521",
            tone: "plain",
          },
          {
            text: "− 519",
            tone: "plain",
          },
          {
            text: "− 754",
            tone: "plain",
          },
          {
            text: "− 783",
            tone: "plain",
          },
          {
            text: "− 822",
            tone: "plain",
          },
          {
            text: "− 822",
            tone: "plain",
          },
          {
            text: "− 775",
            tone: "plain",
          },
          {
            text: "− 541",
            tone: "plain",
          },
          {
            text: "− 517",
            tone: "plain",
          },
          {
            text: "− 550",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
        ],
        detail: "échéances",
        label: "Prêts",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Tes prélèvements",
        total: false,
      },
      {
        cells: [
          {
            text: "6 770",
            tone: "plain",
          },
          {
            text: "6 219",
            tone: "plain",
          },
          {
            text: "5 754",
            tone: "plain",
          },
          {
            text: "6 833",
            tone: "plain",
          },
          {
            text: "7 798",
            tone: "plain",
          },
          {
            text: "8 931",
            tone: "plain",
          },
          {
            text: "9 149",
            tone: "plain",
          },
          {
            text: "9 285",
            tone: "plain",
          },
          {
            text: "10 281",
            tone: "plain",
          },
          {
            text: "9 907",
            tone: "plain",
          },
          {
            text: "9 387",
            tone: "plain",
          },
          {
            text: "8 453",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Fin du mois",
        total: true,
      },
    ],
    subtitle: "en euros",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "Ce qui reste sur le compte à chaque fin de mois",
    title: "Trésorerie 2027",
  },
};

/** The cash plan of "Prudent": its lowest point at the end of December. */
export const CASH_OF_PRUDENT: ShownForecastCash = {
  callout: {
    text: "Le compte reste au-dessus de zéro toute l'année.",
    title: "Au plus bas fin décembre : 281 €",
    tone: "info",
  },
  table: {
    columns: [
      "janv.",
      "févr.",
      "mars",
      "avr.",
      "mai",
      "juin",
      "juil.",
      "août",
      "sept.",
      "oct.",
      "nov.",
      "déc.",
    ],
    head: "Le compte",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "6 770",
            tone: "plain",
          },
          {
            text: "5 679",
            tone: "plain",
          },
          {
            text: "4 646",
            tone: "plain",
          },
          {
            text: "5 148",
            tone: "plain",
          },
          {
            text: "5 248",
            tone: "plain",
          },
          {
            text: "5 470",
            tone: "plain",
          },
          {
            text: "4 711",
            tone: "plain",
          },
          {
            text: "3 868",
            tone: "plain",
          },
          {
            text: "3 953",
            tone: "plain",
          },
          {
            text: "2 965",
            tone: "plain",
          },
          {
            text: "1 859",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Début du mois",
        total: false,
      },
      {
        cells: [
          {
            text: "7 850",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: "apport, prêts, achats",
        label: "Démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1 500",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Aides",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3 019",
            tone: "plain",
          },
          {
            text: "3 172",
            tone: "plain",
          },
          {
            text: "3 144",
            tone: "plain",
          },
          {
            text: "4 576",
            tone: "plain",
          },
          {
            text: "4 739",
            tone: "plain",
          },
          {
            text: "4 949",
            tone: "plain",
          },
          {
            text: "4 949",
            tone: "plain",
          },
          {
            text: "4 672",
            tone: "plain",
          },
          {
            text: "3 268",
            tone: "plain",
          },
          {
            text: "3 115",
            tone: "plain",
          },
          {
            text: "3 288",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ventes encaissées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 583",
            tone: "plain",
          },
          {
            text: "− 599",
            tone: "plain",
          },
          {
            text: "− 599",
            tone: "plain",
          },
          {
            text: "− 747",
            tone: "plain",
          },
          {
            text: "− 767",
            tone: "plain",
          },
          {
            text: "− 793",
            tone: "plain",
          },
          {
            text: "− 793",
            tone: "plain",
          },
          {
            text: "− 762",
            tone: "plain",
          },
          {
            text: "− 614",
            tone: "plain",
          },
          {
            text: "− 598",
            tone: "plain",
          },
          {
            text: "− 621",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 140",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 680",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges payées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 392",
            tone: "plain",
          },
          {
            text: "− 412",
            tone: "plain",
          },
          {
            text: "− 409",
            tone: "plain",
          },
          {
            text: "− 595",
            tone: "plain",
          },
          {
            text: "− 616",
            tone: "plain",
          },
          {
            text: "− 643",
            tone: "plain",
          },
          {
            text: "− 643",
            tone: "plain",
          },
          {
            text: "− 607",
            tone: "plain",
          },
          {
            text: "− 425",
            tone: "plain",
          },
          {
            text: "− 405",
            tone: "plain",
          },
          {
            text: "− 427",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
        ],
        detail: "échéances",
        label: "Prêts",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Tes prélèvements",
        total: false,
      },
      {
        cells: [
          {
            text: "6 770",
            tone: "plain",
          },
          {
            text: "5 679",
            tone: "plain",
          },
          {
            text: "4 646",
            tone: "plain",
          },
          {
            text: "5 148",
            tone: "plain",
          },
          {
            text: "5 248",
            tone: "plain",
          },
          {
            text: "5 470",
            tone: "plain",
          },
          {
            text: "4 711",
            tone: "plain",
          },
          {
            text: "3 868",
            tone: "plain",
          },
          {
            text: "3 953",
            tone: "plain",
          },
          {
            text: "2 965",
            tone: "plain",
          },
          {
            text: "1 859",
            tone: "plain",
          },
          {
            text: "281",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Fin du mois",
        total: true,
      },
    ],
    subtitle: "en euros",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "Ce qui reste sur le compte à chaque fin de mois",
    title: "Trésorerie 2027",
  },
};

/** The cash plan of the base with a pay of 3 000 € a month aimed for: under zero. */
export const CASH_AT_3000: ShownForecastCash = {
  callout: {
    text: "Au plus bas, − 4 747 €. Les mois d'hiver ne couvrent pas tes 3 000 € de prélèvement.",
    title: "Sous zéro fin décembre",
    tone: "bad",
  },
  table: {
    columns: [
      "janv.",
      "févr.",
      "mars",
      "avr.",
      "mai",
      "juin",
      "juil.",
      "août",
      "sept.",
      "oct.",
      "nov.",
      "déc.",
    ],
    head: "Le compte",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "6 770",
            tone: "plain",
          },
          {
            text: "5 019",
            tone: "plain",
          },
          {
            text: "3 354",
            tone: "plain",
          },
          {
            text: "3 233",
            tone: "plain",
          },
          {
            text: "2 998",
            tone: "plain",
          },
          {
            text: "2 931",
            tone: "plain",
          },
          {
            text: "1 949",
            tone: "plain",
          },
          {
            text: "885",
            tone: "plain",
          },
          {
            text: "681",
            tone: "plain",
          },
          {
            text: "− 893",
            tone: "bad",
          },
          {
            text: "− 2 613",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Début du mois",
        total: false,
      },
      {
        cells: [
          {
            text: "7 850",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: "apport, prêts, achats",
        label: "Démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1 500",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Aides",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3 814",
            tone: "plain",
          },
          {
            text: "4 005",
            tone: "plain",
          },
          {
            text: "3 989",
            tone: "plain",
          },
          {
            text: "5 800",
            tone: "plain",
          },
          {
            text: "6 024",
            tone: "plain",
          },
          {
            text: "6 327",
            tone: "plain",
          },
          {
            text: "6 327",
            tone: "plain",
          },
          {
            text: "5 960",
            tone: "plain",
          },
          {
            text: "4 165",
            tone: "plain",
          },
          {
            text: "3 974",
            tone: "plain",
          },
          {
            text: "4 229",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ventes encaissées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 735",
            tone: "plain",
          },
          {
            text: "− 755",
            tone: "plain",
          },
          {
            text: "− 758",
            tone: "plain",
          },
          {
            text: "− 947",
            tone: "plain",
          },
          {
            text: "− 974",
            tone: "plain",
          },
          {
            text: "− 1 014",
            tone: "plain",
          },
          {
            text: "− 1 014",
            tone: "plain",
          },
          {
            text: "− 972",
            tone: "plain",
          },
          {
            text: "− 780",
            tone: "plain",
          },
          {
            text: "− 760",
            tone: "plain",
          },
          {
            text: "− 795",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 140",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 080",
            tone: "plain",
          },
          {
            text: "− 1 680",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges payées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 496",
            tone: "plain",
          },
          {
            text: "− 521",
            tone: "plain",
          },
          {
            text: "− 519",
            tone: "plain",
          },
          {
            text: "− 754",
            tone: "plain",
          },
          {
            text: "− 783",
            tone: "plain",
          },
          {
            text: "− 822",
            tone: "plain",
          },
          {
            text: "− 822",
            tone: "plain",
          },
          {
            text: "− 775",
            tone: "plain",
          },
          {
            text: "− 541",
            tone: "plain",
          },
          {
            text: "− 517",
            tone: "plain",
          },
          {
            text: "− 550",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
        ],
        detail: "échéances",
        label: "Prêts",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
          {
            text: "− 3 000",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Tes prélèvements",
        total: false,
      },
      {
        cells: [
          {
            text: "6 770",
            tone: "plain",
          },
          {
            text: "5 019",
            tone: "plain",
          },
          {
            text: "3 354",
            tone: "plain",
          },
          {
            text: "3 233",
            tone: "plain",
          },
          {
            text: "2 998",
            tone: "plain",
          },
          {
            text: "2 931",
            tone: "plain",
          },
          {
            text: "1 949",
            tone: "plain",
          },
          {
            text: "885",
            tone: "plain",
          },
          {
            text: "681",
            tone: "plain",
          },
          {
            text: "− 893",
            tone: "bad",
          },
          {
            text: "− 2 613",
            tone: "bad",
          },
          {
            text: "− 4 747",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Fin du mois",
        total: true,
      },
    ],
    subtitle: "en euros",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "Ce qui reste sur le compte à chaque fin de mois",
    title: "Trésorerie 2027",
  },
};

/** The cash plan of the base at the set's venue subject to VAT: "TVA reversée". */
export const CASH_WITH_VAT: ShownForecastCash = {
  callout: {
    text: "Les mois d'hiver ne couvrent pas tes 1 800 € de prélèvement ; l'été les rattrape.",
    title: "Au plus bas fin mars : 2 340 €",
    tone: "info",
  },
  table: {
    columns: [
      "janv.",
      "févr.",
      "mars",
      "avr.",
      "mai",
      "juin",
      "juil.",
      "août",
      "sept.",
      "oct.",
      "nov.",
      "déc.",
    ],
    head: "Le compte",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3 724",
            tone: "plain",
          },
          {
            text: "2 994",
            tone: "plain",
          },
          {
            text: "2 340",
            tone: "plain",
          },
          {
            text: "3 247",
            tone: "plain",
          },
          {
            text: "4 081",
            tone: "plain",
          },
          {
            text: "5 089",
            tone: "plain",
          },
          {
            text: "5 195",
            tone: "plain",
          },
          {
            text: "5 218",
            tone: "plain",
          },
          {
            text: "6 095",
            tone: "plain",
          },
          {
            text: "5 555",
            tone: "plain",
          },
          {
            text: "4 868",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Début du mois",
        total: false,
      },
      {
        cells: [
          {
            text: "5 020",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: "apport, prêts, achats",
        label: "Démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1 500",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Aides",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3 865",
            tone: "plain",
          },
          {
            text: "4 056",
            tone: "plain",
          },
          {
            text: "4 048",
            tone: "plain",
          },
          {
            text: "5 897",
            tone: "plain",
          },
          {
            text: "6 129",
            tone: "plain",
          },
          {
            text: "6 448",
            tone: "plain",
          },
          {
            text: "6 448",
            tone: "plain",
          },
          {
            text: "6 073",
            tone: "plain",
          },
          {
            text: "4 232",
            tone: "plain",
          },
          {
            text: "4 041",
            tone: "plain",
          },
          {
            text: "4 312",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ventes encaissées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 783",
            tone: "plain",
          },
          {
            text: "− 804",
            tone: "plain",
          },
          {
            text: "− 808",
            tone: "plain",
          },
          {
            text: "− 1 011",
            tone: "plain",
          },
          {
            text: "− 1 042",
            tone: "plain",
          },
          {
            text: "− 1 087",
            tone: "plain",
          },
          {
            text: "− 1 087",
            tone: "plain",
          },
          {
            text: "− 1 041",
            tone: "plain",
          },
          {
            text: "− 833",
            tone: "plain",
          },
          {
            text: "− 812",
            tone: "plain",
          },
          {
            text: "− 852",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 368",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 1 296",
            tone: "plain",
          },
          {
            text: "− 2 016",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges payées",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 462",
            tone: "plain",
          },
          {
            text: "− 484",
            tone: "plain",
          },
          {
            text: "− 483",
            tone: "plain",
          },
          {
            text: "− 702",
            tone: "plain",
          },
          {
            text: "− 729",
            tone: "plain",
          },
          {
            text: "− 767",
            tone: "plain",
          },
          {
            text: "− 767",
            tone: "plain",
          },
          {
            text: "− 723",
            tone: "plain",
          },
          {
            text: "− 505",
            tone: "plain",
          },
          {
            text: "− 482",
            tone: "plain",
          },
          {
            text: "− 515",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 184",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
          {
            text: "− 268",
            tone: "plain",
          },
        ],
        detail: "échéances",
        label: "Prêts",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
          {
            text: "− 1 800",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Tes prélèvements",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
        ],
        detail: null,
        label: "TVA reversée",
        total: false,
      },
      {
        cells: [
          {
            text: "3 724",
            tone: "plain",
          },
          {
            text: "2 994",
            tone: "plain",
          },
          {
            text: "2 340",
            tone: "plain",
          },
          {
            text: "3 247",
            tone: "plain",
          },
          {
            text: "4 081",
            tone: "plain",
          },
          {
            text: "5 089",
            tone: "plain",
          },
          {
            text: "5 195",
            tone: "plain",
          },
          {
            text: "5 218",
            tone: "plain",
          },
          {
            text: "6 095",
            tone: "plain",
          },
          {
            text: "5 555",
            tone: "plain",
          },
          {
            text: "4 868",
            tone: "plain",
          },
          {
            text: "3 661",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Fin du mois",
        total: true,
      },
    ],
    subtitle: "en euros, TVA comprise",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "Ce qui reste sur le compte à chaque fin de mois",
    title: "Trésorerie 2027",
  },
};

/** The three years of the base, from January 2027. */
export const THREE_YEARS: ShownForecastThreeYears = {
  table: {
    columns: ["2027", "2028", "2029"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54 614 €",
            tone: "plain",
          },
          {
            text: "58 983 €",
            tone: "plain",
          },
          {
            text: "61 932 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "− 9 503 €",
            tone: "plain",
          },
          {
            text: "− 10 263 €",
            tone: "plain",
          },
          {
            text: "− 10 777 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 13 870 €",
            tone: "plain",
          },
          {
            text: "− 13 620 €",
            tone: "plain",
          },
          {
            text: "− 14 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges fixes, annuelles, démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Amortissements",
        total: false,
      },
      {
        cells: [
          {
            text: "− 339 €",
            tone: "plain",
          },
          {
            text: "− 298 €",
            tone: "plain",
          },
          {
            text: "− 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Intérêts",
        total: false,
      },
      {
        cells: [
          {
            text: "− 7 100 €",
            tone: "plain",
          },
          {
            text: "− 7 668 €",
            tone: "plain",
          },
          {
            text: "− 8 051 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "18 204 €",
            tone: "plain",
          },
          {
            text: "21 536 €",
            tone: "plain",
          },
          {
            text: "23 066 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ce qui te reste",
        total: false,
      },
      {
        cells: [
          {
            text: "1 517 €",
            tone: "warn",
          },
          {
            text: "1 795 €",
            tone: "warn",
          },
          {
            text: "1 922 €",
            tone: "good",
          },
        ],
        detail: null,
        figure: true,
        label: "Par mois, objectif 1 800 €",
        total: false,
      },
      {
        cells: [
          {
            text: "8 453 €",
            tone: "plain",
          },
          {
            text: "8 030 €",
            tone: "plain",
          },
          {
            text: "9 060 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Trésorerie en fin d'année",
        total: false,
      },
    ],
    subtitle: "en euros",
    title: "Année par année",
  },
  toolbar: {
    subtitle: "2027 à 2029, la première mois par mois",
    title: "Sur 3 ans",
  },
  whatChanges: {
    datedChanges: {
      changes: [
        {
          chargeId: "d5000000-0000-4000-8000-000000000001",
          said: "Loyer à 450 € dès janv. 2029",
        },
      ],
      detail: "se changent dans Charges",
      label: "Charges datées",
      noneSaid: "aucune",
    },
    firstMonth: {
      choices: [
        {
          month: "2027-01",
          shown: "janvier 2027",
        },
        {
          month: "2027-02",
          shown: "février 2027",
        },
        {
          month: "2027-03",
          shown: "mars 2027",
        },
        {
          month: "2027-04",
          shown: "avril 2027",
        },
        {
          month: "2027-05",
          shown: "mai 2027",
        },
        {
          month: "2027-06",
          shown: "juin 2027",
        },
        {
          month: "2027-07",
          shown: "juillet 2027",
        },
        {
          month: "2027-08",
          shown: "août 2027",
        },
        {
          month: "2027-09",
          shown: "septembre 2027",
        },
        {
          month: "2027-10",
          shown: "octobre 2027",
        },
        {
          month: "2027-11",
          shown: "novembre 2027",
        },
        {
          month: "2027-12",
          shown: "décembre 2027",
        },
        {
          month: "2028-01",
          shown: "janvier 2028",
        },
        {
          month: "2028-02",
          shown: "février 2028",
        },
        {
          month: "2028-03",
          shown: "mars 2028",
        },
        {
          month: "2028-04",
          shown: "avril 2028",
        },
        {
          month: "2028-05",
          shown: "mai 2028",
        },
        {
          month: "2028-06",
          shown: "juin 2028",
        },
        {
          month: "2028-07",
          shown: "juillet 2028",
        },
        {
          month: "2028-08",
          shown: "août 2028",
        },
        {
          month: "2028-09",
          shown: "septembre 2028",
        },
        {
          month: "2028-10",
          shown: "octobre 2028",
        },
        {
          month: "2028-11",
          shown: "novembre 2028",
        },
        {
          month: "2028-12",
          shown: "décembre 2028",
        },
      ],
      label: "Premier mois",
      month: "2027-01",
      shown: "janvier 2027",
    },
    secondYear: {
      label: "Ventes 2028, sur 2027",
      value: "8",
    },
    thirdYear: {
      label: "Ventes 2029, sur 2028",
      value: "5",
    },
    title: "Ce que tu fais évoluer",
  },
};

/** The three years of "Prudent". */
export const THREE_YEARS_OF_PRUDENT: ShownForecastThreeYears = {
  table: {
    columns: ["2027", "2028", "2029"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "42 891 €",
            tone: "plain",
          },
          {
            text: "46 322 €",
            tone: "plain",
          },
          {
            text: "48 639 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "− 7 477 €",
            tone: "plain",
          },
          {
            text: "− 8 075 €",
            tone: "plain",
          },
          {
            text: "− 8 479 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 13 870 €",
            tone: "plain",
          },
          {
            text: "− 13 620 €",
            tone: "plain",
          },
          {
            text: "− 14 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges fixes, annuelles, démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Amortissements",
        total: false,
      },
      {
        cells: [
          {
            text: "− 339 €",
            tone: "plain",
          },
          {
            text: "− 298 €",
            tone: "plain",
          },
          {
            text: "− 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Intérêts",
        total: false,
      },
      {
        cells: [
          {
            text: "− 5 576 €",
            tone: "plain",
          },
          {
            text: "− 6 022 €",
            tone: "plain",
          },
          {
            text: "− 6 323 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "10 031 €",
            tone: "plain",
          },
          {
            text: "12 709 €",
            tone: "plain",
          },
          {
            text: "13 798 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ce qui te reste",
        total: false,
      },
      {
        cells: [
          {
            text: "836 €",
            tone: "warn",
          },
          {
            text: "1 059 €",
            tone: "warn",
          },
          {
            text: "1 150 €",
            tone: "warn",
          },
        ],
        detail: null,
        figure: true,
        label: "Par mois, objectif 1 800 €",
        total: false,
      },
      {
        cells: [
          {
            text: "281 €",
            tone: "plain",
          },
          {
            text: "− 8 969 €",
            tone: "bad",
          },
          {
            text: "− 17 207 €",
            tone: "bad",
          },
        ],
        detail: null,
        label: "Trésorerie en fin d'année",
        total: false,
      },
    ],
    subtitle: "en euros",
    title: "Année par année",
  },
  toolbar: {
    subtitle: "2027 à 2029, la première mois par mois",
    title: "Sur 3 ans",
  },
  whatChanges: {
    datedChanges: {
      changes: [
        {
          chargeId: "d5000000-0000-4000-8000-000000000001",
          said: "Loyer à 450 € dès janv. 2029",
        },
      ],
      detail: "se changent dans Charges",
      label: "Charges datées",
      noneSaid: "aucune",
    },
    firstMonth: {
      choices: [
        {
          month: "2027-01",
          shown: "janvier 2027",
        },
        {
          month: "2027-02",
          shown: "février 2027",
        },
        {
          month: "2027-03",
          shown: "mars 2027",
        },
        {
          month: "2027-04",
          shown: "avril 2027",
        },
        {
          month: "2027-05",
          shown: "mai 2027",
        },
        {
          month: "2027-06",
          shown: "juin 2027",
        },
        {
          month: "2027-07",
          shown: "juillet 2027",
        },
        {
          month: "2027-08",
          shown: "août 2027",
        },
        {
          month: "2027-09",
          shown: "septembre 2027",
        },
        {
          month: "2027-10",
          shown: "octobre 2027",
        },
        {
          month: "2027-11",
          shown: "novembre 2027",
        },
        {
          month: "2027-12",
          shown: "décembre 2027",
        },
        {
          month: "2028-01",
          shown: "janvier 2028",
        },
        {
          month: "2028-02",
          shown: "février 2028",
        },
        {
          month: "2028-03",
          shown: "mars 2028",
        },
        {
          month: "2028-04",
          shown: "avril 2028",
        },
        {
          month: "2028-05",
          shown: "mai 2028",
        },
        {
          month: "2028-06",
          shown: "juin 2028",
        },
        {
          month: "2028-07",
          shown: "juillet 2028",
        },
        {
          month: "2028-08",
          shown: "août 2028",
        },
        {
          month: "2028-09",
          shown: "septembre 2028",
        },
        {
          month: "2028-10",
          shown: "octobre 2028",
        },
        {
          month: "2028-11",
          shown: "novembre 2028",
        },
        {
          month: "2028-12",
          shown: "décembre 2028",
        },
      ],
      label: "Premier mois",
      month: "2027-01",
      shown: "janvier 2027",
    },
    secondYear: {
      label: "Ventes 2028, sur 2027",
      value: "8",
    },
    thirdYear: {
      label: "Ventes 2029, sur 2028",
      value: "5",
    },
    title: "Ce que tu fais évoluer",
  },
};

/** The change of 2028 typed − 150 %, refused. */
export const CHANGE_REFUSED: ErrorDto = {
  data: {
    field: "changeOfTheSecondYear",
  },
  kind: "invalid_change",
  message: "The change of the sales of a year is -100 % or more, such as 8 % or -5 %.",
};

/** The forecast once 2028 is given + 12 %. */
export const STARTED_AT_12: ShownForecast = {
  changeOfTheSecondYear: "12",
  changeOfTheThirdYear: "5",
  contributionBase: "turnover",
  contributionRate: "13",
  contributionRateShown: "13 %",
  firstMonth: "2027-01",
  firstMonthShown: "janvier 2027",
  hours: ["115", "115", "115", "115", "115", "115", "115", "115", "115", "115", "115", "115"],
  id: "d1000000-0000-4000-8000-000000000001",
  missing: [],
  netPayAimedFor: "1 800,00",
  netPayAimedForShown: "1 800 €",
  ownContribution: "8 000,00",
  purchasesVatRate: "5,5",
  state: "started",
  subjectToVat: false,
  vatPeriod: "month",
};

/** The three years read after 2028 is given + 12 %. */
export const THREE_YEARS_AT_12: ShownForecastThreeYears = {
  table: {
    columns: ["2027", "2028", "2029"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54 614 €",
            tone: "plain",
          },
          {
            text: "61 168 €",
            tone: "plain",
          },
          {
            text: "64 226 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "− 9 503 €",
            tone: "plain",
          },
          {
            text: "− 10 644 €",
            tone: "plain",
          },
          {
            text: "− 11 176 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 13 870 €",
            tone: "plain",
          },
          {
            text: "− 13 620 €",
            tone: "plain",
          },
          {
            text: "− 14 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges fixes, annuelles, démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Amortissements",
        total: false,
      },
      {
        cells: [
          {
            text: "− 339 €",
            tone: "plain",
          },
          {
            text: "− 298 €",
            tone: "plain",
          },
          {
            text: "− 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Intérêts",
        total: false,
      },
      {
        cells: [
          {
            text: "− 7 100 €",
            tone: "plain",
          },
          {
            text: "− 7 952 €",
            tone: "plain",
          },
          {
            text: "− 8 349 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "18 204 €",
            tone: "plain",
          },
          {
            text: "23 056 €",
            tone: "plain",
          },
          {
            text: "24 663 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ce qui te reste",
        total: false,
      },
      {
        cells: [
          {
            text: "1 517 €",
            tone: "warn",
          },
          {
            text: "1 921 €",
            tone: "good",
          },
          {
            text: "2 055 €",
            tone: "good",
          },
        ],
        detail: null,
        figure: true,
        label: "Par mois, objectif 1 800 €",
        total: false,
      },
      {
        cells: [
          {
            text: "8 453 €",
            tone: "plain",
          },
          {
            text: "9 551 €",
            tone: "plain",
          },
          {
            text: "12 177 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Trésorerie en fin d'année",
        total: false,
      },
    ],
    subtitle: "en euros",
    title: "Année par année",
  },
  toolbar: {
    subtitle: "2027 à 2029, la première mois par mois",
    title: "Sur 3 ans",
  },
  whatChanges: {
    datedChanges: {
      changes: [
        {
          chargeId: "d5000000-0000-4000-8000-000000000001",
          said: "Loyer à 450 € dès janv. 2029",
        },
      ],
      detail: "se changent dans Charges",
      label: "Charges datées",
      noneSaid: "aucune",
    },
    firstMonth: {
      choices: [
        {
          month: "2027-01",
          shown: "janvier 2027",
        },
        {
          month: "2027-02",
          shown: "février 2027",
        },
        {
          month: "2027-03",
          shown: "mars 2027",
        },
        {
          month: "2027-04",
          shown: "avril 2027",
        },
        {
          month: "2027-05",
          shown: "mai 2027",
        },
        {
          month: "2027-06",
          shown: "juin 2027",
        },
        {
          month: "2027-07",
          shown: "juillet 2027",
        },
        {
          month: "2027-08",
          shown: "août 2027",
        },
        {
          month: "2027-09",
          shown: "septembre 2027",
        },
        {
          month: "2027-10",
          shown: "octobre 2027",
        },
        {
          month: "2027-11",
          shown: "novembre 2027",
        },
        {
          month: "2027-12",
          shown: "décembre 2027",
        },
        {
          month: "2028-01",
          shown: "janvier 2028",
        },
        {
          month: "2028-02",
          shown: "février 2028",
        },
        {
          month: "2028-03",
          shown: "mars 2028",
        },
        {
          month: "2028-04",
          shown: "avril 2028",
        },
        {
          month: "2028-05",
          shown: "mai 2028",
        },
        {
          month: "2028-06",
          shown: "juin 2028",
        },
        {
          month: "2028-07",
          shown: "juillet 2028",
        },
        {
          month: "2028-08",
          shown: "août 2028",
        },
        {
          month: "2028-09",
          shown: "septembre 2028",
        },
        {
          month: "2028-10",
          shown: "octobre 2028",
        },
        {
          month: "2028-11",
          shown: "novembre 2028",
        },
        {
          month: "2028-12",
          shown: "décembre 2028",
        },
      ],
      label: "Premier mois",
      month: "2027-01",
      shown: "janvier 2027",
    },
    secondYear: {
      label: "Ventes 2028, sur 2027",
      value: "12",
    },
    thirdYear: {
      label: "Ventes 2029, sur 2028",
      value: "5",
    },
    title: "Ce que tu fais évoluer",
  },
};

/** The forecast once its first month is March 2027, after + 12 %. */
export const STARTED_IN_MARCH: ShownForecast = {
  changeOfTheSecondYear: "12",
  changeOfTheThirdYear: "5",
  contributionBase: "turnover",
  contributionRate: "13",
  contributionRateShown: "13 %",
  firstMonth: "2027-03",
  firstMonthShown: "mars 2027",
  hours: ["115", "115", "115", "115", "115", "115", "115", "115", "115", "115", "115", "115"],
  id: "d1000000-0000-4000-8000-000000000001",
  missing: [],
  netPayAimedFor: "1 800,00",
  netPayAimedForShown: "1 800 €",
  ownContribution: "8 000,00",
  purchasesVatRate: "5,5",
  state: "started",
  subjectToVat: false,
  vatPeriod: "month",
};

/** The three years read after the first month is March 2027. */
export const THREE_YEARS_IN_MARCH: ShownForecastThreeYears = {
  table: {
    columns: ["Année 1", "Année 2", "Année 3"],
    head: "Les chiffres",
    rows: [
      {
        cells: [
          {
            text: "54 614 €",
            tone: "plain",
          },
          {
            text: "61 168 €",
            tone: "plain",
          },
          {
            text: "64 226 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: false,
      },
      {
        cells: [
          {
            text: "− 9 503 €",
            tone: "plain",
          },
          {
            text: "− 10 644 €",
            tone: "plain",
          },
          {
            text: "− 11 176 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
          {
            text: "− 3 045 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 13 870 €",
            tone: "plain",
          },
          {
            text: "− 13 720 €",
            tone: "plain",
          },
          {
            text: "− 14 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Charges fixes, annuelles, démarrage",
        total: false,
      },
      {
        cells: [
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
          {
            text: "− 2 553 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Amortissements",
        total: false,
      },
      {
        cells: [
          {
            text: "− 339 €",
            tone: "plain",
          },
          {
            text: "− 298 €",
            tone: "plain",
          },
          {
            text: "− 220 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Intérêts",
        total: false,
      },
      {
        cells: [
          {
            text: "− 7 100 €",
            tone: "plain",
          },
          {
            text: "− 7 952 €",
            tone: "plain",
          },
          {
            text: "− 8 349 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "18 204 €",
            tone: "plain",
          },
          {
            text: "22 956 €",
            tone: "plain",
          },
          {
            text: "24 663 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Ce qui te reste",
        total: false,
      },
      {
        cells: [
          {
            text: "1 517 €",
            tone: "warn",
          },
          {
            text: "1 913 €",
            tone: "good",
          },
          {
            text: "2 055 €",
            tone: "good",
          },
        ],
        detail: null,
        figure: true,
        label: "Par mois, objectif 1 800 €",
        total: false,
      },
      {
        cells: [
          {
            text: "8 453 €",
            tone: "plain",
          },
          {
            text: "9 451 €",
            tone: "plain",
          },
          {
            text: "12 077 €",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Trésorerie en fin d'année",
        total: false,
      },
    ],
    subtitle: "en euros",
    title: "Année par année",
  },
  toolbar: {
    subtitle: "Trois années, la première mois par mois",
    title: "Sur 3 ans",
  },
  whatChanges: {
    datedChanges: {
      changes: [
        {
          chargeId: "d5000000-0000-4000-8000-000000000001",
          said: "Loyer à 450 € dès janv. 2029",
        },
      ],
      detail: "se changent dans Charges",
      label: "Charges datées",
      noneSaid: "aucune",
    },
    firstMonth: {
      choices: [
        {
          month: "2027-01",
          shown: "janvier 2027",
        },
        {
          month: "2027-02",
          shown: "février 2027",
        },
        {
          month: "2027-03",
          shown: "mars 2027",
        },
        {
          month: "2027-04",
          shown: "avril 2027",
        },
        {
          month: "2027-05",
          shown: "mai 2027",
        },
        {
          month: "2027-06",
          shown: "juin 2027",
        },
        {
          month: "2027-07",
          shown: "juillet 2027",
        },
        {
          month: "2027-08",
          shown: "août 2027",
        },
        {
          month: "2027-09",
          shown: "septembre 2027",
        },
        {
          month: "2027-10",
          shown: "octobre 2027",
        },
        {
          month: "2027-11",
          shown: "novembre 2027",
        },
        {
          month: "2027-12",
          shown: "décembre 2027",
        },
        {
          month: "2028-01",
          shown: "janvier 2028",
        },
        {
          month: "2028-02",
          shown: "février 2028",
        },
        {
          month: "2028-03",
          shown: "mars 2028",
        },
        {
          month: "2028-04",
          shown: "avril 2028",
        },
        {
          month: "2028-05",
          shown: "mai 2028",
        },
        {
          month: "2028-06",
          shown: "juin 2028",
        },
        {
          month: "2028-07",
          shown: "juillet 2028",
        },
        {
          month: "2028-08",
          shown: "août 2028",
        },
        {
          month: "2028-09",
          shown: "septembre 2028",
        },
        {
          month: "2028-10",
          shown: "octobre 2028",
        },
        {
          month: "2028-11",
          shown: "novembre 2028",
        },
        {
          month: "2028-12",
          shown: "décembre 2028",
        },
      ],
      label: "Premier mois",
      month: "2027-03",
      shown: "mars 2027",
    },
    secondYear: {
      label: "Ventes de l'année 2, sur l'année 1",
      value: "12",
    },
    thirdYear: {
      label: "Ventes de l'année 3, sur l'année 2",
      value: "5",
    },
    title: "Ce que tu fais évoluer",
  },
};

/** L'année read after the first month is March 2027. */
export const YEAR_IN_MARCH: ShownForecastYear = {
  calendar: {
    closedSaid: "mars fermé",
    daysSaid: "251 jours",
    months: [
      {
        daysOpen: "0",
        label: "mars",
        month: "2027-03",
        name: "mars",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "20",
        label: "avr",
        month: "2027-04",
        name: "avril",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22",
        label: "mai",
        month: "2027-05",
        name: "mai",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "juin",
        month: "2027-06",
        name: "juin",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "24",
        label: "juil",
        month: "2027-07",
        name: "juillet",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "25",
        label: "août",
        month: "2027-08",
        name: "août",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "sept",
        month: "2027-09",
        name: "septembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "oct",
        month: "2027-10",
        name: "octobre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "24",
        label: "nov",
        month: "2027-11",
        name: "novembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "22",
        label: "déc",
        month: "2027-12",
        name: "décembre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "20",
        label: "janv",
        month: "2028-01",
        name: "janvier",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "févr",
        month: "2028-02",
        name: "février",
        season: "winter",
        seasonShown: "Hiver",
      },
    ],
  },
  table: {
    columns: [
      "mars",
      "avr.",
      "mai",
      "juin",
      "juil.",
      "août",
      "sept.",
      "oct.",
      "nov.",
      "déc.",
      "janv.",
      "févr.",
    ],
    head: "Calendrier et ventes",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1 908",
            tone: "plain",
          },
          {
            text: "2 099",
            tone: "plain",
          },
          {
            text: "2 003",
            tone: "plain",
          },
          {
            text: "3 434",
            tone: "plain",
          },
          {
            text: "3 578",
            tone: "plain",
          },
          {
            text: "3 721",
            tone: "plain",
          },
          {
            text: "3 721",
            tone: "plain",
          },
          {
            text: "3 434",
            tone: "plain",
          },
          {
            text: "2 099",
            tone: "plain",
          },
          {
            text: "1 908",
            tone: "plain",
          },
          {
            text: "2 003",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Salon de thé",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Marché du samedi",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "350",
            tone: "plain",
          },
          {
            text: "350",
            tone: "plain",
          },
          {
            text: "350",
            tone: "plain",
          },
          {
            text: "650",
            tone: "plain",
          },
          {
            text: "650",
            tone: "plain",
          },
          {
            text: "650",
            tone: "plain",
          },
          {
            text: "650",
            tone: "plain",
          },
          {
            text: "650",
            tone: "plain",
          },
          {
            text: "350",
            tone: "plain",
          },
          {
            text: "350",
            tone: "plain",
          },
          {
            text: "350",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Brunch du dimanche",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "160",
            tone: "plain",
          },
          {
            text: "160",
            tone: "plain",
          },
          {
            text: "240",
            tone: "plain",
          },
          {
            text: "320",
            tone: "plain",
          },
          {
            text: "400",
            tone: "plain",
          },
          {
            text: "560",
            tone: "plain",
          },
          {
            text: "560",
            tone: "plain",
          },
          {
            text: "480",
            tone: "plain",
          },
          {
            text: "320",
            tone: "plain",
          },
          {
            text: "320",
            tone: "plain",
          },
          {
            text: "480",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Goûters d'entreprise",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3 814",
            tone: "plain",
          },
          {
            text: "4 005",
            tone: "plain",
          },
          {
            text: "3 989",
            tone: "plain",
          },
          {
            text: "5 800",
            tone: "plain",
          },
          {
            text: "6 024",
            tone: "plain",
          },
          {
            text: "6 327",
            tone: "plain",
          },
          {
            text: "6 327",
            tone: "plain",
          },
          {
            text: "5 960",
            tone: "plain",
          },
          {
            text: "4 165",
            tone: "plain",
          },
          {
            text: "3 974",
            tone: "plain",
          },
          {
            text: "4 229",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Chiffre d'affaires",
        total: true,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 735",
            tone: "plain",
          },
          {
            text: "− 755",
            tone: "plain",
          },
          {
            text: "− 758",
            tone: "plain",
          },
          {
            text: "− 947",
            tone: "plain",
          },
          {
            text: "− 974",
            tone: "plain",
          },
          {
            text: "− 1 014",
            tone: "plain",
          },
          {
            text: "− 1 014",
            tone: "plain",
          },
          {
            text: "− 972",
            tone: "plain",
          },
          {
            text: "− 780",
            tone: "plain",
          },
          {
            text: "− 760",
            tone: "plain",
          },
          {
            text: "− 795",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Coûts variables",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 1 208",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
          {
            text: "− 70",
            tone: "plain",
          },
        ],
        detail: null,
        label: "Personnel",
        total: false,
      },
      {
        cells: [
          {
            text: "− 1 598",
            tone: "plain",
          },
          {
            text: "− 1 381",
            tone: "plain",
          },
          {
            text: "− 1 381",
            tone: "plain",
          },
          {
            text: "− 1 380",
            tone: "plain",
          },
          {
            text: "− 1 380",
            tone: "plain",
          },
          {
            text: "− 1 379",
            tone: "plain",
          },
          {
            text: "− 1 379",
            tone: "plain",
          },
          {
            text: "− 1 378",
            tone: "plain",
          },
          {
            text: "− 1 378",
            tone: "plain",
          },
          {
            text: "− 1 377",
            tone: "plain",
          },
          {
            text: "− 1 377",
            tone: "plain",
          },
          {
            text: "− 1 376",
            tone: "plain",
          },
        ],
        detail: "et amortissements",
        label: "Charges",
        total: false,
      },
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "− 496",
            tone: "plain",
          },
          {
            text: "− 521",
            tone: "plain",
          },
          {
            text: "− 519",
            tone: "plain",
          },
          {
            text: "− 754",
            tone: "plain",
          },
          {
            text: "− 783",
            tone: "plain",
          },
          {
            text: "− 822",
            tone: "plain",
          },
          {
            text: "− 822",
            tone: "plain",
          },
          {
            text: "− 775",
            tone: "plain",
          },
          {
            text: "− 541",
            tone: "plain",
          },
          {
            text: "− 517",
            tone: "plain",
          },
          {
            text: "− 550",
            tone: "plain",
          },
        ],
        detail: "13 % du chiffre",
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "− 1 598",
            tone: "bad",
          },
          {
            text: "1 132",
            tone: "plain",
          },
          {
            text: "1 279",
            tone: "plain",
          },
          {
            text: "1 263",
            tone: "plain",
          },
          {
            text: "2 650",
            tone: "plain",
          },
          {
            text: "2 817",
            tone: "plain",
          },
          {
            text: "1 904",
            tone: "plain",
          },
          {
            text: "1 905",
            tone: "plain",
          },
          {
            text: "2 766",
            tone: "plain",
          },
          {
            text: "1 396",
            tone: "plain",
          },
          {
            text: "1 250",
            tone: "plain",
          },
          {
            text: "1 438",
            tone: "plain",
          },
        ],
        detail: "objectif 1 800 €",
        label: "Ce qui te reste",
        total: true,
      },
    ],
    subtitle: "en euros, selon les jours ouverts et la saison",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "54 614 € de chiffre d'affaires, 18 204 € pour toi",
    title: "La première année",
  },
};
