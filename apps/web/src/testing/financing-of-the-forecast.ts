import type { ErrorDto, LoanWritten, ShownFinancing, ShownLoan } from "../api/bindings.ts";

// Examples: the financing of the forecast of the fictional example data of M4 (CPT-27.19), its
// venue made not subject to VAT, as the core answers it on the set's today, 30 November 2026
// (CPT-27.32, CPT-27.13), dumped once from the core on SQLite by a test not committed: the own
// contribution, the two loans and the aid, and the start; the inspectors of both loans; the honour
// loan refused a deferral of 30 months, then without deferral; the own contribution refused, then
// at 9 000 €; an aid added, given 1 000 € and June, deleted then brought back; and a loan added.

/** The financing: 14 150 € of needs at the start, 7 850 € left on the account. */
export const FINANCING: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "8\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "7\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "22\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "8\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** The honour loan's inspector: 4 000 € at 0 % over 48 months after 6, 83,33 € a month from August 2027. */
export const PRET: ShownLoan = {
  amount: "4\u202f000,00",
  deferral: 6,
  id: "d9000000-0000-4000-8000-000000000002",
  interest: {
    detail: null,
    label: "Intérêts sur la durée",
    value: "0\u00a0€",
  },
  months: 48,
  name: "Prêt d'honneur",
  note: "Sans intérêt, à ton nom, réseau d'accompagnement exemple",
  payment: {
    detail: "dès août 2027",
    label: "Par mois",
    value: "83,33\u00a0€",
  },
  source: "estimated",
  sourceShown: "Estimé",
  subtitle: "Prêt sans intérêt",
  yearlyRate: "0",
};

/** The bank loan's inspector. */
export const EMPRUNT: ShownLoan = {
  amount: "10\u202f000,00",
  deferral: 0,
  id: "d9000000-0000-4000-8000-000000000001",
  interest: {
    detail: null,
    label: "Intérêts sur la durée",
    value: "1\u202f050\u00a0€",
  },
  months: 60,
  name: "Emprunt bancaire",
  note: "Proposition exemple",
  payment: {
    detail: "dès février 2027",
    label: "Par mois",
    value: "184,17\u00a0€",
  },
  source: "quote",
  sourceShown: "Devis",
  subtitle: "Prêt avec intérêts",
  yearlyRate: "4",
};

/** A deferral of 30 months on the honour loan, refused on its field. */
export const DEFERRAL_REFUSED: ErrorDto = {
  data: {
    field: "deferral",
  },
  kind: "invalid_loan",
  message:
    "A loan runs from 1 to 360 months after a deferral of 0 to 24 months, at a yearly rate of 0 % or more, such as 60 months at 4 %.",
};

/** -1 as the own contribution, refused on its field. */
export const OWN_REFUSED: ErrorDto = {
  data: {
    field: "ownContribution",
  },
  kind: "invalid_amount",
  message: "The own contribution is 0 € or more, such as 8 000 €.",
};

/** The honour loan without deferral: from February 2027. */
export const PRET_WITHOUT_DEFERRAL: LoanWritten = {
  financing: {
    aids: [
      {
        amount: "1\u202f500,00",
        id: "da000000-0000-4000-8000-000000000001",
        month: "2027-04",
        monthShown: "avr. 2027",
        name: "Aide à la création",
        note: "Aide régionale exemple",
        source: "estimated",
        sourceShown: "Estimé",
        subtitle: "Aide, rien à rembourser",
      },
    ],
    monthChoices: [
      {
        month: "2027-01",
        shown: "janv. 2027",
      },
      {
        month: "2027-02",
        shown: "févr. 2027",
      },
      {
        month: "2027-03",
        shown: "mars 2027",
      },
      {
        month: "2027-04",
        shown: "avr. 2027",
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
        shown: "juil. 2027",
      },
      {
        month: "2027-08",
        shown: "août 2027",
      },
      {
        month: "2027-09",
        shown: "sept. 2027",
      },
      {
        month: "2027-10",
        shown: "oct. 2027",
      },
      {
        month: "2027-11",
        shown: "nov. 2027",
      },
      {
        month: "2027-12",
        shown: "déc. 2027",
      },
      {
        month: "2028-01",
        shown: "janv. 2028",
      },
      {
        month: "2028-02",
        shown: "févr. 2028",
      },
      {
        month: "2028-03",
        shown: "mars 2028",
      },
      {
        month: "2028-04",
        shown: "avr. 2028",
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
        shown: "juil. 2028",
      },
      {
        month: "2028-08",
        shown: "août 2028",
      },
      {
        month: "2028-09",
        shown: "sept. 2028",
      },
      {
        month: "2028-10",
        shown: "oct. 2028",
      },
      {
        month: "2028-11",
        shown: "nov. 2028",
      },
      {
        month: "2028-12",
        shown: "déc. 2028",
      },
      {
        month: "2029-01",
        shown: "janv. 2029",
      },
      {
        month: "2029-02",
        shown: "févr. 2029",
      },
      {
        month: "2029-03",
        shown: "mars 2029",
      },
      {
        month: "2029-04",
        shown: "avr. 2029",
      },
      {
        month: "2029-05",
        shown: "mai 2029",
      },
      {
        month: "2029-06",
        shown: "juin 2029",
      },
      {
        month: "2029-07",
        shown: "juil. 2029",
      },
      {
        month: "2029-08",
        shown: "août 2029",
      },
      {
        month: "2029-09",
        shown: "sept. 2029",
      },
      {
        month: "2029-10",
        shown: "oct. 2029",
      },
      {
        month: "2029-11",
        shown: "nov. 2029",
      },
      {
        month: "2029-12",
        shown: "déc. 2029",
      },
    ],
    ownContribution: "8\u202f000,00",
    start: {
      aids: [
        {
          detail: "versée en avril",
          label: "Aide à la création",
          value: "+\u00a01\u202f500\u00a0€",
        },
      ],
      left: {
        detail: null,
        label: "Reste sur le compte au départ",
        value: "7\u202f850\u00a0€",
      },
      leftBelowZero: false,
      lines: [
        {
          detail: null,
          label: "Apport et prêts",
          value: "22\u202f000\u00a0€",
        },
        {
          detail: "ceux retenus",
          label: "Investissements",
          value: "\u2212\u00a012\u202f500\u00a0€",
        },
        {
          detail: "dépôt de garantie, stock de départ, frais de création",
          label: "Démarrage",
          value: "\u2212\u00a01\u202f650\u00a0€",
        },
      ],
      title: "Au départ",
    },
    toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
    whatPays: {
      rows: [
        {
          id: null,
          interestFree: false,
          of: "own_contribution",
          subtitle: "le tien",
          title: "Apport",
          value: "8\u202f000\u00a0€",
        },
        {
          id: "d9000000-0000-4000-8000-000000000001",
          interestFree: false,
          of: "loan",
          subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
          title: "Emprunt bancaire",
          value: "10\u202f000\u00a0€",
        },
        {
          id: "d9000000-0000-4000-8000-000000000002",
          interestFree: true,
          of: "loan",
          subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois",
          title: "Prêt d'honneur",
          value: "4\u202f000\u00a0€",
        },
        {
          id: "da000000-0000-4000-8000-000000000001",
          interestFree: false,
          of: "aid",
          subtitle: "versée en avril, rien à rembourser",
          title: "Aide à la création",
          value: "1\u202f500\u00a0€",
        },
      ],
      subtitle: "apport, prêts et aides",
      title: "Ce qui le paie",
    },
  },
  loan: {
    amount: "4\u202f000,00",
    deferral: 0,
    id: "d9000000-0000-4000-8000-000000000002",
    interest: {
      detail: null,
      label: "Intérêts sur la durée",
      value: "0\u00a0€",
    },
    months: 48,
    name: "Prêt d'honneur",
    note: "Sans intérêt, à ton nom, réseau d'accompagnement exemple",
    payment: {
      detail: "dès février 2027",
      label: "Par mois",
      value: "83,33\u00a0€",
    },
    source: "estimated",
    sourceShown: "Estimé",
    subtitle: "Prêt sans intérêt",
    yearlyRate: "0",
  },
};

/** Then the own contribution at 9 000 €. */
export const OWN_9000: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "9\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "8\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "23\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "9\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** "Aide exemple" added, at 0 € in January 2027, to estimate. */
export const AID_ADDED: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
    {
      amount: "0,00",
      id: "01a29d56-1dbc-7071-a202-b75144d2562d",
      month: "2027-01",
      monthShown: "janv. 2027",
      name: "Aide exemple",
      note: null,
      source: "to_estimate",
      sourceShown: "À estimer",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "8\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
      {
        detail: "versée en janvier",
        label: "Aide exemple",
        value: "+\u00a00\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "7\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "22\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "8\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
      {
        id: "01a29d56-1dbc-7071-a202-b75144d2562d",
        interestFree: false,
        of: "aid",
        subtitle: "versée en janvier, rien à rembourser",
        title: "Aide exemple",
        value: "0\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** Then given 1 000 €. */
export const AID_1000: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
    {
      amount: "1\u202f000,00",
      id: "01a29d56-1dbc-7071-a202-b75144d2562d",
      month: "2027-01",
      monthShown: "janv. 2027",
      name: "Aide exemple",
      note: null,
      source: "to_estimate",
      sourceShown: "À estimer",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "8\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
      {
        detail: "versée en janvier",
        label: "Aide exemple",
        value: "+\u00a01\u202f000\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "7\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "22\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "8\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
      {
        id: "01a29d56-1dbc-7071-a202-b75144d2562d",
        interestFree: false,
        of: "aid",
        subtitle: "versée en janvier, rien à rembourser",
        title: "Aide exemple",
        value: "1\u202f000\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** Then paid in June 2027. */
export const AID_IN_JUNE: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
    {
      amount: "1\u202f000,00",
      id: "01a29d56-1dbc-7071-a202-b75144d2562d",
      month: "2027-06",
      monthShown: "juin 2027",
      name: "Aide exemple",
      note: null,
      source: "to_estimate",
      sourceShown: "À estimer",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "8\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
      {
        detail: "versée en juin",
        label: "Aide exemple",
        value: "+\u00a01\u202f000\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "7\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "22\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "8\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
      {
        id: "01a29d56-1dbc-7071-a202-b75144d2562d",
        interestFree: false,
        of: "aid",
        subtitle: "versée en juin, rien à rembourser",
        title: "Aide exemple",
        value: "1\u202f000\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** Then deleted. */
export const AID_DELETED: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "8\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "7\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "22\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "8\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** Then brought back by its banner. */
export const AID_BACK: ShownFinancing = {
  aids: [
    {
      amount: "1\u202f500,00",
      id: "da000000-0000-4000-8000-000000000001",
      month: "2027-04",
      monthShown: "avr. 2027",
      name: "Aide à la création",
      note: "Aide régionale exemple",
      source: "estimated",
      sourceShown: "Estimé",
      subtitle: "Aide, rien à rembourser",
    },
    {
      amount: "1\u202f000,00",
      id: "01a29d56-1dbc-7071-a202-b75144d2562d",
      month: "2027-06",
      monthShown: "juin 2027",
      name: "Aide exemple",
      note: null,
      source: "to_estimate",
      sourceShown: "À estimer",
      subtitle: "Aide, rien à rembourser",
    },
  ],
  monthChoices: [
    {
      month: "2027-01",
      shown: "janv. 2027",
    },
    {
      month: "2027-02",
      shown: "févr. 2027",
    },
    {
      month: "2027-03",
      shown: "mars 2027",
    },
    {
      month: "2027-04",
      shown: "avr. 2027",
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
      shown: "juil. 2027",
    },
    {
      month: "2027-08",
      shown: "août 2027",
    },
    {
      month: "2027-09",
      shown: "sept. 2027",
    },
    {
      month: "2027-10",
      shown: "oct. 2027",
    },
    {
      month: "2027-11",
      shown: "nov. 2027",
    },
    {
      month: "2027-12",
      shown: "déc. 2027",
    },
    {
      month: "2028-01",
      shown: "janv. 2028",
    },
    {
      month: "2028-02",
      shown: "févr. 2028",
    },
    {
      month: "2028-03",
      shown: "mars 2028",
    },
    {
      month: "2028-04",
      shown: "avr. 2028",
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
      shown: "juil. 2028",
    },
    {
      month: "2028-08",
      shown: "août 2028",
    },
    {
      month: "2028-09",
      shown: "sept. 2028",
    },
    {
      month: "2028-10",
      shown: "oct. 2028",
    },
    {
      month: "2028-11",
      shown: "nov. 2028",
    },
    {
      month: "2028-12",
      shown: "déc. 2028",
    },
    {
      month: "2029-01",
      shown: "janv. 2029",
    },
    {
      month: "2029-02",
      shown: "févr. 2029",
    },
    {
      month: "2029-03",
      shown: "mars 2029",
    },
    {
      month: "2029-04",
      shown: "avr. 2029",
    },
    {
      month: "2029-05",
      shown: "mai 2029",
    },
    {
      month: "2029-06",
      shown: "juin 2029",
    },
    {
      month: "2029-07",
      shown: "juil. 2029",
    },
    {
      month: "2029-08",
      shown: "août 2029",
    },
    {
      month: "2029-09",
      shown: "sept. 2029",
    },
    {
      month: "2029-10",
      shown: "oct. 2029",
    },
    {
      month: "2029-11",
      shown: "nov. 2029",
    },
    {
      month: "2029-12",
      shown: "déc. 2029",
    },
  ],
  ownContribution: "8\u202f000,00",
  start: {
    aids: [
      {
        detail: "versée en avril",
        label: "Aide à la création",
        value: "+\u00a01\u202f500\u00a0€",
      },
      {
        detail: "versée en juin",
        label: "Aide exemple",
        value: "+\u00a01\u202f000\u00a0€",
      },
    ],
    left: {
      detail: null,
      label: "Reste sur le compte au départ",
      value: "7\u202f850\u00a0€",
    },
    leftBelowZero: false,
    lines: [
      {
        detail: null,
        label: "Apport et prêts",
        value: "22\u202f000\u00a0€",
      },
      {
        detail: "ceux retenus",
        label: "Investissements",
        value: "\u2212\u00a012\u202f500\u00a0€",
      },
      {
        detail: "dépôt de garantie, stock de départ, frais de création",
        label: "Démarrage",
        value: "\u2212\u00a01\u202f650\u00a0€",
      },
    ],
    title: "Au départ",
  },
  toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
  whatPays: {
    rows: [
      {
        id: null,
        interestFree: false,
        of: "own_contribution",
        subtitle: "le tien",
        title: "Apport",
        value: "8\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "loan",
        subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
        title: "Emprunt bancaire",
        value: "10\u202f000\u00a0€",
      },
      {
        id: "d9000000-0000-4000-8000-000000000002",
        interestFree: true,
        of: "loan",
        subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
        title: "Prêt d'honneur",
        value: "4\u202f000\u00a0€",
      },
      {
        id: "da000000-0000-4000-8000-000000000001",
        interestFree: false,
        of: "aid",
        subtitle: "versée en avril, rien à rembourser",
        title: "Aide à la création",
        value: "1\u202f500\u00a0€",
      },
      {
        id: "01a29d56-1dbc-7071-a202-b75144d2562d",
        interestFree: false,
        of: "aid",
        subtitle: "versée en juin, rien à rembourser",
        title: "Aide exemple",
        value: "1\u202f000\u00a0€",
      },
    ],
    subtitle: "apport, prêts et aides",
    title: "Ce qui le paie",
  },
};

/** "Crédit exemple" added, at 0 € and 0 % over 60 months. */
export const LOAN_ADDED: LoanWritten = {
  financing: {
    aids: [
      {
        amount: "1\u202f500,00",
        id: "da000000-0000-4000-8000-000000000001",
        month: "2027-04",
        monthShown: "avr. 2027",
        name: "Aide à la création",
        note: "Aide régionale exemple",
        source: "estimated",
        sourceShown: "Estimé",
        subtitle: "Aide, rien à rembourser",
      },
      {
        amount: "1\u202f000,00",
        id: "01a29d56-1dbc-7071-a202-b75144d2562d",
        month: "2027-06",
        monthShown: "juin 2027",
        name: "Aide exemple",
        note: null,
        source: "to_estimate",
        sourceShown: "À estimer",
        subtitle: "Aide, rien à rembourser",
      },
    ],
    monthChoices: [
      {
        month: "2027-01",
        shown: "janv. 2027",
      },
      {
        month: "2027-02",
        shown: "févr. 2027",
      },
      {
        month: "2027-03",
        shown: "mars 2027",
      },
      {
        month: "2027-04",
        shown: "avr. 2027",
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
        shown: "juil. 2027",
      },
      {
        month: "2027-08",
        shown: "août 2027",
      },
      {
        month: "2027-09",
        shown: "sept. 2027",
      },
      {
        month: "2027-10",
        shown: "oct. 2027",
      },
      {
        month: "2027-11",
        shown: "nov. 2027",
      },
      {
        month: "2027-12",
        shown: "déc. 2027",
      },
      {
        month: "2028-01",
        shown: "janv. 2028",
      },
      {
        month: "2028-02",
        shown: "févr. 2028",
      },
      {
        month: "2028-03",
        shown: "mars 2028",
      },
      {
        month: "2028-04",
        shown: "avr. 2028",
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
        shown: "juil. 2028",
      },
      {
        month: "2028-08",
        shown: "août 2028",
      },
      {
        month: "2028-09",
        shown: "sept. 2028",
      },
      {
        month: "2028-10",
        shown: "oct. 2028",
      },
      {
        month: "2028-11",
        shown: "nov. 2028",
      },
      {
        month: "2028-12",
        shown: "déc. 2028",
      },
      {
        month: "2029-01",
        shown: "janv. 2029",
      },
      {
        month: "2029-02",
        shown: "févr. 2029",
      },
      {
        month: "2029-03",
        shown: "mars 2029",
      },
      {
        month: "2029-04",
        shown: "avr. 2029",
      },
      {
        month: "2029-05",
        shown: "mai 2029",
      },
      {
        month: "2029-06",
        shown: "juin 2029",
      },
      {
        month: "2029-07",
        shown: "juil. 2029",
      },
      {
        month: "2029-08",
        shown: "août 2029",
      },
      {
        month: "2029-09",
        shown: "sept. 2029",
      },
      {
        month: "2029-10",
        shown: "oct. 2029",
      },
      {
        month: "2029-11",
        shown: "nov. 2029",
      },
      {
        month: "2029-12",
        shown: "déc. 2029",
      },
    ],
    ownContribution: "8\u202f000,00",
    start: {
      aids: [
        {
          detail: "versée en avril",
          label: "Aide à la création",
          value: "+\u00a01\u202f500\u00a0€",
        },
        {
          detail: "versée en juin",
          label: "Aide exemple",
          value: "+\u00a01\u202f000\u00a0€",
        },
      ],
      left: {
        detail: null,
        label: "Reste sur le compte au départ",
        value: "7\u202f850\u00a0€",
      },
      leftBelowZero: false,
      lines: [
        {
          detail: null,
          label: "Apport et prêts",
          value: "22\u202f000\u00a0€",
        },
        {
          detail: "ceux retenus",
          label: "Investissements",
          value: "\u2212\u00a012\u202f500\u00a0€",
        },
        {
          detail: "dépôt de garantie, stock de départ, frais de création",
          label: "Démarrage",
          value: "\u2212\u00a01\u202f650\u00a0€",
        },
      ],
      title: "Au départ",
    },
    toolbarSubtitle: "14\u202f150\u00a0€ de besoins au départ",
    whatPays: {
      rows: [
        {
          id: null,
          interestFree: false,
          of: "own_contribution",
          subtitle: "le tien",
          title: "Apport",
          value: "8\u202f000\u00a0€",
        },
        {
          id: "d9000000-0000-4000-8000-000000000001",
          interestFree: false,
          of: "loan",
          subtitle: "4\u00a0% sur 5 ans, 184\u00a0€ par mois",
          title: "Emprunt bancaire",
          value: "10\u202f000\u00a0€",
        },
        {
          id: "d9000000-0000-4000-8000-000000000002",
          interestFree: true,
          of: "loan",
          subtitle: "sans intérêt sur 4 ans, 83\u00a0€ par mois dès août 2027",
          title: "Prêt d'honneur",
          value: "4\u202f000\u00a0€",
        },
        {
          id: "01a29d56-1e1e-7095-a57a-043e0ec84869",
          interestFree: true,
          of: "loan",
          subtitle: "sans intérêt sur 5 ans, 0\u00a0€ par mois",
          title: "Crédit exemple",
          value: "0\u00a0€",
        },
        {
          id: "da000000-0000-4000-8000-000000000001",
          interestFree: false,
          of: "aid",
          subtitle: "versée en avril, rien à rembourser",
          title: "Aide à la création",
          value: "1\u202f500\u00a0€",
        },
        {
          id: "01a29d56-1dbc-7071-a202-b75144d2562d",
          interestFree: false,
          of: "aid",
          subtitle: "versée en juin, rien à rembourser",
          title: "Aide exemple",
          value: "1\u202f000\u00a0€",
        },
      ],
      subtitle: "apport, prêts et aides",
      title: "Ce qui le paie",
    },
  },
  loan: {
    amount: "0,00",
    deferral: 0,
    id: "01a29d56-1e1e-7095-a57a-043e0ec84869",
    interest: {
      detail: null,
      label: "Intérêts sur la durée",
      value: "0\u00a0€",
    },
    months: 60,
    name: "Crédit exemple",
    note: null,
    payment: {
      detail: null,
      label: "Par mois",
      value: "0,00\u00a0€",
    },
    source: "to_estimate",
    sourceShown: "À estimer",
    subtitle: "Prêt sans intérêt",
    yearlyRate: "0",
  },
};
