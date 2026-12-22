import type { ErrorDto, ShownCalendar, ShownForecastYear } from "../api/bindings.ts";

// Examples: L'année of the forecast of the fictional example data of M4 (CPT-27.19), its venue
// made not subject to VAT, as the core answers it on the set's today, 30 November 2026 (CPT-27.21,
// CPT-27.23), dumped once from the core on SQLite by a test not committed: the first year of the
// base and of "Prudent", then, one after the other, August given 0 days, then no season, May given
// 22,5 days, and 32 days refused, each write's calendar and the year read after it.

/** The first year of the base: 54 614 € of turnover, 18 204 € for the person, January closed. */
export const YEAR: ShownForecastYear = {
  calendar: {
    closedSaid: "janvier fermé",
    daysSaid: "251 jours",
    months: [
      {
        daysOpen: "0",
        label: "janv",
        month: "2027-01",
        name: "janvier",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "20",
        label: "févr",
        month: "2027-02",
        name: "février",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22",
        label: "mars",
        month: "2027-03",
        name: "mars",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "avr",
        month: "2027-04",
        name: "avril",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "24",
        label: "mai",
        month: "2027-05",
        name: "mai",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "25",
        label: "juin",
        month: "2027-06",
        name: "juin",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "juil",
        month: "2027-07",
        name: "juillet",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "août",
        month: "2027-08",
        name: "août",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "24",
        label: "sept",
        month: "2027-09",
        name: "septembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "22",
        label: "oct",
        month: "2027-10",
        name: "octobre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "20",
        label: "nov",
        month: "2027-11",
        name: "novembre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "déc",
        month: "2027-12",
        name: "décembre",
        season: "winter",
        seasonShown: "Hiver",
      },
    ],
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
    head: "Calendrier et ventes",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "2\u202f003",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "3\u202f578",
            tone: "plain",
          },
          {
            text: "3\u202f721",
            tone: "plain",
          },
          {
            text: "3\u202f721",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f003",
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
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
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
            text: "3\u202f814",
            tone: "plain",
          },
          {
            text: "4\u202f005",
            tone: "plain",
          },
          {
            text: "3\u202f989",
            tone: "plain",
          },
          {
            text: "5\u202f800",
            tone: "plain",
          },
          {
            text: "6\u202f024",
            tone: "plain",
          },
          {
            text: "6\u202f327",
            tone: "plain",
          },
          {
            text: "6\u202f327",
            tone: "plain",
          },
          {
            text: "5\u202f960",
            tone: "plain",
          },
          {
            text: "4\u202f165",
            tone: "plain",
          },
          {
            text: "3\u202f974",
            tone: "plain",
          },
          {
            text: "4\u202f229",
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
            text: "\u2212\u00a0735",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0755",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0758",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0947",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0974",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f014",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f014",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0972",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0780",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0760",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0795",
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
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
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
            text: "\u2212\u00a01\u202f598",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f376",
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
            text: "\u2212\u00a0496",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0521",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0519",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0754",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0783",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0822",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0822",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0775",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0541",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0517",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0550",
            tone: "plain",
          },
        ],
        detail: "13\u00a0% du chiffre",
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "\u2212\u00a01\u202f598",
            tone: "bad",
          },
          {
            text: "1\u202f132",
            tone: "plain",
          },
          {
            text: "1\u202f279",
            tone: "plain",
          },
          {
            text: "1\u202f263",
            tone: "plain",
          },
          {
            text: "2\u202f650",
            tone: "plain",
          },
          {
            text: "2\u202f817",
            tone: "plain",
          },
          {
            text: "1\u202f904",
            tone: "plain",
          },
          {
            text: "1\u202f905",
            tone: "plain",
          },
          {
            text: "2\u202f766",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f250",
            tone: "plain",
          },
          {
            text: "1\u202f438",
            tone: "plain",
          },
        ],
        detail: "objectif 1\u202f800\u00a0€",
        label: "Ce qui te reste",
        total: true,
      },
    ],
    subtitle: "en euros, selon les jours ouverts et la saison",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "54\u202f614\u00a0€ de chiffre d'affaires, 18\u202f204\u00a0€ pour toi",
    title: "L'année 2027",
  },
};

/** The first year of "Prudent": its sales, the calendar of the base. */
export const YEAR_OF_PRUDENT: ShownForecastYear = {
  calendar: {
    closedSaid: "janvier fermé",
    daysSaid: "251 jours",
    months: [
      {
        daysOpen: "0",
        label: "janv",
        month: "2027-01",
        name: "janvier",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "20",
        label: "févr",
        month: "2027-02",
        name: "février",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22",
        label: "mars",
        month: "2027-03",
        name: "mars",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "avr",
        month: "2027-04",
        name: "avril",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "24",
        label: "mai",
        month: "2027-05",
        name: "mai",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "25",
        label: "juin",
        month: "2027-06",
        name: "juin",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "juil",
        month: "2027-07",
        name: "juillet",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "août",
        month: "2027-08",
        name: "août",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "24",
        label: "sept",
        month: "2027-09",
        name: "septembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "22",
        label: "oct",
        month: "2027-10",
        name: "octobre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "20",
        label: "nov",
        month: "2027-11",
        name: "novembre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "déc",
        month: "2027-12",
        name: "décembre",
        season: "winter",
        seasonShown: "Hiver",
      },
    ],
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
    head: "Calendrier et ventes",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1\u202f526",
            tone: "plain",
          },
          {
            text: "1\u202f679",
            tone: "plain",
          },
          {
            text: "1\u202f603",
            tone: "plain",
          },
          {
            text: "2\u202f748",
            tone: "plain",
          },
          {
            text: "2\u202f862",
            tone: "plain",
          },
          {
            text: "2\u202f976",
            tone: "plain",
          },
          {
            text: "2\u202f976",
            tone: "plain",
          },
          {
            text: "2\u202f748",
            tone: "plain",
          },
          {
            text: "1\u202f679",
            tone: "plain",
          },
          {
            text: "1\u202f526",
            tone: "plain",
          },
          {
            text: "1\u202f603",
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
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
            tone: "plain",
          },
          {
            text: "1\u202f117",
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
            text: "280",
            tone: "plain",
          },
          {
            text: "280",
            tone: "plain",
          },
          {
            text: "280",
            tone: "plain",
          },
          {
            text: "520",
            tone: "plain",
          },
          {
            text: "520",
            tone: "plain",
          },
          {
            text: "520",
            tone: "plain",
          },
          {
            text: "520",
            tone: "plain",
          },
          {
            text: "520",
            tone: "plain",
          },
          {
            text: "280",
            tone: "plain",
          },
          {
            text: "280",
            tone: "plain",
          },
          {
            text: "280",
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
            text: "96",
            tone: "plain",
          },
          {
            text: "96",
            tone: "plain",
          },
          {
            text: "144",
            tone: "plain",
          },
          {
            text: "192",
            tone: "plain",
          },
          {
            text: "240",
            tone: "plain",
          },
          {
            text: "336",
            tone: "plain",
          },
          {
            text: "336",
            tone: "plain",
          },
          {
            text: "288",
            tone: "plain",
          },
          {
            text: "192",
            tone: "plain",
          },
          {
            text: "192",
            tone: "plain",
          },
          {
            text: "288",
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
            text: "3\u202f019",
            tone: "plain",
          },
          {
            text: "3\u202f172",
            tone: "plain",
          },
          {
            text: "3\u202f144",
            tone: "plain",
          },
          {
            text: "4\u202f576",
            tone: "plain",
          },
          {
            text: "4\u202f739",
            tone: "plain",
          },
          {
            text: "4\u202f949",
            tone: "plain",
          },
          {
            text: "4\u202f949",
            tone: "plain",
          },
          {
            text: "4\u202f672",
            tone: "plain",
          },
          {
            text: "3\u202f268",
            tone: "plain",
          },
          {
            text: "3\u202f115",
            tone: "plain",
          },
          {
            text: "3\u202f288",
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
            text: "\u2212\u00a0583",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0599",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0599",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0747",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0767",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0793",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0793",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0762",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0614",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0598",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0621",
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
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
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
            text: "\u2212\u00a01\u202f598",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f376",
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
            text: "\u2212\u00a0392",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0412",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0409",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0595",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0616",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0643",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0643",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0607",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0425",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0405",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0427",
            tone: "plain",
          },
        ],
        detail: "13\u00a0% du chiffre",
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "\u2212\u00a01\u202f598",
            tone: "bad",
          },
          {
            text: "592",
            tone: "plain",
          },
          {
            text: "710",
            tone: "plain",
          },
          {
            text: "686",
            tone: "plain",
          },
          {
            text: "1\u202f784",
            tone: "plain",
          },
          {
            text: "1\u202f907",
            tone: "plain",
          },
          {
            text: "926",
            tone: "plain",
          },
          {
            text: "927",
            tone: "plain",
          },
          {
            text: "1\u202f855",
            tone: "plain",
          },
          {
            text: "782",
            tone: "plain",
          },
          {
            text: "665",
            tone: "plain",
          },
          {
            text: "793",
            tone: "plain",
          },
        ],
        detail: "objectif 1\u202f800\u00a0€",
        label: "Ce qui te reste",
        total: true,
      },
    ],
    subtitle: "en euros, selon les jours ouverts et la saison",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "42\u202f891\u00a0€ de chiffre d'affaires, 10\u202f031\u00a0€ pour toi",
    title: "L'année 2027",
  },
};

/** The calendar once August is given 0 days, its season kept. */
export const AUGUST_WITHOUT_DAYS: ShownCalendar = {
  closedSaid: "janvier, août fermé",
  daysSaid: "225 jours",
  months: [
    {
      daysOpen: "0",
      label: "janv",
      month: "2027-01",
      name: "janvier",
      season: null,
      seasonShown: "–",
    },
    {
      daysOpen: "20",
      label: "févr",
      month: "2027-02",
      name: "février",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "22",
      label: "mars",
      month: "2027-03",
      name: "mars",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "21",
      label: "avr",
      month: "2027-04",
      name: "avril",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "24",
      label: "mai",
      month: "2027-05",
      name: "mai",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "25",
      label: "juin",
      month: "2027-06",
      name: "juin",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "26",
      label: "juil",
      month: "2027-07",
      name: "juillet",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "0",
      label: "août",
      month: "2027-08",
      name: "août",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "24",
      label: "sept",
      month: "2027-09",
      name: "septembre",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "22",
      label: "oct",
      month: "2027-10",
      name: "octobre",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "20",
      label: "nov",
      month: "2027-11",
      name: "novembre",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "21",
      label: "déc",
      month: "2027-12",
      name: "décembre",
      season: "winter",
      seasonShown: "Hiver",
    },
  ],
};

/** The year once August is given 0 days: no salon in August, the brunch kept. */
export const YEAR_AUGUST_WITHOUT_DAYS: ShownForecastYear = {
  calendar: {
    closedSaid: "janvier, août fermé",
    daysSaid: "225 jours",
    months: [
      {
        daysOpen: "0",
        label: "janv",
        month: "2027-01",
        name: "janvier",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "20",
        label: "févr",
        month: "2027-02",
        name: "février",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22",
        label: "mars",
        month: "2027-03",
        name: "mars",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "avr",
        month: "2027-04",
        name: "avril",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "24",
        label: "mai",
        month: "2027-05",
        name: "mai",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "25",
        label: "juin",
        month: "2027-06",
        name: "juin",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "juil",
        month: "2027-07",
        name: "juillet",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "0",
        label: "août",
        month: "2027-08",
        name: "août",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "24",
        label: "sept",
        month: "2027-09",
        name: "septembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "22",
        label: "oct",
        month: "2027-10",
        name: "octobre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "20",
        label: "nov",
        month: "2027-11",
        name: "novembre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "déc",
        month: "2027-12",
        name: "décembre",
        season: "winter",
        seasonShown: "Hiver",
      },
    ],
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
    head: "Calendrier et ventes",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "2\u202f003",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "3\u202f578",
            tone: "plain",
          },
          {
            text: "3\u202f721",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f003",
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
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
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
            text: "3\u202f814",
            tone: "plain",
          },
          {
            text: "4\u202f005",
            tone: "plain",
          },
          {
            text: "3\u202f989",
            tone: "plain",
          },
          {
            text: "5\u202f800",
            tone: "plain",
          },
          {
            text: "6\u202f024",
            tone: "plain",
          },
          {
            text: "6\u202f327",
            tone: "plain",
          },
          {
            text: "2\u202f606",
            tone: "plain",
          },
          {
            text: "5\u202f960",
            tone: "plain",
          },
          {
            text: "4\u202f165",
            tone: "plain",
          },
          {
            text: "3\u202f974",
            tone: "plain",
          },
          {
            text: "4\u202f229",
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
            text: "\u2212\u00a0735",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0755",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0758",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0947",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0974",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f014",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0632",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0972",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0780",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0760",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0795",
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
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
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
            text: "\u2212\u00a01\u202f598",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f376",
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
            text: "\u2212\u00a0496",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0521",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0519",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0754",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0783",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0822",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0339",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0775",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0541",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0517",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0550",
            tone: "plain",
          },
        ],
        detail: "13\u00a0% du chiffre",
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "\u2212\u00a01\u202f598",
            tone: "bad",
          },
          {
            text: "1\u202f132",
            tone: "plain",
          },
          {
            text: "1\u202f279",
            tone: "plain",
          },
          {
            text: "1\u202f263",
            tone: "plain",
          },
          {
            text: "2\u202f650",
            tone: "plain",
          },
          {
            text: "2\u202f817",
            tone: "plain",
          },
          {
            text: "1\u202f904",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0950",
            tone: "bad",
          },
          {
            text: "2\u202f766",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f250",
            tone: "plain",
          },
          {
            text: "1\u202f438",
            tone: "plain",
          },
        ],
        detail: "objectif 1\u202f800\u00a0€",
        label: "Ce qui te reste",
        total: true,
      },
    ],
    subtitle: "en euros, selon les jours ouverts et la saison",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "50\u202f893\u00a0€ de chiffre d'affaires, 15\u202f349\u00a0€ pour toi",
    title: "L'année 2027",
  },
};

/** The calendar once August has no season either. */
export const AUGUST_CLOSED: ShownCalendar = {
  closedSaid: "janvier, août fermé",
  daysSaid: "225 jours",
  months: [
    {
      daysOpen: "0",
      label: "janv",
      month: "2027-01",
      name: "janvier",
      season: null,
      seasonShown: "–",
    },
    {
      daysOpen: "20",
      label: "févr",
      month: "2027-02",
      name: "février",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "22",
      label: "mars",
      month: "2027-03",
      name: "mars",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "21",
      label: "avr",
      month: "2027-04",
      name: "avril",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "24",
      label: "mai",
      month: "2027-05",
      name: "mai",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "25",
      label: "juin",
      month: "2027-06",
      name: "juin",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "26",
      label: "juil",
      month: "2027-07",
      name: "juillet",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "0",
      label: "août",
      month: "2027-08",
      name: "août",
      season: null,
      seasonShown: "–",
    },
    {
      daysOpen: "24",
      label: "sept",
      month: "2027-09",
      name: "septembre",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "22",
      label: "oct",
      month: "2027-10",
      name: "octobre",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "20",
      label: "nov",
      month: "2027-11",
      name: "novembre",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "21",
      label: "déc",
      month: "2027-12",
      name: "décembre",
      season: "winter",
      seasonShown: "Hiver",
    },
  ],
};

/** The year once August is closed: no salon and no brunch in August. */
export const YEAR_AUGUST_CLOSED: ShownForecastYear = {
  calendar: {
    closedSaid: "janvier, août fermé",
    daysSaid: "225 jours",
    months: [
      {
        daysOpen: "0",
        label: "janv",
        month: "2027-01",
        name: "janvier",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "20",
        label: "févr",
        month: "2027-02",
        name: "février",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22",
        label: "mars",
        month: "2027-03",
        name: "mars",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "avr",
        month: "2027-04",
        name: "avril",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "24",
        label: "mai",
        month: "2027-05",
        name: "mai",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "25",
        label: "juin",
        month: "2027-06",
        name: "juin",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "juil",
        month: "2027-07",
        name: "juillet",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "0",
        label: "août",
        month: "2027-08",
        name: "août",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "24",
        label: "sept",
        month: "2027-09",
        name: "septembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "22",
        label: "oct",
        month: "2027-10",
        name: "octobre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "20",
        label: "nov",
        month: "2027-11",
        name: "novembre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "déc",
        month: "2027-12",
        name: "décembre",
        season: "winter",
        seasonShown: "Hiver",
      },
    ],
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
    head: "Calendrier et ventes",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "2\u202f003",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "3\u202f578",
            tone: "plain",
          },
          {
            text: "3\u202f721",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f003",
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
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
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
            text: "–",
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
            text: "3\u202f814",
            tone: "plain",
          },
          {
            text: "4\u202f005",
            tone: "plain",
          },
          {
            text: "3\u202f989",
            tone: "plain",
          },
          {
            text: "5\u202f800",
            tone: "plain",
          },
          {
            text: "6\u202f024",
            tone: "plain",
          },
          {
            text: "6\u202f327",
            tone: "plain",
          },
          {
            text: "1\u202f956",
            tone: "plain",
          },
          {
            text: "5\u202f960",
            tone: "plain",
          },
          {
            text: "4\u202f165",
            tone: "plain",
          },
          {
            text: "3\u202f974",
            tone: "plain",
          },
          {
            text: "4\u202f229",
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
            text: "\u2212\u00a0735",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0755",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0758",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0947",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0974",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f014",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0568",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0972",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0780",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0760",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0795",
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
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f138",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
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
            text: "\u2212\u00a01\u202f598",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f376",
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
            text: "\u2212\u00a0496",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0521",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0519",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0754",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0783",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0822",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0254",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0775",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0541",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0517",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0550",
            tone: "plain",
          },
        ],
        detail: "13\u00a0% du chiffre",
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "\u2212\u00a01\u202f598",
            tone: "bad",
          },
          {
            text: "1\u202f132",
            tone: "plain",
          },
          {
            text: "1\u202f279",
            tone: "plain",
          },
          {
            text: "1\u202f263",
            tone: "plain",
          },
          {
            text: "2\u202f650",
            tone: "plain",
          },
          {
            text: "2\u202f817",
            tone: "plain",
          },
          {
            text: "1\u202f904",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "bad",
          },
          {
            text: "2\u202f766",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f250",
            tone: "plain",
          },
          {
            text: "1\u202f438",
            tone: "plain",
          },
        ],
        detail: "objectif 1\u202f800\u00a0€",
        label: "Ce qui te reste",
        total: true,
      },
    ],
    subtitle: "en euros, selon les jours ouverts et la saison",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "50\u202f243\u00a0€ de chiffre d'affaires, 14\u202f918\u00a0€ pour toi",
    title: "L'année 2027",
  },
};

/** The calendar once May is given 22,5 days. */
export const MAY_AT_22_5: ShownCalendar = {
  closedSaid: "janvier, août fermé",
  daysSaid: "223,5 jours",
  months: [
    {
      daysOpen: "0",
      label: "janv",
      month: "2027-01",
      name: "janvier",
      season: null,
      seasonShown: "–",
    },
    {
      daysOpen: "20",
      label: "févr",
      month: "2027-02",
      name: "février",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "22",
      label: "mars",
      month: "2027-03",
      name: "mars",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "21",
      label: "avr",
      month: "2027-04",
      name: "avril",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "22,5",
      label: "mai",
      month: "2027-05",
      name: "mai",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "25",
      label: "juin",
      month: "2027-06",
      name: "juin",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "26",
      label: "juil",
      month: "2027-07",
      name: "juillet",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "0",
      label: "août",
      month: "2027-08",
      name: "août",
      season: null,
      seasonShown: "–",
    },
    {
      daysOpen: "24",
      label: "sept",
      month: "2027-09",
      name: "septembre",
      season: "summer",
      seasonShown: "Été",
    },
    {
      daysOpen: "22",
      label: "oct",
      month: "2027-10",
      name: "octobre",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "20",
      label: "nov",
      month: "2027-11",
      name: "novembre",
      season: "winter",
      seasonShown: "Hiver",
    },
    {
      daysOpen: "21",
      label: "déc",
      month: "2027-12",
      name: "décembre",
      season: "winter",
      seasonShown: "Hiver",
    },
  ],
};

/** The year once May is given 22,5 days. */
export const YEAR_MAY_AT_22_5: ShownForecastYear = {
  calendar: {
    closedSaid: "janvier, août fermé",
    daysSaid: "223,5 jours",
    months: [
      {
        daysOpen: "0",
        label: "janv",
        month: "2027-01",
        name: "janvier",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "20",
        label: "févr",
        month: "2027-02",
        name: "février",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22",
        label: "mars",
        month: "2027-03",
        name: "mars",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "avr",
        month: "2027-04",
        name: "avril",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "22,5",
        label: "mai",
        month: "2027-05",
        name: "mai",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "25",
        label: "juin",
        month: "2027-06",
        name: "juin",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "26",
        label: "juil",
        month: "2027-07",
        name: "juillet",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "0",
        label: "août",
        month: "2027-08",
        name: "août",
        season: null,
        seasonShown: "–",
      },
      {
        daysOpen: "24",
        label: "sept",
        month: "2027-09",
        name: "septembre",
        season: "summer",
        seasonShown: "Été",
      },
      {
        daysOpen: "22",
        label: "oct",
        month: "2027-10",
        name: "octobre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "20",
        label: "nov",
        month: "2027-11",
        name: "novembre",
        season: "winter",
        seasonShown: "Hiver",
      },
      {
        daysOpen: "21",
        label: "déc",
        month: "2027-12",
        name: "décembre",
        season: "winter",
        seasonShown: "Hiver",
      },
    ],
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
    head: "Calendrier et ventes",
    rows: [
      {
        cells: [
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "2\u202f003",
            tone: "plain",
          },
          {
            text: "3\u202f220",
            tone: "plain",
          },
          {
            text: "3\u202f578",
            tone: "plain",
          },
          {
            text: "3\u202f721",
            tone: "plain",
          },
          {
            text: "–",
            tone: "plain",
          },
          {
            text: "3\u202f434",
            tone: "plain",
          },
          {
            text: "2\u202f099",
            tone: "plain",
          },
          {
            text: "1\u202f908",
            tone: "plain",
          },
          {
            text: "2\u202f003",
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
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f396",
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
            text: "–",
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
            text: "3\u202f814",
            tone: "plain",
          },
          {
            text: "4\u202f005",
            tone: "plain",
          },
          {
            text: "3\u202f989",
            tone: "plain",
          },
          {
            text: "5\u202f586",
            tone: "plain",
          },
          {
            text: "6\u202f024",
            tone: "plain",
          },
          {
            text: "6\u202f327",
            tone: "plain",
          },
          {
            text: "1\u202f956",
            tone: "plain",
          },
          {
            text: "5\u202f960",
            tone: "plain",
          },
          {
            text: "4\u202f165",
            tone: "plain",
          },
          {
            text: "3\u202f974",
            tone: "plain",
          },
          {
            text: "4\u202f229",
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
            text: "\u2212\u00a0735",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0755",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0758",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0925",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0974",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f014",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0568",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0972",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0780",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0760",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0795",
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
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f208",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f138",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
            tone: "plain",
          },
          {
            text: "\u2212\u00a070",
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
            text: "\u2212\u00a01\u202f598",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f380",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f379",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f378",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f377",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f376",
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
            text: "\u2212\u00a0496",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0521",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0519",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0726",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0783",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0822",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0254",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0775",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0541",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0517",
            tone: "plain",
          },
          {
            text: "\u2212\u00a0550",
            tone: "plain",
          },
        ],
        detail: "13\u00a0% du chiffre",
        label: "Cotisations",
        total: false,
      },
      {
        cells: [
          {
            text: "\u2212\u00a01\u202f598",
            tone: "bad",
          },
          {
            text: "1\u202f132",
            tone: "plain",
          },
          {
            text: "1\u202f279",
            tone: "plain",
          },
          {
            text: "1\u202f263",
            tone: "plain",
          },
          {
            text: "2\u202f485",
            tone: "plain",
          },
          {
            text: "2\u202f817",
            tone: "plain",
          },
          {
            text: "1\u202f904",
            tone: "plain",
          },
          {
            text: "\u2212\u00a01\u202f381",
            tone: "bad",
          },
          {
            text: "2\u202f766",
            tone: "plain",
          },
          {
            text: "1\u202f396",
            tone: "plain",
          },
          {
            text: "1\u202f250",
            tone: "plain",
          },
          {
            text: "1\u202f438",
            tone: "plain",
          },
        ],
        detail: "objectif 1\u202f800\u00a0€",
        label: "Ce qui te reste",
        total: true,
      },
    ],
    subtitle: "en euros, selon les jours ouverts et la saison",
    title: "Mois par mois",
  },
  toolbar: {
    subtitle: "50\u202f029\u00a0€ de chiffre d'affaires, 14\u202f753\u00a0€ pour toi",
    title: "L'année 2027",
  },
};

/** 32 days in May, refused: more days open than the month has. */
export const DAYS_REFUSED: ErrorDto = {
  data: {
    field: "days",
  },
  kind: "invalid_days",
  message:
    "The days open of a month are a whole or half number from 0 to the days of the month, such as 22 or 22,5.",
};
