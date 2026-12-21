import type { Page } from "@playwright/test";
import type {
  JournalActor,
  JournalActors,
  JournalQuery,
  ShownJournalChange,
  ShownJournalDay,
  ShownJournalPage,
} from "../api/bindings.ts";
import {
  answerCommand,
  answerCommandOnceReleased,
  callsHandedBackTo,
  failToReachCommand,
} from "../testing/command-answers.ts";
import {
  anAssistantActor,
  aPersonActor,
  aShownChange,
  aSystemActor,
  THIS_STATION,
} from "../testing/journal-change-builder.ts";
import { isWiderThanTheWindow, ONE_LONG_WORD, textBoxOf } from "../testing/long-word.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional pastry shop of the mockup (m1.html, view 7 bis), its accounts made
// the person at this station and the person of another, as decided on 2026-12-03: the core is the
// test's, in the stage. Every text of a change, a day and a count is given as
// the core writes it (`journal_operations.rs` asserts the same texts on the core's side): the page
// writes none of them.
const OTHER_STATION = "01930000-0000-7000-8000-0000000000b2";
const EVERY: JournalQuery = {};
// French puts a narrow space that never breaks before a colon and inside quotation marks.
const NARROW = "\u202f";

const ASSISTANT = anAssistantActor("Assistant exemple");
const THIS_PERSON = aPersonActor(THIS_STATION, "Ce poste");
const OTHER_PERSON = aPersonActor(OTHER_STATION, "Import du 20 déc.");

const change = (number: number) =>
  aShownChange().withId(`00000000-0000-4000-8000-00000000c${String(number).padStart(3, "0")}`);

// The five changes of the mockup, the latest first.
const PRICE_ADDED = change(1)
  .by(ASSISTANT)
  .at("14:12")
  .saying("purchasePrice", "created", {
    article: "Beurre doux 82 %",
    supplier: "Laiterie exemple",
  })
  .withDetail(`Laiterie exemple${NARROW}: 9,40\u00a0€, à partir du 2 déc. 2026.`)
  .build();
const RECIPE_CREATED = change(2)
  .by(ASSISTANT)
  .at("14:10")
  .saying("recipe", "created", { name: "Financier noisette" })
  .withDetail(`Rendement${NARROW}: 24 financiers.`)
  .build();
const COMPONENT_CHANGED = change(3)
  .by(THIS_PERSON)
  .at("11:32")
  .saying("component", "changed", {
    recipe: "Tartelette citron meringuée",
    component: "Crème citron",
    article: "Crème citron",
  })
  .withDetail(`Crème citron${NARROW}: 550 g devient 600 g.`)
  .build();
const ARTICLE_CREATED = change(4).by(OTHER_PERSON).build();
const STEP_DELETED = change(5)
  .by(OTHER_PERSON)
  .at("17:20")
  .saying("step", "deleted", { recipe: "Flan vanille" })
  .withDetail(`Étape 4${NARROW}: «${NARROW}Laisser tiédir avant de démouler.${NARROW}»`)
  .build();

/** The changes of a day, under its heading as the core writes it. */
const dayOf = (
  headingShown: string,
  changes: readonly ShownJournalChange[],
  continued = false,
): ShownJournalDay => ({ headingShown, continued, changes: [...changes] });

const pageOf = (
  days: readonly ShownJournalDay[],
  next: string | null = null,
  addedShown: string | null = null,
): ShownJournalPage => ({ days: [...days], next, addedShown });

const OF_THE_MOCKUP = pageOf([
  dayOf("Aujourd'hui", [PRICE_ADDED, RECIPE_CREATED, COMPONENT_CHANGED]),
  dayOf("Hier", [ARTICLE_CREATED, STEP_DELETED]),
]);
const ACTORS_OF_THE_MOCKUP = [ASSISTANT, THIS_PERSON, OTHER_PERSON];

/** Answers the page of the changes the query asks with this one, from now on. */
const answerTheChanges = (page: Page, query: JournalQuery, answer: ShownJournalPage) =>
  answerCommand(page, { command: "listChanges", arguments: [query], answer });

/** Holds the page of the changes the query asks, this one, until the test releases it. */
const holdTheChanges = (page: Page, query: JournalQuery, answer: ShownJournalPage) =>
  answerCommandOnceReleased(page, { command: "listChanges", arguments: [query], answer });

/**
 * The actors as the core answers them, each with its count written, one unless given, and the hue
 * of its kind, every station `slate`; and every change counted, written by the test as the core
 * would.
 */
function counted(
  actors: readonly JournalActor[],
  counts: readonly string[] = actors.map(() => "1"),
  countShown = String(actors.length),
): JournalActors {
  const hueOf = { person: "slate", assistant: "blue", system: "grey" } as const;
  return {
    actors: actors.map((actor, place) => ({
      actor,
      countShown: counts[place] ?? "1",
      hue: hueOf[actor.kind],
    })),
    countShown,
  };
}

/** No request waits, as the core says it. */
const NO_REQUEST = { countShown: "Aucune demande à valider", waitingShown: "0", requests: [] };

async function openTheActivity(
  page: Page,
  state: string,
  given: {
    readonly actors?: readonly JournalActor[] | JournalActors;
    readonly journal?: ShownJournalPage;
  } = {},
): Promise<readonly (readonly [JournalQuery])[]> {
  const { actors = ACTORS_OF_THE_MOCKUP, journal = OF_THE_MOCKUP } = given;
  const answer = "countShown" in actors ? actors : counted(actors);
  answerCommand(page, { command: "listActors", arguments: [], answer });
  answerCommand(page, { command: "listRequests", arguments: [{}], answer: NO_REQUEST });
  const asked = answerTheChanges(page, EVERY, journal);
  await openScreen(page, { screen: Screen.ActivityList, state });
  return asked;
}

const dayNamed = (page: Page, heading: string) =>
  page.getByRole("list", { name: heading, exact: true });
const lines = (page: Page) => page.getByRole("main").getByRole("listitem");
const lineSaying = (page: Page, text: string) => lines(page).filter({ hasText: text });
/** "Qui", in the toolbar: Tout, then each actor the core lists, without a count (CPT-16.4). */
const who = (page: Page) => page.getByRole("radiogroup", { name: "Qui" });
const actorInWho = (page: Page, name: string) =>
  who(page).getByRole("radio", { name, exact: true });
const MORE = "Voir les modifications plus anciennes";

/** What "Qui" offers, each actor by its name. */
const whoSaid = (page: Page) => who(page).getByRole("radio").allTextContents();

/** What each line says, as text: who did what to what, what changed, and the time. */
const linesSaid = (page: Page) =>
  // Read as text, the spaces of French typography that never break read as spaces.
  lines(page).evaluateAll((items) =>
    items.map((item) => [
      item
        .querySelector("b")
        ?.textContent?.replace(/[\u00a0\u202f]/gu, " ")
        .trim(),
      item.querySelector("small")?.textContent?.replace(/[\u00a0\u202f]/gu, " ") ?? null,
      item.querySelector("time")?.textContent,
    ]),
  );

test("CPT-09.3 AC1, CPT-25.22 AC3 and CPT-16.4: the changes of today and of yesterday show under Aujourd'hui and Hier as in the mockup, each actor with its badge and no account said, each actor in Qui without a count", async ({
  page,
}) => {
  await openTheActivity(page, "default", {
    actors: counted(ACTORS_OF_THE_MOCKUP, ["2", "5", "2"], "9"),
  });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Activité");
  await expect(page.getByText("Ce qui a changé, du plus récent au plus ancien")).toBeVisible();
  await expect(page.getByRole("link", { name: "Activité" })).toHaveAttribute(
    "aria-current",
    "page",
  );
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["Aujourd'hui", "Hier"]);
  await expect(dayNamed(page, "Aujourd'hui").getByRole("listitem")).toHaveCount(3);
  await expect(dayNamed(page, "Hier").getByRole("listitem")).toHaveCount(2);
  const said = [
    [
      "Assistant exemple a ajouté un prix à Beurre doux 82 %",
      "Laiterie exemple : 9,40 €, à partir du 2 déc. 2026.",
      "14:12",
    ],
    [
      "Assistant exemple a créé la recette Financier noisette",
      "Rendement : 24 financiers.",
      "14:10",
    ],
    [
      "Ce poste a modifié Tartelette citron meringuée",
      "Crème citron : 550 g devient 600 g.",
      "11:32",
    ],
    ["Import du 20 déc. a créé l'article Citron vert", "Ingrédient, se dose en grammes.", "17:45"],
    [
      "Import du 20 déc. a supprimé une étape de Flan vanille",
      "Étape 4 : « Laisser tiédir avant de démouler. »",
      "17:20",
    ],
  ];
  expect(await linesSaid(page)).toEqual(said);
  // The object of each change is bold, after what the actor did.
  await expect(lines(page).first().locator("b > em")).toHaveText("a ajouté un prix à");
  // The badge of an assistant is its own, that of a station another.
  const colours = await lines(page)
    .locator(".ui-badge")
    .evaluateAll((badges) => badges.map((badge) => badge.getAttribute("data-colour")));
  expect(colours).toEqual(["blue", "blue", "slate", "slate", "slate"]);
  // It says what the actor is to assistive technology, which "Qui" leaves to its text.
  const kinds = ["Assistant", "Assistant", "Poste", "Poste", "Poste"];
  for (const [place, kind] of kinds.entries()) {
    await expect(lines(page).nth(place).getByRole("img")).toHaveAccessibleName(kind);
  }
  // "Qui" names each actor, in the order of the core, without a count or a badge, as Bram
  // decided on 2026-12-07.
  await expect(who(page).getByRole("img")).toHaveCount(0);
  await expect(actorInWho(page, "Tout")).toBeChecked();
  expect(await whoSaid(page)).toEqual([
    "Tout",
    "Assistant exemple",
    "Ce poste",
    "Import du 20 déc.",
  ]);
  await expect(page.getByRole("main")).not.toContainText("Pour ");
  await expect(page.getByRole("main")).not.toContainText("@");
  await keepScreen(page);
});

test("CPT-09.6 AC2: the person at this station, the person of each other station, an assistant and the system each say their name with their badge, one actor of Qui per station", async ({
  page,
}) => {
  const thirdStation = aPersonActor(
    "01930000-0000-7000-8000-0000000000b3",
    "Import du 20 déc. (2)",
  );
  const system = aSystemActor("import", "Import");
  const actors = [system, thirdStation, OTHER_PERSON, ASSISTANT, THIS_PERSON];
  const changes = [
    change(20).by(system).at("09:00").build(),
    change(21).by(thirdStation).at("08:00").build(),
    change(22).by(OTHER_PERSON).at("07:00").build(),
    change(23).by(ASSISTANT).at("06:00").build(),
    change(24).by(THIS_PERSON).at("05:00").build(),
  ];
  await openTheActivity(page, "actors", {
    actors,
    journal: pageOf([dayOf("Aujourd'hui", changes)]),
  });

  expect(await linesSaid(page)).toEqual(
    [
      ["Import", "09:00"],
      ["Import du 20 déc. (2)", "08:00"],
      ["Import du 20 déc.", "07:00"],
      ["Assistant exemple", "06:00"],
      ["Ce poste", "05:00"],
    ].map(([name, time]) => [
      `${name} a créé l'article Citron vert`,
      "Ingrédient, se dose en grammes.",
      time,
    ]),
  );
  const kinds = ["Système", "Poste", "Poste", "Assistant", "Poste"];
  for (const [place, kind] of kinds.entries()) {
    await expect(lines(page).nth(place).getByRole("img")).toHaveAccessibleName(kind);
  }
  expect(await whoSaid(page)).toEqual([
    "Tout",
    "Import",
    "Import du 20 déc. (2)",
    "Import du 20 déc.",
    "Assistant exemple",
    "Ce poste",
  ]);
  // Every station has the hue slate on its lines (P-20), the system grey.
  const colours = await lines(page)
    .locator(".ui-badge")
    .evaluateAll((badges) => badges.map((badge) => badge.getAttribute("data-colour")));
  expect(colours).toEqual(["grey", "slate", "slate", "blue", "slate"]);
  await expect(page.getByRole("main")).not.toContainText("Pour ");
});

test("Recette rc.5, entry 34: an assistant a client of Claude declared is said Claude, on its line and its chip, as the core writes it", async ({
  page,
}) => {
  const claude = anAssistantActor("local-agent-mode-comptoir", THIS_STATION, "Claude");
  await openTheActivity(page, "assistant-claude", {
    actors: [claude],
    journal: pageOf([dayOf("Aujourd'hui", [change(30).by(claude).at("10:00").build()])]),
  });

  expect((await linesSaid(page))[0]?.[0]).toBe("Claude a créé l'article Citron vert");
  expect(await whoSaid(page)).toEqual(["Tout", "Claude"]);
  await expect(page.getByRole("main")).not.toContainText("local-agent-mode");
});

test("CPT-16.16 AC4: a recipe written with its components and its steps shows as one line, its creation, with the other objects of its write counted as the core writes them", async ({
  page,
}) => {
  // One write of seven entries, the recipe, four components and two steps, answered by the core
  // as one change told by the recipe's creation (`journal_operations.rs`, CPT-16.16 AC1).
  const recipeWritten = change(40)
    .by(ASSISTANT)
    .at("14:10")
    .saying("recipe", "created", { name: "Financier noisette" })
    .withDetail(`Rendement${NARROW}: 24 financiers. 4 composants, 2 étapes.`)
    .build();
  await openTheActivity(page, "by-write", {
    actors: counted([ASSISTANT, THIS_PERSON], ["2", "1"], "3"),
    journal: pageOf([dayOf("Aujourd'hui", [PRICE_ADDED, recipeWritten, COMPONENT_CHANGED])]),
  });

  await expect(lines(page)).toHaveCount(3);
  expect(await linesSaid(page)).toEqual([
    [
      "Assistant exemple a ajouté un prix à Beurre doux 82 %",
      "Laiterie exemple : 9,40 €, à partir du 2 déc. 2026.",
      "14:12",
    ],
    [
      "Assistant exemple a créé la recette Financier noisette",
      "Rendement : 24 financiers. 4 composants, 2 étapes.",
      "14:10",
    ],
    [
      "Ce poste a modifié Tartelette citron meringuée",
      "Crème citron : 550 g devient 600 g.",
      "11:32",
    ],
  ]);
  await expect(lineSaying(page, "a créé la recette")).toHaveCount(1);
  await keepScreen(page);
});

test("CPT-09.3 AC1: a day before yesterday shows as its date", async ({ page }) => {
  await openTheActivity(page, "older", {
    actors: [THIS_PERSON],
    journal: pageOf([dayOf("28 nov. 2026", [change(6).at("09:05").build()])]),
  });

  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["28 nov. 2026"]);
  await expect(lines(page)).toContainText("Ce poste a créé l'article Citron vert");
  await expect(lines(page)).toContainText("09:05");
});

test("CPT-09.3 AC2: choosing an actor's chip shows only its changes, and a read of an earlier chip answered late is dropped", async ({
  page,
}) => {
  const asked = await openTheActivity(page, "filtered");
  const held = holdTheChanges(
    page,
    { actor: ASSISTANT.key },
    pageOf([dayOf("Aujourd'hui", [PRICE_ADDED, RECIPE_CREATED])]),
  );

  await actorInWho(page, "Assistant exemple").click();
  await expect.poll(() => held.received.length).toBe(1);
  const ofTheOtherStation = answerTheChanges(
    page,
    { actor: OTHER_PERSON.key },
    pageOf([dayOf("Hier", [ARTICLE_CREATED, STEP_DELETED])]),
  );
  await actorInWho(page, "Import du 20 déc.").click();
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["Hier"]);
  held.release();
  await held.handedBack();
  // What follows in the page once it reads the late answer has run by the next frame.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));

  // The other station's changes stay, the assistant's answered after them dropped.
  await expect(actorInWho(page, "Import du 20 déc.")).toBeChecked();
  await expect(lines(page)).toHaveCount(2);
  await expect(lineSaying(page, "Import du 20 déc.")).toHaveCount(2);
  expect(ofTheOtherStation).toHaveLength(1);
  expect(asked).toHaveLength(1);
});

test("CPT-09.3 AC3, CPT-23.10 AC2 and AC4: past fifty changes, the button at the end of the list reads the next ones, a day the core says continued goes on under its heading, and the count the core writes is announced, the focus on the first", async ({
  page,
}) => {
  const fifty = Array.from({ length: 50 }, (_, place) =>
    change(100 + place)
      .at("10:00")
      .build(),
  );
  await openTheActivity(page, "more", { journal: pageOf([dayOf("Aujourd'hui", fifty)], "4321") });
  const next = answerTheChanges(
    page,
    { after: "4321" },
    pageOf(
      [
        dayOf("Aujourd'hui", [COMPONENT_CHANGED], true),
        dayOf("Hier", [ARTICLE_CREATED, STEP_DELETED]),
      ],
      null,
      "3 modifications de plus.",
    ),
  );
  await expect(lines(page)).toHaveCount(50);

  await page.getByRole("button", { name: MORE }).click();

  await expect(lines(page)).toHaveCount(53);
  expect(next).toHaveLength(1);
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["Aujourd'hui", "Hier"]);
  await expect(dayNamed(page, "Aujourd'hui").getByRole("listitem")).toHaveCount(51);
  await expect(page.getByRole("status")).toHaveText("3 modifications de plus.");
  await expect(lines(page).nth(50)).toBeFocused();
  await expect(lines(page).nth(50)).toContainText("Tartelette citron meringuée");
  // The last changes are read: no button reads more.
  await expect(page.getByRole("button", { name: MORE })).toHaveCount(0);
});

test("CPT-09.3 AC3: the next changes asked before another chip is chosen are dropped when they answer after it", async ({
  page,
}) => {
  await openTheActivity(page, "more-dropped", {
    journal: pageOf([dayOf("Aujourd'hui", [PRICE_ADDED])], "88"),
  });
  const held = holdTheChanges(
    page,
    { after: "88" },
    pageOf([dayOf("Aujourd'hui", [RECIPE_CREATED], true)], null, "1 modification de plus."),
  );
  await page.getByRole("button", { name: MORE }).click();
  await expect.poll(() => held.received.length).toBe(1);
  answerTheChanges(
    page,
    { actor: OTHER_PERSON.key },
    pageOf([dayOf("Hier", [ARTICLE_CREATED, STEP_DELETED])]),
  );

  await actorInWho(page, "Import du 20 déc.").click();
  await expect(lines(page)).toHaveCount(2);
  held.release();
  await held.handedBack();
  // What follows in the page once it reads the late answer has run by the next frame.
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(done)));

  // The other station's two changes stay, without the next changes of every actor answered after
  // them.
  await expect(page.getByRole("status")).toHaveText("");
  await expect(lineSaying(page, "Import du 20 déc.")).toHaveCount(2);
  await expect(lineSaying(page, "Financier noisette")).toHaveCount(0);
});

test("CPT-09.3 AC3: the next changes of an actor are read for that actor, and a failure says so and lets the person try again", async ({
  page,
}) => {
  await openTheActivity(page, "more-failed");
  const ofTheOtherStation = answerTheChanges(
    page,
    { actor: OTHER_PERSON.key },
    pageOf([dayOf("Hier", [ARTICLE_CREATED])], "77"),
  );
  await actorInWho(page, "Import du 20 déc.").click();
  await expect(lines(page)).toHaveCount(1);
  const nextOfTheOtherStation = { actor: OTHER_PERSON.key, after: "77" };
  failToReachCommand(page, { command: "listChanges", arguments: [nextOfTheOtherStation] });
  const more = page.getByRole("button", { name: MORE });

  await more.click();

  await expect(page.getByRole("alert")).toHaveText(
    "Les modifications suivantes n'ont pas pu être chargées. Réessaie.",
  );
  const again = answerTheChanges(
    page,
    nextOfTheOtherStation,
    pageOf([dayOf("Hier", [STEP_DELETED], true)], null, "1 modification de plus."),
  );
  await more.click();
  await expect(lines(page)).toHaveCount(2);
  await expect(page.getByRole("status")).toHaveText("1 modification de plus.");
  expect(ofTheOtherStation).toHaveLength(1);
  expect(again).toHaveLength(1);
});

test("CPT-23.10 AC4: a name no entry gave is shown as the core writes it, and a detail as written, with or without its period", async ({
  page,
}) => {
  const unnamed = change(30)
    .at("08:00")
    .saying("component", "created", { recipe: "Flan vanille" })
    .withDetail(`Perte${NARROW}: 5,0\u00a0%.`)
    .build();
  const silent = change(31).at("07:00").saying("other", "changed", {}).withDetail(null).build();
  await openTheActivity(page, "unnamed", {
    actors: [THIS_PERSON],
    journal: pageOf([dayOf("Aujourd'hui", [unnamed, silent, STEP_DELETED])]),
  });

  expect(await linesSaid(page)).toEqual([
    ["Ce poste a ajouté sans nom à Flan vanille", "Perte : 5,0 %.", "08:00"],
    ["Ce poste a modifié un objet", null, "07:00"],
    [
      "Import du 20 déc. a supprimé une étape de Flan vanille",
      "Étape 4 : « Laisser tiédir avant de démouler. »",
      "17:20",
    ],
  ]);
});

test("CPT-24.5 AC3: the entries of a recipe created from a photo open their detail with Depuis une photo., as the core writes it, beside an entry from nowhere else", async ({
  page,
}) => {
  const recipe = change(40)
    .at("15:02")
    .saying("recipe", "created", { name: "Cake citron pavot" })
    .withDetail(`Depuis une photo. Rendement${NARROW}: 2 cakes.`)
    .build();
  const article = change(41)
    .at("15:02")
    .saying("article", "created", { name: "Graines de pavot" })
    .withDetail("Depuis une photo.")
    .build();
  await openTheActivity(page, "from-a-photo", {
    actors: [THIS_PERSON],
    journal: pageOf([dayOf("Aujourd'hui", [recipe, article, COMPONENT_CHANGED])]),
  });

  expect(await linesSaid(page)).toEqual([
    [
      "Ce poste a créé la recette Cake citron pavot",
      "Depuis une photo. Rendement : 2 cakes.",
      "15:02",
    ],
    ["Ce poste a créé l'article Graines de pavot", "Depuis une photo.", "15:02"],
    [
      "Ce poste a modifié Tartelette citron meringuée",
      "Crème citron : 550 g devient 600 g.",
      "11:32",
    ],
  ]);
});

test("CPT-23.17 AC3: in the window, a name of one long word, an article's or in a step's detail, breaks inside its line, which keeps its width", async ({
  page,
}) => {
  const article = change(40)
    .by(THIS_PERSON)
    .at("09:00")
    .saying("article", "created", { name: ONE_LONG_WORD })
    .build();
  const step = change(41)
    .by(THIS_PERSON)
    .at("08:00")
    .saying("step", "changed", { recipe: "Flan vanille" })
    .withDetail(`Étape 2${NARROW}: ${ONE_LONG_WORD}`)
    .build();
  await openTheActivity(page, "long-word", {
    actors: [THIS_PERSON, OTHER_PERSON],
    journal: pageOf([dayOf("Aujourd'hui", [article, step]), dayOf("Hier", [STEP_DELETED])]),
  });
  const said = (text: string) => lineSaying(page, text).locator(".ui-row-text");

  const short = await textBoxOf(said("Laisser tiédir"));
  for (const long of [said(ONE_LONG_WORD).first(), said("Étape 2")]) {
    const box = await textBoxOf(long);
    expect(box.overflows).toBe(false);
    expect(box.width).toBe(short.width);
    expect(box.height).toBeGreaterThan(short.height);
  }
  expect(await isWiderThanTheWindow(page)).toBe(false);
});

test("CPT-09.3 AC4 and CPT-25.22 AC4: with no change, the screen says that nothing has changed yet, as in the mockup", async ({
  page,
}) => {
  await openTheActivity(page, "empty", { actors: [], journal: pageOf([]) });

  await expect(page.getByRole("heading", { level: 2 })).toHaveText("Rien n'a encore changé");
  await expect(page.getByText("Aucune modification", { exact: true })).toBeVisible();
  await expect(
    page.getByText(
      "Chaque création, modification ou suppression s'écrira ici, avec son auteur et l'heure.",
    ),
  ).toBeVisible();
  await expect(page.getByRole("radio")).toHaveCount(0);
  await expect(page.getByRole("searchbox")).toHaveCount(0);
  await expect(lines(page)).toHaveCount(0);
  await keepScreen(page);
});

test("when the journal cannot be read, the screen says so, and a new try reads it", async ({
  page,
}) => {
  answerCommand(page, {
    command: "listActors",
    arguments: [],
    answer: counted(ACTORS_OF_THE_MOCKUP),
  });
  answerCommand(page, { command: "listRequests", arguments: [{}], answer: NO_REQUEST });
  failToReachCommand(page, { command: "listChanges", arguments: [EVERY] });
  await openScreen(page, { screen: Screen.ActivityList, state: "failed" });
  await expect(page.getByRole("alert")).toHaveText("L'activité n'a pas pu être chargée.");

  answerTheChanges(page, EVERY, OF_THE_MOCKUP);
  await page.getByRole("button", { name: "Réessayer" }).click();

  await expect(lines(page)).toHaveCount(5);
});

/** The database changed, as the shell tells the window (`DATA_CHANGED_EVENT`). */
const theDatabaseChanged = (page: Page) =>
  page.evaluate(() => window.dispatchEvent(new Event("comptoir:data-changed")));

/** Three pages of the journal, read one after the other by the button. */
const FIRST_PAGE = pageOf([dayOf("Aujourd'hui", [PRICE_ADDED, RECIPE_CREATED])], "p2");
const SECOND_PAGE = pageOf([dayOf("Aujourd'hui", [COMPONENT_CHANGED], true)], "p3");
const THIRD_PAGE = pageOf([dayOf("Hier", [ARTICLE_CREATED, STEP_DELETED])]);

test("CPT-16.4: once the database changed, the journal is read again as deep as it was shown, its three pages kept", async ({
  page,
}) => {
  const first = await openTheActivity(page, "read-again-deep", { journal: FIRST_PAGE });
  const second = answerTheChanges(page, { after: "p2" }, SECOND_PAGE);
  const third = answerTheChanges(page, { after: "p3" }, THIRD_PAGE);
  await page.getByRole("button", { name: MORE }).click();
  await expect(lines(page)).toHaveCount(3);
  await page.getByRole("button", { name: MORE }).click();
  await expect(lines(page)).toHaveCount(5);

  await theDatabaseChanged(page);

  await expect.poll(() => third.length).toBe(2);
  expect(first).toHaveLength(2);
  expect(second).toHaveLength(2);
  await expect(lines(page)).toHaveCount(5);
  await expect(page.getByRole("heading", { level: 2 })).toHaveText(["Aujourd'hui", "Hier"]);
});

test("CPT-16.4: the next changes asked while the journal is read again are read once it is answered, not lost", async ({
  page,
}) => {
  await openTheActivity(page, "read-again-and-more", { journal: FIRST_PAGE });
  const again = holdTheChanges(page, EVERY, FIRST_PAGE);
  const second = answerTheChanges(page, { after: "p2" }, SECOND_PAGE);

  await theDatabaseChanged(page);
  await expect.poll(() => again.received.length).toBe(1);
  await page.getByRole("button", { name: MORE }).click();
  again.release();

  await expect(lines(page)).toHaveCount(3);
  expect(second).toHaveLength(1);
});

test("CPT-16.4: a read again of the journal that fails keeps the changes shown", async ({
  page,
}) => {
  await openTheActivity(page, "read-again-failed");
  await expect(lines(page)).toHaveCount(5);
  failToReachCommand(page, { command: "listChanges", arguments: [EVERY] });

  await theDatabaseChanged(page);

  await expect.poll(() => callsHandedBackTo(page, "list_changes")).toBe(2);
  await expect(lines(page)).toHaveCount(5);
  await expect(page.getByText("L'activité n'a pas pu être chargée.")).toHaveCount(0);
});

test("CPT-16.4: a read again dropped for a later one asks for no further page", async ({
  page,
}) => {
  await openTheActivity(page, "read-again-dropped", { journal: FIRST_PAGE });
  const second = answerTheChanges(page, { after: "p2" }, SECOND_PAGE);
  const third = answerTheChanges(page, { after: "p3" }, THIRD_PAGE);
  await page.getByRole("button", { name: MORE }).click();
  await expect(lines(page)).toHaveCount(3);
  await page.getByRole("button", { name: MORE }).click();
  await expect(lines(page)).toHaveCount(5);
  const again = holdTheChanges(page, EVERY, FIRST_PAGE);

  await theDatabaseChanged(page);
  await expect.poll(() => again.received.length).toBe(1);
  await theDatabaseChanged(page);
  await expect.poll(() => again.received.length).toBe(2);
  again.release();

  await expect.poll(() => third.length).toBe(2);
  expect(second).toHaveLength(2);
  await expect(lines(page)).toHaveCount(5);
});
