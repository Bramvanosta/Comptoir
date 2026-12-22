import type { Page } from "@playwright/test";
import type {
  JournalActors,
  JournalQuery,
  ShownJournalChange,
  ShownJournalPage,
  ShownRequest,
  ShownRequests,
  Sidebar,
} from "../api/bindings.ts";
import { MenuItem } from "../shell/menu-items.ts";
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
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional pastry shop of the example data: the three requests of CPT-16.11,
// asked by "Assistant exemple" (the deletion of "Pâte sucrée (copie)", six prices of Grossiste
// exemple from 1 December and the recipe "Tarte amandine exemple" written whole), every word and
// figure of a request, a change, a count and a refusal given as the core writes them
// (`src-tauri/tests/requests_operations.rs` asserts the same texts on the core's side, the times
// of the asking aside, which are the mockup's here): the page writes none of them.
const NARROW = " ";
// The two answers of a row, its sentence aside, a button that opens its inspector (CPT-16.21).
const ANSWER = /^(Refuser|Valider)$/;
const ASSISTANT = anAssistantActor("Assistant exemple");
const THIS_PERSON = aPersonActor(THIS_STATION, "Ce poste");

const DELETION_ID = "00000000-0000-4000-8000-0000000d0001";
const PRICES_ID = "00000000-0000-4000-8000-0000000d0002";
const RECIPE_ID = "00000000-0000-4000-8000-0000000d0003";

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
    "4 composants dont 2 nouveaux articles, 3 étapes. Demandé à 16:05.",
  ],
  "16:05",
);

/** The requests waiting as the core lists them, the earliest asked first, and their counts. */
const waiting = (requests: readonly ShownRequest[], countShown: string): ShownRequests => ({
  countShown,
  waitingShown: String(requests.length),
  requests: [...requests],
});
const THREE = waiting([DELETION, PRICES, RECIPE], "3 demandes à valider");
const TWO = waiting([PRICES, RECIPE], "2 demandes à valider");

const change = (number: number) =>
  aShownChange().withId(`00000000-0000-4000-8000-00000000e${String(number).padStart(3, "0")}`);

// The changes of the day of the mockup `Activite-demandes`, said as the core says them since
// CPT-16.16 (G-16.16-1, G-16.16-3): a single price is applied at once and sits in the journal
// (Q-209).
const FLOUR_PRICE = change(1)
  .by(ASSISTANT)
  .at("14:20")
  .saying("purchasePrice", "created", { article: "Farine T55", supplier: "Minoterie exemple" })
  .withDetail(`Minoterie exemple${NARROW}: 0,98\u00a0€, à partir du 1er déc. 2026.`)
  .build();
const BUTTER_PRICE = change(2)
  .by(ASSISTANT)
  .at("14:12")
  .saying("purchasePrice", "created", { article: "Beurre doux 82 %", supplier: "Laiterie exemple" })
  .withDetail(`Laiterie exemple${NARROW}: 9,40\u00a0€, à partir du 2 déc. 2026.`)
  .build();
const RECIPE_CREATED = change(3)
  .by(ASSISTANT)
  .at("14:10")
  .saying("recipe", "created", { name: "Financier noisette" })
  .withDetail(`Rendement${NARROW}: 24 financiers. 8 composants, 5 étapes.`)
  .build();
const COMPONENT_CHANGED = change(4)
  .by(THIS_PERSON)
  .at("11:32")
  .saying("component", "changed", {
    recipe: "Tartelette citron meringuée",
    component: "Crème citron",
  })
  .withDetail(`Crème citron${NARROW}: 550 g devient 600 g.`)
  .build();
// The refusal of the deletion, the first change of the day once it is decided.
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
const OF_THE_DAY = [FLOUR_PRICE, BUTTER_PRICE, RECIPE_CREATED, COMPONENT_CHANGED];

const ACTORS: JournalActors = {
  actors: [
    { actor: ASSISTANT, countShown: "3", hue: "blue" },
    { actor: THIS_PERSON, countShown: "1", hue: "slate" },
  ],
  countShown: "4",
};

/** The sidebar, the pill of Activité saying the requests waiting as the core writes it. */
const sidebarSaying = (requestsShown: string): Sidebar => ({
  venueName: "Pâtisserie exemple",
  recipes: { toLookAtShown: "0", categories: [] },
  purchasing: { articlesShown: "17", suppliersShown: "4", invoicesShown: "0" },
  profitability: { channelsShown: "2", appliancesShown: "2" },
  activity: { requestsShown },
  forecast: null,
});

const answerTheSidebar = (page: Page, requestsShown: string) =>
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarSaying(requestsShown),
  });
const answerTheRequests = (page: Page, answer: ShownRequests) =>
  answerCommand(page, { command: "listRequests", arguments: [{}], answer });
const answerTheChanges = (page: Page, query: JournalQuery, answer: ShownJournalPage) =>
  answerCommand(page, { command: "listChanges", arguments: [query], answer });

async function openWithThreeRequests(page: Page, state: string): Promise<void> {
  answerCommand(page, { command: "listActors", arguments: [], answer: ACTORS });
  answerTheRequests(page, THREE);
  answerTheChanges(page, {}, today(OF_THE_DAY));
  answerTheSidebar(page, "3");
  await openScreen(page, { screen: Screen.Activity, state });
}

const toValidate = (page: Page) => page.getByRole("list", { name: "À valider", exact: true });
const requestRows = (page: Page) => toValidate(page).getByRole("listitem");
const rowSaying = (page: Page, text: string) => requestRows(page).filter({ hasText: text });
const dayLines = (page: Page) =>
  page.getByRole("list", { name: "Aujourd'hui", exact: true }).getByRole("listitem");
const activityLink = (page: Page) =>
  page.getByRole("navigation").getByRole("link", { name: /^Activité/u });
const who = (page: Page) => page.getByRole("radiogroup", { name: "Qui" });

/** What a line says, as text: its sentence, then its detail, the spaces that never break as spaces. */
const said = (lines: ReturnType<typeof requestRows>) =>
  lines.evaluateAll((items) =>
    items.map((item) =>
      [item.querySelector("b"), item.querySelector("small")].map((part) =>
        part?.textContent?.replace(/[  ]/gu, " ").trim(),
      ),
    ),
  );

test("CPT-16.4 AC1: the three requests show under À valider, 3, above Aujourd'hui, each with its sentence, its detail, Refuser and Valider; the toolbar says 3 demandes à valider and the pill of Activité 3", async ({
  page,
}) => {
  await openWithThreeRequests(page, "requests");

  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["À valider", "Aujourd'hui"]);
  await expect(page.locator(".ui-section-header").first()).toHaveText("À valider3");
  // The earliest asked first (decided on 2026-12-17, CPT-16.21), as the core lists them.
  expect(await said(requestRows(page))).toEqual([
    [
      "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)",
      "1,2 kg par fournée, sur aucun canal. Demandé à 15:40.",
    ],
    [
      "Assistant exemple propose de changer 6 prix de Grossiste exemple",
      "Sucre semoule, oeufs entiers liquides, thé vert en vrac et 3 autres, à partir du 1er déc. Demandé à 15:52.",
    ],
    [
      "Assistant exemple propose de créer la recette Tarte amandine exemple",
      "4 composants dont 2 nouveaux articles, 3 étapes. Demandé à 16:05.",
    ],
  ]);
  for (const row of await requestRows(page).all()) {
    await expect(row.getByRole("button", { name: ANSWER })).toHaveText(["Refuser", "Valider"]);
    await expect(row.getByRole("img")).toHaveAccessibleName("Assistant");
  }
  // Each answer is described by the sentence of its request, which tells the three apart.
  await expect(
    rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Valider" }),
  ).toHaveAccessibleDescription(
    "Assistant exemple demande de supprimer la recette Pâte sucrée (copie)",
  );
  await expect(page.getByText("3 demandes à valider")).toBeVisible();
  await expect(activityLink(page)).toHaveText("Activité3");
  await expect(dayLines(page)).toHaveCount(4);
  await keepScreen(page);
});

test("CPT-16.4 AC2: Refuser on the deletion, once the core answers, takes it out of À valider, the counts read 2, and the day's first line says Ce poste a refusé de supprimer Pâte sucrée (copie)", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-refused-on-its-row");
  const refused = answerCommandOnceReleased(page, {
    command: "refuseRequest",
    arguments: [DELETION_ID],
    answer: { write: REFUSAL.write },
  });

  await rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Refuser" }).click();
  await expect.poll(() => refused.received.length).toBe(1);
  // Under way, the answer says so and the others wait.
  await expect(
    rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Refus en cours" }),
  ).toBeVisible();
  await expect(
    rowSaying(page, "Grossiste exemple").getByRole("button", { name: "Valider" }),
  ).toBeDisabled();
  // What the core answers once the request is refused.
  answerTheRequests(page, TWO);
  answerTheChanges(page, {}, today([REFUSAL, ...OF_THE_DAY]));
  answerTheSidebar(page, "2");
  refused.release();

  await expect(requestRows(page)).toHaveCount(2);
  await expect(rowSaying(page, "Pâte sucrée (copie)")).toHaveCount(0);
  await expect(page.locator(".ui-section-header").first()).toHaveText("À valider2");
  await expect(page.getByText("2 demandes à valider")).toBeVisible();
  await expect(activityLink(page)).toHaveText("Activité2");
  expect((await said(dayLines(page)))[0]).toEqual([
    "Ce poste a refusé de supprimer Pâte sucrée (copie)",
    "Demandé par Assistant exemple à 15:40. Rien n'a changé.",
  ]);
  await expect(dayLines(page).first().getByRole("img")).toHaveAccessibleName("Poste");
  // The focus the row had goes to the line of the decision.
  await expect(dayLines(page).first()).toBeFocused();
  expect(refused.received).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-16.4 AC3: Valider on a request the core refuses as changed since keeps it, its row saying why as the core writes it", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-changed-since");
  const changedSince =
    "Pâte sucrée (copie) a changé depuis, à 15:42. La demande ne peut plus qu'être refusée.";
  const asked = failCommand(page, {
    command: "acceptRequest",
    arguments: [DELETION_ID],
    refusal: {
      kind: "changed_since",
      message: "A later write changed an object of the request.",
      data: { said: changedSince },
    },
  });

  await rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Valider" }).click();

  await expect(rowSaying(page, "Pâte sucrée (copie)").getByRole("alert")).toHaveText(changedSince);
  expect(asked).toHaveLength(1);
  await expect(requestRows(page)).toHaveCount(3);
  await expect(page.getByText("3 demandes à valider")).toBeVisible();
  await expect(
    rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: ANSWER }),
  ).toHaveText(["Refuser", "Valider"]);
  // The journal is not read again: nothing was written.
  await expect(dayLines(page)).toHaveCount(4);
  await checkScreen(page);
});

test("CPT-16.4 AC4: with Assistant exemple chosen in Qui and beurre typed in Chercher, only the assistant's writes about the butter show, and Rechercher (⌘F) brings the focus to the field", async ({
  page,
}) => {
  await openWithThreeRequests(page, "who-and-search");
  const ofTheAssistant = answerTheChanges(
    page,
    { actor: ASSISTANT.key },
    today([FLOUR_PRICE, BUTTER_PRICE, RECIPE_CREATED]),
  );
  const aboutTheButter = answerTheChanges(
    page,
    { actor: ASSISTANT.key, search: "beurre" },
    today([BUTTER_PRICE]),
  );
  await expect(who(page).getByRole("radio")).toHaveText(["Tout", "Assistant exemple", "Ce poste"]);
  const field = page.getByRole("searchbox", { name: "Chercher" });

  await chooseInTheMenu(page, MenuItem.Search);
  await expect(field).toBeFocused();
  await who(page).getByRole("radio", { name: "Assistant exemple" }).click();
  await expect(dayLines(page)).toHaveCount(3);
  await field.fill("beurre");

  await expect(dayLines(page)).toHaveCount(1);
  expect((await said(dayLines(page)))[0]?.[0]).toBe(
    "Assistant exemple a ajouté un prix à Beurre doux 82 %",
  );
  expect(ofTheAssistant).toHaveLength(1);
  expect(aboutTheButter).toHaveLength(1);
  // The requests stay on top, whatever the journal keeps.
  await expect(requestRows(page)).toHaveCount(3);
  await checkScreen(page);
});

test("CPT-16.4: a search that names no change says so", async ({ page }) => {
  await openWithThreeRequests(page, "search-none");
  answerTheChanges(page, { search: "pistache" }, { days: [], next: null, addedShown: null });
  await page.getByRole("searchbox", { name: "Chercher" }).fill("pistache");

  await expect(page.getByText("Aucune modification ne correspond.")).toBeVisible();
  await expect(dayLines(page)).toHaveCount(0);
});

test("CPT-16.4: with no request waiting, neither À valider nor the pill shows, and the toolbar says so", async ({
  page,
}) => {
  answerCommand(page, { command: "listActors", arguments: [], answer: ACTORS });
  answerTheRequests(page, waiting([], "Aucune demande à valider"));
  answerTheChanges(page, {}, today(OF_THE_DAY));
  answerTheSidebar(page, "0");
  await openScreen(page, { screen: Screen.Activity, state: "no-request" });

  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["Aujourd'hui"]);
  // With no request waiting, the subtitle says the journal (CPT-09.3).
  await expect(page.getByText("Ce qui a changé, du plus récent au plus ancien")).toBeVisible();
  await expect(page.getByText("Aucune demande à valider")).toHaveCount(0);
  await expect(activityLink(page)).toHaveText("Activité");
});

test("CPT-16.4: Valider on the deletion of a recipe sold since says, on its row, the sentence the core writes, never its message, and says it again when it comes again", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-sold");
  const sold =
    "Cette recette ne peut pas être supprimée tant qu'elle est vendue sur \u00AB\u202FCommande\u202F\u00BB. La demande ne peut plus qu'être refusée.";
  const asked = failCommand(page, {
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
            channelsShown: "\u00AB\u202FCommande\u202F\u00BB",
          },
        },
      },
    },
  });
  const row = rowSaying(page, "Pâte sucrée (copie)");

  await row.getByRole("button", { name: "Valider" }).click();
  await expect(row.getByRole("alert")).toHaveText(sold);
  await expect(row).not.toContainText("cannot be deleted");
  await row.getByRole("button", { name: "Valider" }).click();

  // The same refusal again changes the alert, so that it is announced again.
  await expect.poll(() => asked.length).toBe(2);
  await expect.poll(() => row.getByRole("alert").textContent()).toBe(`${sold}\u00A0`);
  await expect(requestRows(page)).toHaveCount(3);
});

test("CPT-16.4: a request decided keeps both its answers disabled until the requests read again no longer hold it, and while that read fails, so a second press is never sent", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-decided-twice");
  const accepted = answerCommand(page, {
    command: "acceptRequest",
    arguments: [DELETION_ID],
    answer: { write: "00000000-0000-4000-8000-00000000e009" },
  });
  // The requests cannot be read again: the deletion stays listed.
  failCommand(page, {
    command: "listRequests",
    arguments: [{}],
    refusal: { kind: "database", message: "Les données n'ont pas pu être lues ou écrites." },
  });
  answerTheChanges(page, {}, today(OF_THE_DAY));
  const row = rowSaying(page, "Pâte sucrée (copie)");

  await row.getByRole("button", { name: "Valider" }).click();

  await expect.poll(() => accepted.length).toBe(1);
  await expect(row.getByRole("button", { name: "Valider" })).toBeDisabled();
  await expect(row.getByRole("button", { name: "Refuser" })).toBeDisabled();
  await row.getByRole("button", { name: "Valider" }).click({ force: true });
  await expect(row.getByRole("alert")).toHaveCount(0);
  expect(accepted).toHaveLength(1);
  // The other requests can still be answered.
  await expect(
    rowSaying(page, "Grossiste exemple").getByRole("button", { name: "Valider" }),
  ).toBeEnabled();
});

test("CPT-16.4: with Assistant exemple chosen in Qui, the line of a refusal does not show, so the focus goes to the same answer of the request left beside it", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-refused-filtered");
  answerTheChanges(page, { actor: ASSISTANT.key }, today([FLOUR_PRICE, BUTTER_PRICE]));
  await who(page).getByRole("radio", { name: "Assistant exemple" }).click();
  await expect(dayLines(page)).toHaveCount(2);
  answerCommand(page, {
    command: "refuseRequest",
    arguments: [DELETION_ID],
    answer: { write: REFUSAL.write },
  });
  // What the core answers once the request is refused: the journal of the assistant alone.
  answerTheRequests(page, TWO);
  const readAgain = answerTheChanges(
    page,
    { actor: ASSISTANT.key },
    today([FLOUR_PRICE, BUTTER_PRICE]),
  );
  answerTheSidebar(page, "2");

  await rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Refuser" }).click();

  await expect(requestRows(page)).toHaveCount(2);
  await expect.poll(() => readAgain.length).toBeGreaterThan(0);
  // The deletion was listed first: the request after it takes the focus, on the same answer.
  await expect(
    rowSaying(page, "Grossiste exemple").getByRole("button", { name: "Refuser" }),
  ).toBeFocused();
  await expect(who(page).getByRole("radio", { name: "Assistant exemple" })).toBeChecked();
});

// The acceptance of the deletion, the first change of the day once it is decided: the line of the
// recipe deleted, told by the operation's kind.
const ACCEPTANCE = change(6)
  .by(THIS_PERSON)
  .at("15:45")
  .saying("recipe", "deleted", { name: "Pâte sucrée (copie)" })
  .withDetail("Demandé par Assistant exemple à 15:40.")
  .build();

test("CPT-16.4: Valider on the deletion, once the core answers, gives the focus to the line of the acceptance, which the write the core answered names", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-accepted");
  answerCommand(page, {
    command: "acceptRequest",
    arguments: [DELETION_ID],
    answer: { write: ACCEPTANCE.write },
  });
  answerTheRequests(page, TWO);
  answerTheChanges(page, {}, today([ACCEPTANCE, ...OF_THE_DAY]));
  answerTheSidebar(page, "2");

  await rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Valider" }).click();

  await expect(requestRows(page)).toHaveCount(2);
  expect((await said(dayLines(page)))[0]?.[0]).toBe(
    "Ce poste a supprimé la recette Pâte sucrée (copie)",
  );
  await expect(dayLines(page).first()).toBeFocused();
});

test("CPT-16.4: the focus the person moved to Chercher while the core decided stays there", async ({
  page,
}) => {
  await openWithThreeRequests(page, "request-refused-focus-kept");
  const refused = answerCommandOnceReleased(page, {
    command: "refuseRequest",
    arguments: [DELETION_ID],
    answer: { write: REFUSAL.write },
  });
  answerTheRequests(page, TWO);
  answerTheChanges(page, {}, today([REFUSAL, ...OF_THE_DAY]));
  answerTheSidebar(page, "2");
  const field = page.getByRole("searchbox", { name: "Chercher" });

  await rowSaying(page, "Pâte sucrée (copie)").getByRole("button", { name: "Refuser" }).click();
  await expect.poll(() => refused.received.length).toBe(1);
  await field.focus();
  refused.release();

  await expect(requestRows(page)).toHaveCount(2);
  await expect(dayLines(page).first()).toContainText("a refusé de supprimer");
  await expect(field).toBeFocused();
});

const NO_ACTOR: JournalActors = { actors: [], countShown: "0" };
const EMPTY_JOURNAL: ShownJournalPage = { days: [], next: null, addedShown: null };

test("CPT-16.4: with nothing changed, the empty state waits for the requests to be read, and never shows beside a failure to read them", async ({
  page,
}) => {
  answerCommand(page, { command: "listActors", arguments: [], answer: NO_ACTOR });
  answerTheChanges(page, {}, EMPTY_JOURNAL);
  answerTheSidebar(page, "0");
  const requests = answerCommandOnceReleased(page, {
    command: "listRequests",
    arguments: [{}],
    answer: waiting([], "Aucune demande à valider"),
  });
  await openScreen(page, { screen: Screen.Activity, state: "nothing-changed" });
  const nothing = page.getByRole("heading", { name: "Rien n'a encore changé" });

  await expect.poll(() => requests.received.length).toBe(1);
  await expect(nothing).toHaveCount(0);
  requests.release();
  await expect(nothing).toBeVisible();
  await expect(page.getByText("Aucune modification", { exact: true })).toBeVisible();

  failCommand(page, {
    command: "listRequests",
    arguments: [{}],
    refusal: { kind: "database", message: "Les données n'ont pas pu être lues ou écrites." },
  });
  await page.reload();
  await expect(page.getByText("Les demandes à valider n'ont pas pu être chargées.")).toBeVisible();
  await expect(nothing).toHaveCount(0);
});
