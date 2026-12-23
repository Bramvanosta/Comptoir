import type { Locator, Page } from "@playwright/test";
import type {
  JournalActors,
  RequestLine,
  RequestSection,
  ShownJournalChange,
  ShownJournalPage,
  ShownRequest,
  ShownRequests,
  ShownRequestToDecide,
  Sidebar,
} from "../api/bindings.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  failCommand,
} from "../testing/command-answers.ts";
import {
  anAssistantActor,
  aPersonActor,
  aShownChange,
  THIS_STATION,
} from "../testing/journal-change-builder.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional pastry shop of the example data: the requests of CPT-16.17, asked by
// "Assistant exemple" (the deletion of "Pâte sucrée (copie)", six prices of Grossiste exemple
// from 1 December, the recipe "Tarte amandine exemple" written whole with six components, and the
// merge of an article "Beurre doux" made for the test into Beurre doux 82 %), every word and
// figure of a request and of its inspector given as `read_request` writes them
// (`src-tauri/tests/requests_operations.rs` asserts the same texts on the core's side, the times
// aside, which are the mockups' here): the page writes none of them.
const NARROW = " ";
const ASSISTANT = anAssistantActor("Assistant exemple");
const THIS_PERSON = aPersonActor(THIS_STATION, "Ce poste");

const DELETION_ID = "00000000-0000-4000-8000-0000000d0001";
const PRICES_ID = "00000000-0000-4000-8000-0000000d0002";
const RECIPE_ID = "00000000-0000-4000-8000-0000000d0003";
const MERGE_ID = "00000000-0000-4000-8000-0000000d0004";
const DOSE_ID = "00000000-0000-4000-8000-0000000d0005";
const COPY_ID = "00000000-0000-4000-8000-0000000a0001";

const aRequest = (
  id: string,
  asks: ShownRequest["asks"],
  [verbShown, objectShown, detailShown]: readonly [string, string, string],
  time: string,
): ShownRequest => ({
  id,
  state: "waiting",
  asks,
  actor: ASSISTANT,
  verbShown,
  objectShown,
  detailShown,
  time,
  askedAt: `2026-12-02T${time}:00.000Z`,
});

const DELETION = aRequest(
  DELETION_ID,
  "deletion",
  [
    "demande de supprimer la recette",
    "Pâte sucrée (copie)",
    "1,2 kg par fournée, sur aucun canal. Demandé à 15:40.",
  ],
  "15:40",
);
const PRICES = aRequest(
  PRICES_ID,
  "supplierPrices",
  [
    "propose de changer 6 prix de",
    "Grossiste exemple",
    "Sucre semoule, oeufs entiers liquides, thé vert en vrac et 3 autres, à partir du 1er déc. Demandé à 15:52.",
  ],
  "15:52",
);
const RECIPE = aRequest(
  RECIPE_ID,
  "wholeRecipe",
  [
    "propose de créer la recette",
    "Tarte amandine exemple",
    "6 composants dont 2 nouveaux articles, 4 étapes. Demandé à 16:05.",
  ],
  "16:05",
);
const MERGE = aRequest(
  MERGE_ID,
  "merge",
  [
    "propose de fusionner",
    "Beurre doux",
    "dans Beurre doux 82 %, 1 recette repointée. Demandé à 16:20.",
  ],
  "16:20",
);

// The change of the dose of a fictional "Œufs exemple" asked by the assistant (decided by Bram on
// 2026-12-23): a request to validate, which shows what the sheet "Doser … en …" would.
const DOSE = aRequest(
  DOSE_ID,
  "dose",
  ["propose de doser", "Œufs exemple", "en pièces. Demandé à 16:30."],
  "16:30",
);

/** The requests waiting as the core lists them, the earliest asked first, and their counts. */
const waiting = (requests: readonly ShownRequest[], countShown: string): ShownRequests => ({
  countShown,
  waitingShown: String(requests.length),
  requests: [...requests],
});
const THREE = waiting([DELETION, PRICES, RECIPE], "3 demandes à valider");
const TWO = waiting([PRICES, RECIPE], "2 demandes à valider");

/** A line of a section as the core writes it. */
const line = (label: string, fields: Partial<Omit<RequestLine, "label">> = {}): RequestLine => ({
  label,
  detail: null,
  before: null,
  value: null,
  icon: null,
  warns: false,
  ...fields,
});
const section = (
  title: string,
  lines: readonly RequestLine[],
  fields: Partial<Omit<RequestSection, "title" | "lines">> = {},
): RequestSection => ({
  title,
  meta: null,
  lines: [...lines],
  figure: null,
  note: null,
  ...fields,
});

/** A request waiting as its inspector shows it, which can be accepted. */
const toDecide = (
  id: string,
  asks: ShownRequestToDecide["asks"],
  fields: Pick<
    ShownRequestToDecide,
    "icon" | "title" | "subtitle" | "sections" | "footnote" | "acceptShown"
  > &
    Partial<ShownRequestToDecide>,
): ShownRequestToDecide => ({
  id,
  state: "waiting",
  asks,
  actor: ASSISTANT,
  tags: [],
  notAccepted: null,
  opens: null,
  ...fields,
});

const DELETION_READ = toDecide(DELETION_ID, "deletion", {
  icon: "pot-pate",
  title: "Pâte sucrée (copie)",
  subtitle: "Suppression demandée par Assistant exemple à 15:40",
  sections: [
    section("Ce qui part avec elle", [
      line("Composants", { value: "4" }),
      line("Étapes", { value: "2" }),
      line("Prix sur les canaux", { value: "aucun" }),
      line("Sert dans", { value: "aucune recette" }),
    ]),
  ],
  footnote: "Validée, la suppression s'annule ici.",
  acceptShown: "Supprimer",
});

const price = (
  label: string,
  icon: string,
  detail: string,
  before: string,
  value: string,
): RequestLine => line(label, { icon, detail, before, value });
const PRICES_READ = toDecide(PRICES_ID, "supplierPrices", {
  icon: null,
  title: "6 prix de Grossiste exemple",
  subtitle: "Proposés par Assistant exemple à 15:52, à partir du 1er déc.",
  sections: [
    section(
      "Les prix",
      [
        price("Sucre semoule", "sucre", "sac de 10 kg", "1,35 € / kg", "1,41 € / kg"),
        price("Oeufs entiers liquides", "egg", "bidon de 2 kg", "4,60 € / kg", "11,70 € / kg"),
        price("Thé vert en vrac", "the", "sachet de 1 kg", "38,00 € / kg", "31,00 € / kg"),
        price(
          "Limonade 33 cl",
          "limonade",
          "pack de 24 pièces",
          "1,10 € / pièce",
          "0,79 € / pièce",
        ),
        price("Café en grains", "coffee", "sachet de 1 kg", "25,00 € / kg", "27,50 € / kg"),
        price("Thé matcha", "the", "boîte de 100 g", "130,00 € / kg", "420,00 € / kg"),
      ],
      { meta: "6" },
    ),
    section(
      "Ce que ça change",
      [
        line("Matcha latte", {
          detail: "la plus touchée, par pièce",
          before: "1,60 €",
          value: "2,47 €",
        }),
      ],
      { meta: "14 recettes" },
    ),
  ],
  footnote: "Se valide ou se refuse en entier.",
  acceptShown: "Valider les 6 prix",
});

const component = (label: string, icon: string, detail: string, value: string, warns = false) =>
  line(label, { icon, detail, value, warns });
const RECIPE_READ = toDecide(RECIPE_ID, "wholeRecipe", {
  icon: "tarte",
  title: "Tarte amandine exemple",
  subtitle: "Proposée par Assistant exemple à 16:05",
  tags: ["Tartes et flans", "8 parts"],
  sections: [
    section(
      "Composants",
      [
        component("Pâte sucrée", "pot-pate", "Recette, base", "250 g"),
        component("Beurre doux 82 %", "beurre", "Ingrédient", "100 g"),
        component("Sucre semoule", "sucre", "Ingrédient", "80 g"),
        component("Oeufs entiers liquides", "egg", "Ingrédient", "100 g"),
        component("Poire au sirop", "poire", "Nouvel article, sans offre", "300 g", true),
        component("Amandes effilées", "amande", "Nouvel article, sans offre", "30 g", true),
      ],
      { meta: "6, dont 2 nouveaux articles" },
    ),
    section(
      "Étapes",
      [
        line("1. Foncer le cercle."),
        line("2. Monter la crème d'amande."),
        line("3. Garnir et disposer les poires."),
        line("4. Cuire à 170 °C."),
      ],
      { meta: "4, avec 25 min de travail et 35 min de Four exemple" },
    ),
    section("Coût de revient", [], {
      meta: "incomplet",
      figure: { value: "au moins 2,09 €", unit: "par pièce" },
      note: "Poire au sirop et amandes effilées n'ont pas de prix.",
    }),
  ],
  footnote: "Se valide ou se refuse en entier.",
  acceptShown: "Créer la recette",
});

const MERGE_READ = toDecide(MERGE_ID, "merge", {
  icon: "beurre",
  title: "Beurre doux",
  subtitle: "Fusion demandée par Assistant exemple à 16:20",
  sections: [
    section("Ce que la fusion change", [
      line("Devient", { value: "Beurre doux 82 %" }),
      line("Recettes repointées", { detail: "Sablé exemple", value: "1" }),
      line("Offres reprises", { value: "aucune" }),
      line("Offre retenue", { detail: "celle de Beurre doux 82 %", value: "Laiterie exemple" }),
    ]),
    section("Coût", [
      line("Sablé exemple", {
        detail: "par pièce",
        before: "au moins 0,00 €",
        value: "au moins 0,09 €",
      }),
    ]),
  ],
  footnote: "Validée, la fusion s'annule ici.",
  acceptShown: "Fusionner",
});

const DOSE_READ = toDecide(DOSE_ID, "dose", {
  icon: "egg",
  title: "Œufs exemple",
  subtitle: "Dosage en pièces demandé par Assistant exemple à 16:30",
  sections: [
    section("Poids", [
      line("Poids d'une pièce", {
        detail: "Ce que l'article tient déjà. Il convertit ce qui reste en grammes.",
        value: "60 g",
      }),
    ]),
    section(
      "Offres",
      [
        line("Grossiste exemple", {
          detail: "Carton de 3 kg à 16,80 €, soit 50 pièces",
          value: "se convertit",
        }),
      ],
      { meta: "1" },
    ),
    section(
      "Recettes",
      [line("Flan exemple", { detail: "120 g, soit 2 pièces", value: "se convertit" })],
      { meta: "1" },
    ),
    section(
      "Ce que ça change",
      [line("Prix de l'offre retenue", { before: "5,60 € / kg", value: "0,34 € / pièce" })],
      { note: `Aucun coût ne change${NARROW}: chaque quantité garde son poids.` },
    ),
  ],
  footnote: "Validée, le changement de dosage s'annule ici.",
  acceptShown: "Doser en pièces",
});

// The deletion once refused by this station, as `read_request` answers it.
const DELETION_REFUSED: ShownRequestToDecide = {
  ...DELETION_READ,
  state: "refused",
  subtitle: "Suppression refusée par ce poste à 15:44",
  sections: [
    section("La demande", [
      line("Demandée par", { detail: "à 15:40", value: "Assistant exemple" }),
      line("Refusée par", { detail: "à 15:44", value: "Ce poste" }),
      line("Ce qui a changé", { value: "rien" }),
    ]),
  ],
  footnote: null,
  acceptShown: null,
  opens: { label: "Ouvrir la recette", kind: "recipe", id: COPY_ID },
};

const change = (number: number) =>
  aShownChange().withId(`00000000-0000-4000-8000-00000000e${String(number).padStart(3, "0")}`);

// The changes of the day of the mockups, said as the core says them (G-16.16-1, G-16.16-3).
const OF_THE_DAY = [
  change(1)
    .by(ASSISTANT)
    .at("14:20")
    .saying("purchasePrice", "created", { article: "Farine T55", supplier: "Minoterie exemple" })
    .withDetail(`Minoterie exemple${NARROW}: 0,98 €, à partir du 1er déc. 2026.`)
    .build(),
  change(2)
    .by(ASSISTANT)
    .at("14:12")
    .saying("purchasePrice", "created", {
      article: "Beurre doux 82 %",
      supplier: "Laiterie exemple",
    })
    .withDetail(`Laiterie exemple${NARROW}: 9,40 €, à partir du 2 déc. 2026.`)
    .build(),
  change(3)
    .by(ASSISTANT)
    .at("14:10")
    .saying("recipe", "created", { name: "Financier noisette" })
    .withDetail(`Rendement${NARROW}: 24 financiers. 8 composants, 5 étapes.`)
    .build(),
  change(4)
    .by(THIS_PERSON)
    .at("11:32")
    .saying("component", "changed", {
      recipe: "Tartelette citron meringuée",
      component: "Crème citron",
    })
    .withDetail(`Crème citron${NARROW}: 550 g devient 600 g.`)
    .build(),
];
// The refusal of the deletion, the first change of the day once it is decided, which names its
// request.
const REFUSAL: ShownJournalChange = {
  ...change(5)
    .by(THIS_PERSON)
    .at("15:44")
    .saying("request", "changed", { name: "Pâte sucrée (copie)" })
    .withDetail("Demandé par Assistant exemple à 15:40. Rien n'a changé.")
    .build(),
  verbShown: "a refusé de supprimer",
  request: DELETION_ID,
};

const today = (changes: readonly ShownJournalChange[]): ShownJournalPage => ({
  days: [{ headingShown: "Aujourd'hui", continued: false, changes: [...changes] }],
  next: null,
  addedShown: null,
});

const ACTORS: JournalActors = {
  actors: [
    { actor: ASSISTANT, countShown: "3", hue: "blue" },
    { actor: THIS_PERSON, countShown: "1", hue: "slate" },
  ],
  countShown: "4",
};

const sidebarSaying = (requestsShown: string): Sidebar => ({
  venueName: "Pâtisserie exemple",
  recipes: { toLookAtShown: "0", categories: [] },
  purchasing: { articlesShown: "17", suppliersShown: "4", invoicesShown: "0" },
  profitability: { channelsShown: "2", appliancesShown: "2" },
  activity: { requestsShown },
  forecast: null,
});

const answerTheRequests = (page: Page, answer: ShownRequests) =>
  answerCommand(page, { command: "listRequests", arguments: [{}], answer });
const answerTheChanges = (page: Page, answer: ShownJournalPage) =>
  answerCommand(page, { command: "listChanges", arguments: [{}], answer });
const answerTheSidebar = (page: Page, requestsShown: string) =>
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarSaying(requestsShown),
  });
const answerTheRequest = (page: Page, answer: ShownRequestToDecide) =>
  answerCommand(page, { command: "readRequest", arguments: [answer.id], answer });

/** Activité with the requests and the changes given. */
async function openWith(
  page: Page,
  state: string,
  requests: ShownRequests,
  changes: readonly ShownJournalChange[],
): Promise<void> {
  answerCommand(page, { command: "listActors", arguments: [], answer: ACTORS });
  answerTheRequests(page, requests);
  answerTheChanges(page, today(changes));
  answerTheSidebar(page, requests.waitingShown);
  await openScreen(page, { screen: Screen.Activity, state });
}

const toValidate = (page: Page) => page.getByRole("list", { name: "À valider", exact: true });
const rowSaying = (page: Page, text: string) =>
  toValidate(page).getByRole("listitem").filter({ hasText: text });
const dayLines = (page: Page) =>
  page.getByRole("list", { name: "Aujourd'hui", exact: true }).getByRole("listitem");
const inspector = (page: Page) => page.getByRole("region", { name: "Inspecteur de la demande" });

/** Opens a request by the sentence of its row. */
async function select(page: Page, sentence: string): Promise<void> {
  await toValidate(page).getByRole("button", { name: sentence }).click();
}

/** The headings of the sections of the inspector, each its title then its meta. */
const headings = (page: Page) =>
  inspector(page)
    .getByRole("heading", { level: 3 })
    .evaluateAll((all) =>
      all.map((heading) =>
        [...heading.childNodes].map((part) => part.textContent?.trim() ?? "").filter(Boolean),
      ),
    );

/** The lines of a section, each its label, its detail, its value before and its value. */
const linesOf = (section: Locator) =>
  section
    .locator(".ui-line")
    .evaluateAll((all) =>
      all.map((one) =>
        [
          one.querySelector(".ui-line-label")?.firstChild?.textContent,
          one.querySelector(".ui-line-label small")?.textContent,
          one.querySelector(".ui-line-before")?.textContent,
          one.querySelector(".ui-line-value")?.textContent,
        ].map((part) => part ?? null),
      ),
    );
const sectionTitled = (page: Page, title: string) =>
  inspector(page).getByRole("region", { name: title, exact: false });
/** The buttons that end the inspector. */
const answers = (page: Page) => inspector(page).locator(".request-inspector-actions button");

test("CPT-16.21 AC1: the deletion of Pâte sucrée (copie) selected, the inspector reads Ce qui part avec elle, 4 components, 2 steps and aucune recette, Validée, la suppression s'annule ici., Refuser and Supprimer", async ({
  page,
}) => {
  await openWith(page, "request-deletion", THREE, OF_THE_DAY);
  answerTheRequest(page, DELETION_READ);
  // No request selected: no inspector.
  await expect(inspector(page)).toHaveCount(0);

  await select(page, "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Pâte sucrée (copie)",
  );
  await expect(inspector(page)).toContainText("Suppression demandée par Assistant exemple à 15:40");
  expect(await headings(page)).toEqual([["Ce qui part avec elle"]]);
  expect(await linesOf(sectionTitled(page, "Ce qui part avec elle"))).toEqual([
    ["Composants", null, null, "4"],
    ["Étapes", null, null, "2"],
    ["Prix sur les canaux", null, null, "aucun"],
    ["Sert dans", null, null, "aucune recette"],
  ]);
  await expect(inspector(page)).toContainText("Validée, la suppression s'annule ici.");
  await expect(answers(page)).toHaveText(["Refuser", "Supprimer"]);
  // The row of the request is the one selected.
  await expect(
    toValidate(page).getByRole("button", {
      name: "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)",
    }),
  ).toHaveAttribute("aria-current", "true");
  await keepScreen(page);
});

test("CPT-16.21 AC2: the six prices of Grossiste exemple selected, the inspector lists each price before and after, Ce que ça change, Se valide ou se refuse en entier. and Valider les 6 prix", async ({
  page,
}) => {
  await openWith(page, "request-bulk", THREE, OF_THE_DAY);
  answerTheRequest(page, PRICES_READ);

  await select(page, "Assistant exemple propose de changer 6 prix de Grossiste exemple");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "6 prix de Grossiste exemple",
  );
  await expect(inspector(page)).toContainText(
    "Proposés par Assistant exemple à 15:52, à partir du 1er déc.",
  );
  expect(await headings(page)).toEqual([
    ["Les prix", "6"],
    ["Ce que ça change", "14 recettes"],
  ]);
  expect(await linesOf(sectionTitled(page, "Les prix"))).toEqual([
    ["Sucre semoule", "sac de 10 kg", "1,35 € / kg", "1,41 € / kg"],
    ["Oeufs entiers liquides", "bidon de 2 kg", "4,60 € / kg", "11,70 € / kg"],
    ["Thé vert en vrac", "sachet de 1 kg", "38,00 € / kg", "31,00 € / kg"],
    ["Limonade 33 cl", "pack de 24 pièces", "1,10 € / pièce", "0,79 € / pièce"],
    ["Café en grains", "sachet de 1 kg", "25,00 € / kg", "27,50 € / kg"],
    ["Thé matcha", "boîte de 100 g", "130,00 € / kg", "420,00 € / kg"],
  ]);
  expect(await linesOf(sectionTitled(page, "Ce que ça change"))).toEqual([
    ["Matcha latte", "la plus touchée, par pièce", "1,60 €", "2,47 €"],
  ]);
  await expect(inspector(page)).toContainText("Se valide ou se refuse en entier.");
  await expect(answers(page)).toHaveText(["Refuser", "Valider les 6 prix"]);
  await keepScreen(page);
});

test("CPT-16.21 AC3: Tarte amandine exemple selected, the inspector lists its 6 components, its two new articles Nouvel article, sans offre, its 4 steps, its cost incomplet and Créer la recette", async ({
  page,
}) => {
  await openWith(page, "request-recipe", THREE, OF_THE_DAY);
  answerTheRequest(page, RECIPE_READ);

  await select(page, "Assistant exemple propose de créer la recette Tarte amandine exemple");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Tarte amandine exemple",
  );
  await expect(inspector(page)).toContainText("Proposée par Assistant exemple à 16:05");
  await expect(inspector(page).locator(".ui-tag")).toHaveText(["Tartes et flans", "8 parts"]);
  expect(await headings(page)).toEqual([
    ["Composants", "6, dont 2 nouveaux articles"],
    ["Étapes", "4, avec 25 min de travail et 35 min de Four exemple"],
    ["Coût de revient", "incomplet"],
  ]);
  const components = inspector(page)
    .getByRole("list", { name: "Composants" })
    .getByRole("listitem");
  await expect(components).toHaveCount(6);
  await expect(components.filter({ hasText: "Nouvel article, sans offre" })).toHaveText([
    "Poire au siropNouvel article, sans offre300 g",
    "Amandes effiléesNouvel article, sans offre30 g",
  ]);
  expect(await linesOf(sectionTitled(page, "Étapes"))).toEqual([
    ["1. Foncer le cercle.", null, null, null],
    ["2. Monter la crème d'amande.", null, null, null],
    ["3. Garnir et disposer les poires.", null, null, null],
    ["4. Cuire à 170 °C.", null, null, null],
  ]);
  await expect(sectionTitled(page, "Coût de revient").locator(".ui-figure")).toHaveText(
    "au moins 2,09 € par pièce",
  );
  await expect(sectionTitled(page, "Coût de revient")).toContainText(
    "Poire au sirop et amandes effilées n'ont pas de prix.",
  );
  await expect(answers(page)).toHaveText(["Refuser", "Créer la recette"]);
  await keepScreen(page);
});

test("CPT-16.21 AC4: the deletion refused, selected in the day's list, the inspector reads La demande, Demandée par Assistant exemple, Refusée par Ce poste, Ce qui a changé rien, and opens the recipe", async ({
  page,
}) => {
  await openWith(page, "request-refused", TWO, [REFUSAL, ...OF_THE_DAY]);
  answerTheRequest(page, DELETION_REFUSED);

  await dayLines(page).first().getByRole("button").click();

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "Pâte sucrée (copie)",
  );
  await expect(inspector(page)).toContainText("Suppression refusée par ce poste à 15:44");
  expect(await headings(page)).toEqual([["La demande"]]);
  expect(await linesOf(sectionTitled(page, "La demande"))).toEqual([
    ["Demandée par", "à 15:40", null, "Assistant exemple"],
    ["Refusée par", "à 15:44", null, "Ce poste"],
    ["Ce qui a changé", null, null, "rien"],
  ]);
  await expect(answers(page)).toHaveText(["Ouvrir la recette"]);
  await expect(dayLines(page).first().getByRole("button")).toHaveAttribute("aria-current", "true");
  // The other lines of the day open their change (CPT-16.13), none of them selected.
  await expect(dayLines(page).nth(1).getByRole("button")).not.toHaveAttribute(
    "aria-current",
    "true",
  );
  await keepScreen(page);
});

test("CPT-16.21 AC5: the merge of Beurre doux into Beurre doux 82 % selected, the inspector reads Fusion demandée par Assistant exemple, Ce que la fusion change, Coût before and after, Validée, la fusion s'annule ici., Refuser and Fusionner", async ({
  page,
}) => {
  await openWith(page, "request-merge", waiting([MERGE], "1 demande à valider"), OF_THE_DAY);
  answerTheRequest(page, MERGE_READ);

  await select(page, "Assistant exemple propose de fusionner Beurre doux");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText("Beurre doux");
  await expect(inspector(page)).toContainText("Fusion demandée par Assistant exemple à 16:20");
  expect(await headings(page)).toEqual([["Ce que la fusion change"], ["Coût"]]);
  expect(await linesOf(sectionTitled(page, "Ce que la fusion change"))).toEqual([
    ["Devient", null, null, "Beurre doux 82 %"],
    ["Recettes repointées", "Sablé exemple", null, "1"],
    ["Offres reprises", null, null, "aucune"],
    ["Offre retenue", "celle de Beurre doux 82 %", null, "Laiterie exemple"],
  ]);
  expect(await linesOf(sectionTitled(page, "Coût"))).toEqual([
    ["Sablé exemple", "par pièce", "au moins 0,00 €", "au moins 0,09 €"],
  ]);
  await expect(inspector(page)).toContainText("Validée, la fusion s'annule ici.");
  await expect(answers(page)).toHaveText(["Refuser", "Fusionner"]);
  await keepScreen(page);
});

test("CPT-6 (2026-12-23): the change of the dose of Œufs exemple asked by the assistant selected, the inspector reads Dosage en pièces demandé par Assistant exemple, the weight, the offers, the recipes and Ce que ça change of the sheet, Validée, le changement de dosage s'annule ici., Refuser and Doser en pièces", async ({
  page,
}) => {
  await openWith(page, "request-dose", waiting([DOSE], "1 demande à valider"), OF_THE_DAY);
  answerTheRequest(page, DOSE_READ);

  await select(page, "Assistant exemple propose de doser Œufs exemple");

  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText("Œufs exemple");
  await expect(inspector(page)).toContainText(
    "Dosage en pièces demandé par Assistant exemple à 16:30",
  );
  expect(await headings(page)).toEqual([
    ["Poids"],
    ["Offres", "1"],
    ["Recettes", "1"],
    ["Ce que ça change"],
  ]);
  expect(await linesOf(sectionTitled(page, "Poids"))).toEqual([
    [
      "Poids d'une pièce",
      "Ce que l'article tient déjà. Il convertit ce qui reste en grammes.",
      null,
      "60 g",
    ],
  ]);
  expect(await linesOf(sectionTitled(page, "Offres"))).toEqual([
    ["Grossiste exemple", "Carton de 3 kg à 16,80 €, soit 50 pièces", null, "se convertit"],
  ]);
  expect(await linesOf(sectionTitled(page, "Ce que ça change"))).toEqual([
    ["Prix de l'offre retenue", null, "5,60 € / kg", "0,34 € / pièce"],
  ]);
  await expect(sectionTitled(page, "Ce que ça change")).toContainText(
    `Aucun coût ne change${NARROW}: chaque quantité garde son poids.`,
  );
  await expect(inspector(page)).toContainText("Validée, le changement de dosage s'annule ici.");
  await expect(answers(page)).toHaveText(["Refuser", "Doser en pièces"]);
  await keepScreen(page);
});

test("CPT-16.21: Refuser in the inspector refuses the request, which leaves À valider; the inspector then shows it refused, its line of the day selected and focused", async ({
  page,
}) => {
  await openWith(page, "request-refused-from-the-inspector", THREE, OF_THE_DAY);
  answerTheRequest(page, DELETION_READ);
  await select(page, "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)");
  await expect(answers(page)).toHaveText(["Refuser", "Supprimer"]);
  const refused = answerCommandOnceReleased(page, {
    command: "refuseRequest",
    arguments: [DELETION_ID],
    answer: { write: REFUSAL.write },
  });

  await answers(page).first().click();
  await expect.poll(() => refused.received.length).toBe(1);
  await expect(inspector(page).getByRole("button", { name: "Refus en cours" })).toBeVisible();
  // What the core answers once the request is refused.
  answerTheRequests(page, TWO);
  answerTheChanges(page, today([REFUSAL, ...OF_THE_DAY]));
  answerTheSidebar(page, "2");
  answerTheRequest(page, DELETION_REFUSED);
  refused.release();

  await expect(rowSaying(page, "Pâte sucrée (copie)")).toHaveCount(0);
  await expect(inspector(page)).toContainText("Suppression refusée par ce poste à 15:44");
  await expect(dayLines(page).first().getByRole("button")).toHaveAttribute("aria-current", "true");
  await expect(dayLines(page).first()).toBeFocused();
  expect(refused.received).toHaveLength(1);
});

// The acceptance of the deletion, the first change of the day once it is decided: the line of the
// recipe deleted.
const ACCEPTANCE = change(6)
  .by(THIS_PERSON)
  .at("15:45")
  .saying("recipe", "deleted", { name: "Pâte sucrée (copie)" })
  .withDetail("Demandé par Assistant exemple à 15:40.")
  .build();

test("CPT-16.21: Supprimer in the inspector accepts the request, the inspector closes, and the focus goes to the line of the acceptance", async ({
  page,
}) => {
  await openWith(page, "request-accepted-from-the-inspector", THREE, OF_THE_DAY);
  answerTheRequest(page, DELETION_READ);
  await select(page, "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)");
  const accepted = answerCommand(page, {
    command: "acceptRequest",
    arguments: [DELETION_ID],
    answer: { write: ACCEPTANCE.write },
  });
  answerTheRequests(page, TWO);
  answerTheChanges(page, today([ACCEPTANCE, ...OF_THE_DAY]));
  answerTheSidebar(page, "2");

  await answers(page).getByText("Supprimer").click();

  await expect.poll(() => accepted.length).toBe(1);
  await expect(inspector(page)).toHaveCount(0);
  await expect(rowSaying(page, "Pâte sucrée (copie)")).toHaveCount(0);
  await expect(dayLines(page).first()).toContainText("Pâte sucrée (copie)");
  await expect(dayLines(page).first()).toBeFocused();
});

test("CPT-16.21: one answer at a time, from a row or from the inspector: a row's answer under way disables the inspector's, and the reverse", async ({
  page,
}) => {
  await openWith(page, "request-one-answer-at-a-time", THREE, OF_THE_DAY);
  answerTheRequest(page, DELETION_READ);
  await select(page, "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)");
  const prices = rowSaying(page, "Grossiste exemple");
  const fromTheRow = answerCommandOnceReleased(page, {
    command: "refuseRequest",
    arguments: [PRICES_ID],
    answer: { write: "00000000-0000-4000-8000-00000000e007" },
  });

  await prices.getByRole("button", { name: "Refuser" }).click();

  await expect.poll(() => fromTheRow.received.length).toBe(1);
  await expect(answers(page).getByText("Refuser")).toBeDisabled();
  await expect(answers(page).getByText("Supprimer")).toBeDisabled();
  answerTheRequests(page, waiting([DELETION, RECIPE], "2 demandes à valider"));
  answerTheChanges(page, today(OF_THE_DAY));
  answerTheSidebar(page, "2");
  answerTheRequest(page, DELETION_READ);
  fromTheRow.release();
  await expect(prices).toHaveCount(0);
  await expect(answers(page).getByText("Supprimer")).toBeEnabled();

  const fromTheInspector = answerCommandOnceReleased(page, {
    command: "refuseRequest",
    arguments: [DELETION_ID],
    answer: { write: REFUSAL.write },
  });
  await answers(page).getByText("Refuser").click();

  await expect.poll(() => fromTheInspector.received.length).toBe(1);
  const recipe = rowSaying(page, "Tarte amandine exemple");
  await expect(recipe.getByRole("button", { name: "Refuser" })).toBeDisabled();
  await expect(recipe.getByRole("button", { name: "Valider" })).toBeDisabled();
  answerTheRequests(page, waiting([RECIPE], "1 demande à valider"));
  answerTheChanges(page, today([REFUSAL, ...OF_THE_DAY]));
  answerTheSidebar(page, "1");
  answerTheRequest(page, DELETION_REFUSED);
  fromTheInspector.release();
  await expect(recipe.getByRole("button", { name: "Valider" })).toBeEnabled();
});

test("CPT-16.21: an answer that settles leaves the focus on another request the person opened meanwhile", async ({
  page,
}) => {
  await openWith(page, "request-opened-meanwhile", THREE, OF_THE_DAY);
  const refused = answerCommandOnceReleased(page, {
    command: "refuseRequest",
    arguments: [DELETION_ID],
    answer: { write: REFUSAL.write },
  });
  await rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Refuser" }).click();
  await expect.poll(() => refused.received.length).toBe(1);
  answerTheRequest(page, PRICES_READ);
  const prices = toValidate(page).getByRole("button", {
    name: "Assistant exemple propose de changer 6 prix de Grossiste exemple",
  });
  await prices.click();
  await expect(prices).toBeFocused();
  answerTheRequests(page, TWO);
  answerTheChanges(page, today([REFUSAL, ...OF_THE_DAY]));
  answerTheSidebar(page, "2");

  refused.release();

  await expect(rowSaying(page, "Pâte sucrée (copie)")).toHaveCount(0);
  await expect(dayLines(page).first()).toContainText("Pâte sucrée (copie)");
  await expect(prices).toBeFocused();
  await expect(inspector(page).getByRole("heading", { level: 2 })).toHaveText(
    "6 prix de Grossiste exemple",
  );
});

test("CPT-16.21: a refusal of the core is said in the inspector, never on the row, and the request stays", async ({
  page,
}) => {
  await openWith(page, "request-refused-by-the-core", THREE, OF_THE_DAY);
  answerTheRequest(page, DELETION_READ);
  await select(page, "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)");
  const sold =
    "Cette recette ne peut pas être supprimée tant qu'elle est vendue sur « Commande ». La demande ne peut plus qu'être refusée.";
  failCommand(page, {
    command: "acceptRequest",
    arguments: [DELETION_ID],
    refusal: {
      kind: "operation_refused",
      message: 'the recipe "Pâte sucrée (copie)" cannot be deleted: it is sold on "Commande".',
      data: {
        said: sold,
        refused: {
          kind: "recipe_sold",
          message: 'the recipe "Pâte sucrée (copie)" cannot be deleted: it is sold on "Commande".',
          data: {
            channels: [{ id: "00000000-0000-4000-8000-0000000c0001", name: "Commande" }],
            channelsShown: "« Commande »",
          },
        },
      },
    },
  });
  // Answered, the request is read again: it can now only be refused.
  answerTheRequest(page, {
    ...DELETION_READ,
    acceptShown: null,
    notAccepted: {
      said: "Cette recette ne peut pas être supprimée tant qu'elle est vendue sur « Commande ». La demande ne peut plus qu'être refusée.",
      refused: {
        kind: "recipe_sold",
        message: 'the recipe "Pâte sucrée (copie)" cannot be deleted: it is sold on "Commande".',
        data: {
          channels: [{ id: "00000000-0000-4000-8000-0000000c0001", name: "Commande" }],
          channelsShown: "« Commande »",
        },
      },
    },
  });

  await answers(page).getByText("Supprimer").click();

  await expect(inspector(page).getByRole("alert")).toHaveText(sold);
  await expect(rowSaying(page, "Pâte sucrée (copie)").getByRole("alert")).toHaveCount(0);
  // A request that can only be refused offers "Refuser" alone.
  await expect(answers(page)).toHaveText(["Refuser"]);
  // Its button gone, the acceptance leaves the focus to "Refuser", the answer that remains.
  await expect(answers(page).getByText("Refuser")).toBeFocused();
  await expect(toValidate(page).getByRole("listitem")).toHaveCount(3);
});
