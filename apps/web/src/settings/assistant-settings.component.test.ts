import type { Page } from "@playwright/test";
import type {
  AssistantSettings,
  JournalActors,
  ReadingsOfAMonth,
  ReadingsOfTheMonth,
  ShownJournalPage,
} from "../api/bindings.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import {
  anAssistantActor,
  aPersonActor,
  aShownChange,
  THIS_STATION,
} from "../testing/journal-change-builder.ts";
import { roomAcross, roomDown } from "../testing/geometry.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: a fictional key and its ending, as the core answers them; a fictional assistant, its
// last change, and the entry of the local MCP server in the bundle.
const KEY = "sk-ant-exemple-0000-fictive-7Qa2";
const OFF: AssistantSettings = { on: false, keyEnding: null };
const KEPT: AssistantSettings = { on: true, keyEnding: "7Qa2" };
const ASSISTANT = anAssistantActor("Assistant exemple");
const PERSON = aPersonActor(THIS_STATION, "Ce poste");
const ENTRY =
  '"comptoir": {\n  "command": "/Applications/Comptoir.app/Contents/MacOS/comptoir-mcp"\n}';
// Examples: the spending on reading by AI, as the core says it, that of the mockup
// (proposals-rc3-2.mjs, CPT-38): reading turned on in May, nothing read in August, December
// running; and twelve months without a reading.
const SHORT = [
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
];
const FULL = [
  "janvier",
  "février",
  "mars",
  "avril",
  "mai",
  "juin",
  "juillet",
  "août",
  "septembre",
  "octobre",
  "novembre",
  "décembre",
];
const SPENT = [
  null,
  null,
  null,
  null,
  "0,22",
  "0,31",
  "0,29",
  null,
  "0,56",
  "0,69",
  "0,51",
  "0,52",
];
const READ = [0, 0, 0, 0, 2, 2, 2, 0, 4, 5, 4, 4];
const DRAWN = [
  null,
  null,
  null,
  null,
  "31.88",
  "44.93",
  "42.03",
  null,
  "81.16",
  "100",
  "73.91",
  "75.36",
];
const monthsOf = (spent: readonly (string | null)[]): ReadingsOfAMonth[] =>
  SHORT.map((nameShown, index) => {
    const cost = spent[index] ?? null;
    return {
      nameShown,
      monthShown: `${FULL[index]} 2026`,
      said: cost === null ? "aucune lecture" : `environ ${cost}\u00a0$, ${READ[index]} lectures`,
      costShown: cost === null ? null : `${cost}\u00a0$`,
      drawn: cost === null ? null : (DRAWN[index] ?? null),
    };
  });
const SPENDING: ReadingsOfTheMonth = {
  count: 4,
  said: "Décembre\u202f: environ 0,52\u00a0$, 4 lectures, la dernière hier à 11:38",
  costInMillionthsOfADollar: "520000",
  months: monthsOf(SPENT),
  totalSaid: "environ 3,10\u00a0$ sur 12 mois, 23 lectures",
};
const NONE: ReadingsOfTheMonth = {
  count: 0,
  said: "Décembre\u202f: aucune lecture",
  costInMillionthsOfADollar: "0",
  months: monthsOf(SPENT.map(() => null)),
  totalSaid: "Aucune lecture sur 12 mois",
};
// What leaves the Mac, the only note under the rows (acceptance of rc.3, CPT-37).
const LEAVES =
  "À chaque lecture que tu demandes, Comptoir envoie à Anthropic le fichier à lire et les noms de tes articles et de tes recettes. Jamais tes prix, tes coûts ni ton journal.";
const NO_LONGER_SAID = "La facture fait foi";

// The person acted last, then the assistant: the pane names the assistant, not the first actor.
const ACTORS: JournalActors = {
  actors: [
    { actor: PERSON, countShown: "4", hue: "slate" },
    { actor: ASSISTANT, countShown: "2", hue: "blue" },
  ],
  countShown: "6",
};
// The assistant's page of the journal, its latest change first: the pane says the first.
const OF_THE_ASSISTANT: ShownJournalPage = {
  days: [
    {
      headingShown: "Aujourd'hui",
      continued: false,
      changes: [
        aShownChange()
          .withId("00000000-0000-4000-8000-00000000c002")
          .by(ASSISTANT)
          .at("14:12")
          .build(),
        aShownChange()
          .withId("00000000-0000-4000-8000-00000000c003")
          .by(ASSISTANT)
          .at("09:40")
          .build(),
      ],
    },
  ],
  next: null,
  addedShown: null,
};

const theSwitch = (page: Page) => page.getByRole("switch", { name: "Lecture par IA" });
const theKey = (page: Page) => page.getByLabel("Clé API Anthropic");

/**
 * Opens the window on its pane Assistant, the core answering each of its reads: the readings of
 * the month those of the mockup while a key is kept, none otherwise, unless given.
 */
async function openWith(
  page: Page,
  settings: AssistantSettings,
  state: string,
  actors: JournalActors = ACTORS,
  readings: ReadingsOfTheMonth = settings.on ? SPENDING : NONE,
): Promise<void> {
  answerCommand(page, {
    command: "readAppearance",
    arguments: [],
    answer: { chosen: "automatic", choosable: true },
  });
  answerCommand(page, { command: "listActors", arguments: [], answer: actors });
  answerCommand(page, {
    command: "listChanges",
    arguments: [{ actor: ASSISTANT.key }],
    answer: OF_THE_ASSISTANT,
  });
  answerCommand(page, { command: "readAssistantEntry", arguments: [], answer: ENTRY });
  answerCommand(page, { command: "readAssistantSettings", arguments: [], answer: settings });
  answerCommand(page, { command: "readReadingsOfTheMonth", arguments: [], answer: readings });
  await openScreen(page, { screen: Screen.SettingsAssistant, state });
  await page.getByRole("tab", { name: "Assistant" }).click();
  await expect(theSwitch(page)).toBeVisible();
}

test("CPT-25.28 AC2, CPT-31: Assistant matches its mockup: the last change an assistant made, Installer dans Claude, and the reading by AI", async ({
  page,
}) => {
  await openWith(page, KEPT, "default");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Assistant");
  await expect(
    page.locator(".settings-row").filter({ hasText: "Dernière modification" }),
  ).toContainText("Assistant exemple");
  await expect(page.getByText("Dernière modification : Aujourd'hui, 14:12")).toBeVisible();
  await expect(page.getByRole("button", { name: "Installer dans Claude" })).toBeVisible();
  await expect(page.getByRole("status").first()).toHaveText(
    "Claude affiche alors son écran d'installation : clique sur Installer.",
  );
  await expect(page.locator("pre")).toBeHidden();
  await expect(theSwitch(page)).toHaveAttribute("aria-checked", "true");
  await expect(
    page.getByText("Dans le trousseau de ce Mac, se termine par 7Qa2", { exact: true }),
  ).toBeVisible();
  await keepScreen(page);
});

/** The row of the spending on reading. */
const theSpending = (page: Page) =>
  page.locator(".settings-row").filter({ hasText: "Dépenses de lecture par IA" });
const theChevron = (page: Page) =>
  page.getByRole("button", { name: /Afficher les 12 derniers mois|Masquer les mois/u });
const theMonths = (page: Page) =>
  page.getByRole("list", { name: "Dépenses de lecture par IA, mois par mois" });

test("Acceptance rc.3 CPT-38: Dépenses de lecture par IA says the month, its amount and its readings, closed, with what leaves the Mac under it", async ({
  page,
}) => {
  await openWith(page, KEPT, "spending-closed");

  const row = theSpending(page);
  await expect(row).toContainText(
    "Décembre\u202f: environ 0,52\u00a0$, 4 lectures, la dernière hier à 11:38",
  );
  await expect(page.getByText("Ce mois-ci", { exact: true })).toHaveCount(0);
  await expect(theChevron(page)).toHaveAttribute("aria-expanded", "false");
  await expect(theChevron(page)).toHaveAccessibleName("Afficher les 12 derniers mois");
  await expect(theMonths(page)).toHaveCount(0);
  await expect(page.getByText(NO_LONGER_SAID, { exact: false })).toHaveCount(0);
  await expect(page.getByText(LEAVES, { exact: true })).toBeVisible();
  const key = page.locator(".settings-row").filter({ hasText: "Clé API Anthropic" });
  expect(await roomDown(key, row)).toBe(0);
  const name = await row.getByText("Dépenses de lecture par IA", { exact: true }).boundingBox();
  const chevron = await theChevron(page).boundingBox();
  expect(chevron?.x ?? 0).toBeGreaterThan((name?.x ?? 0) + 300);
  await page.getByText(LEAVES, { exact: true }).scrollIntoViewIfNeeded();
  await keepScreen(page);
});

test("Acceptance rc.3 CPT-38: the chevron opens the twelve months as bars, today's in raspberry with its amount, a month without a reading a stroke, and the total", async ({
  page,
}) => {
  await openWith(page, KEPT, "spending-open");

  await theChevron(page).click();

  await expect(theChevron(page)).toHaveAttribute("aria-expanded", "true");
  await expect(theChevron(page)).toHaveAccessibleName("Masquer les mois");
  const months = theMonths(page).getByRole("listitem");
  await expect(months).toHaveCount(12);
  await expect(months.nth(9)).toHaveText(/octobre 2026\u202f: environ 0,69\u00a0\$, 5 lectures/u);
  await expect(months.nth(7)).toHaveText(/août 2026\u202f: aucune lecture/u);
  const december = months.nth(11);
  await expect(december.locator(".settings-month-cost")).toHaveText("0,52\u00a0$");
  await expect(page.locator(".settings-month-cost")).toHaveCount(1);
  await expect(december.locator("rect")).toHaveCSS("fill", "rgb(184, 54, 92)");
  await expect(months.nth(9).locator("rect")).toHaveCSS("fill", "rgb(58, 31, 61)");
  await expect(months.nth(7).locator(".settings-month-stroke")).toBeVisible();
  await expect(months.nth(7).locator("rect")).toHaveCount(0);
  const october = await months.nth(9).locator("svg").boundingBox();
  const november = await months.nth(10).locator("svg").boundingBox();
  expect(october?.y ?? 0).toBeCloseTo(november?.y ?? 0, 0);
  await expect(page.getByText("environ 3,10\u00a0$ sur 12 mois, 23 lectures")).toBeVisible();
  await expect(page.getByText(NO_LONGER_SAID, { exact: false })).toHaveCount(0);
  await expect(page.locator(".settings-month-tip").first()).toBeHidden();
  await page.getByText(LEAVES, { exact: true }).scrollIntoViewIfNeeded();
  await keepScreen(page);
});

test("Acceptance rc.3 CPT-38: hovering a month says its amount and its readings, and nothing more", async ({
  page,
}) => {
  await openWith(page, KEPT, "spending-hover");
  await theChevron(page).click();
  await page.getByText(LEAVES, { exact: true }).scrollIntoViewIfNeeded();

  await theMonths(page).getByRole("listitem").nth(9).hover();

  const tip = page.locator(".settings-month-tip").filter({ visible: true });
  await expect(tip).toHaveCount(1);
  await expect(tip).toHaveText("octobre 2026environ 0,69\u00a0$, 5 lectures");
  await keepScreen(page);
});

test("Acceptance rc.3 CPT-38: the months are closed again each time the pane opens", async ({
  page,
}) => {
  await openWith(page, KEPT, "spending-reopened");
  await theChevron(page).click();
  await expect(theMonths(page)).toBeVisible();

  await page.getByRole("tab", { name: "Général" }).click();
  await page.getByRole("tab", { name: "Assistant" }).click();

  await expect(theChevron(page)).toHaveAttribute("aria-expanded", "false");
  await expect(theMonths(page)).toHaveCount(0);
});

test("Acceptance rc.3 CPT-38: with no reading in twelve months, the row says so and every month is a stroke", async ({
  page,
}) => {
  await openWith(page, KEPT, "no-reading", ACTORS, NONE);

  await expect(theSpending(page)).toContainText("Décembre\u202f: aucune lecture");
  await theChevron(page).click();
  await expect(page.locator(".settings-month-stroke")).toHaveCount(12);
  await expect(page.locator(".settings-month-cost")).toHaveCount(0);
  await expect(page.getByText("Aucune lecture sur 12 mois")).toBeVisible();
  await keepScreen(page);
});

test("Recette rc.5 K: with the reading off, the spending stays said", async ({ page }) => {
  await openWith(page, OFF, "off-with-readings", ACTORS, SPENDING);

  await expect(theSpending(page)).toContainText("Décembre\u202f: environ 0,52\u00a0$, 4 lectures");
  await checkScreen(page);
});

test("Recette rc.5 K: with the reading off and no reading in twelve months, the pane says nothing of them", async ({
  page,
}) => {
  await openWith(page, OFF, "off-without-readings");

  await expect(theSpending(page)).toHaveCount(0);
  await expect(page.getByText(NO_LONGER_SAID, { exact: false })).toHaveCount(0);
});

test("CPT-25.28 AC2: before any assistant has changed anything, the pane says so", async ({
  page,
}) => {
  await openWith(page, OFF, "no-assistant", {
    actors: [{ actor: PERSON, countShown: "4", hue: "slate" }],
    countShown: "4",
  });

  await expect(page.getByText("Aucun assistant", { exact: true })).toBeVisible();
  await keepScreen(page);
});

test("CPT-31: Installer dans Claude asks the shell to open the extension in Claude, and says Claude is open on its install", async ({
  page,
}) => {
  await openWith(page, OFF, "install-opened");
  const opened = answerCommand(page, {
    command: "installInClaude",
    arguments: [],
    answer: null,
  });

  await page.getByRole("button", { name: "Installer dans Claude" }).click();

  await expect(page.getByRole("status").first()).toHaveText(
    "Claude est ouvert sur l'installation de Comptoir : clique sur Installer.",
  );
  expect(opened).toHaveLength(1);
  await expect(page.getByRole("alert")).toHaveCount(0);
  await keepScreen(page);
});

test("CPT-31: when Claude cannot open, the pane says to install Claude and try again", async ({
  page,
}) => {
  await openWith(page, OFF, "install-failed");
  failCommand(page, {
    command: "installInClaude",
    arguments: [],
    refusal: { kind: "system_refused", message: "macOS n'a pas pu le faire. Réessaie." },
  });

  await page.getByRole("button", { name: "Installer dans Claude" }).click();

  await expect(page.getByRole("alert")).toHaveText(
    "Claude n'a pas pu s'ouvrir. Installe Claude pour Mac, puis réessaie.",
  );
  await expect(page.getByRole("status").first()).toHaveText(
    "Claude affiche alors son écran d'installation : clique sur Installer.",
  );
  await keepScreen(page);
});

test("CPT-31: Autre assistant shows the entry to paste, and Copier puts it on the pasteboard through the shell", async ({
  page,
}) => {
  await openWith(page, OFF, "copied");
  const copied = answerCommand(page, {
    command: "copyAssistantEntry",
    arguments: [],
    answer: null,
  });
  const other = page.getByRole("button", { name: "Autre assistant" });
  await expect(other).toHaveAttribute("aria-expanded", "false");

  await other.click();

  await expect(other).toHaveAttribute("aria-expanded", "true");
  await expect(page.locator("pre")).toHaveText(ENTRY);
  await expect(
    page.getByText("Dans la configuration de l'assistant, sous mcpServers."),
  ).toBeVisible();
  await page.getByRole("button", { name: "Copier" }).click();
  await expect(
    page.getByText("Copiée. Colle-la dans la configuration de l'assistant, sous mcpServers."),
  ).toBeVisible();
  expect(copied).toHaveLength(1);
  await keepScreen(page);
});

test("CPT-24.2 AC1, CPT-25.28 AC3: without a key the switch is off, no field shows, and what leaves the Mac is said", async ({
  page,
}) => {
  await openWith(page, OFF, "off");

  await expect(theSwitch(page)).toHaveAttribute("aria-checked", "false");
  await expect(theKey(page)).toHaveCount(0);
  await expect(page.getByText(LEAVES, { exact: true })).toBeVisible();
  await keepScreen(page);
});

test("CPT-24.2 AC1, CPT-25.28 AC3: turning the switch on shows the field of the key, which takes the focus", async ({
  page,
}) => {
  await openWith(page, OFF, "asking");

  await theSwitch(page).click();

  await expect(theSwitch(page)).toHaveAttribute("aria-checked", "true");
  await expect(theKey(page)).toBeFocused();
  await expect(page.getByRole("button", { name: "Enregistrer la clé" })).toBeVisible();
  await keepScreen(page);
});

test("CPT-24.2 AC2, CPT-25.28 AC3: a key the core accepts is said kept by its ending, and the field is gone", async ({
  page,
}) => {
  await openWith(page, OFF, "kept");
  const saved = answerCommand(page, {
    command: "saveAssistantKey",
    arguments: [KEY],
    answer: KEPT,
  });

  await theSwitch(page).click();
  await theKey(page).fill(KEY);
  await page.getByRole("button", { name: "Enregistrer la clé" }).click();

  await expect(
    page.getByText("Dans le trousseau de ce Mac, se termine par 7Qa2", { exact: true }),
  ).toBeVisible();
  await expect(theKey(page)).toHaveCount(0);
  expect(saved).toEqual([[KEY]]);
  await checkScreen(page);
});

for (const [kind, said] of [
  ["key_refused", "Clé refusée par Anthropic. Vérifie-la et colle-la de nouveau."],
  ["provider_unreachable", "Anthropic n'a pas pu être joint. Vérifie la connexion et réessaie."],
] as const) {
  test(`CPT-24.2 AC2, CPT-25.28 AC3: a key the core refuses as ${kind} is said on the field, which keeps what was typed`, async ({
    page,
  }) => {
    await openWith(page, OFF, kind);
    failCommand(page, {
      command: "saveAssistantKey",
      arguments: [KEY],
      refusal: { kind, message: "The provider refused the key." },
    });

    await theSwitch(page).click();
    await theKey(page).fill(KEY);
    await page.getByRole("button", { name: "Enregistrer la clé" }).click();

    await expect(theKey(page)).toHaveAccessibleDescription(said);
    await expect(theKey(page)).toHaveValue(KEY);
    await expect(theKey(page)).toBeFocused();
    await checkScreen(page);
  });
}

test("CPT-24.2 AC2: a key that is no key is said on the field in the pane's words", async ({
  page,
}) => {
  await openWith(page, OFF, "not-one-word");
  failCommand(page, {
    command: "saveAssistantKey",
    arguments: ["sk ant"],
    refusal: {
      kind: "invalid_input",
      message: "The key holds a space.",
      data: { field: "key", reason: "not_one_word" },
    },
  });

  await theSwitch(page).click();
  await theKey(page).fill("sk ant");
  await page.getByRole("button", { name: "Enregistrer la clé" }).click();

  await expect(theKey(page)).toHaveAccessibleDescription(
    "Une clé est d'un seul tenant : colle-la de nouveau, sans espace ni retour à la ligne.",
  );
});

for (const how of ["Retirer", "the switch"] as const) {
  test(`CPT-24.2 AC3, CPT-25.28 AC3: a key kept is removed by ${how}, and the switch shows off`, async ({
    page,
  }) => {
    await openWith(page, KEPT, how === "Retirer" ? "key" : "key-switch");
    const removed = answerCommand(page, {
      command: "removeAssistantKey",
      arguments: [],
      answer: OFF,
    });
    if (how === "Retirer") {
      await page.getByRole("button", { name: "Retirer" }).click();
    } else {
      await theSwitch(page).click();
    }

    await expect(theSwitch(page)).toHaveAttribute("aria-checked", "false");
    await expect(page.getByText("se termine par", { exact: false })).toHaveCount(0);
    expect(removed).toHaveLength(1);
    await checkScreen(page);
  });
}

test("CPT-24.2, CPT-25.28 AC3: Remplacer shows the field of the key again, the key kept still said", async ({
  page,
}) => {
  await openWith(page, KEPT, "replacing");

  await page.getByRole("button", { name: "Remplacer" }).click();

  await expect(theKey(page)).toBeFocused();
  await expect(
    page.getByText("Dans le trousseau de ce Mac, se termine par 7Qa2", { exact: true }),
  ).toBeVisible();
});

test("Recette rc.5, entry 1: Copier stands apart from the entry it copies", async ({ page }) => {
  await openWith(page, KEPT, "copy-apart");
  await page.getByRole("button", { name: "Autre assistant" }).click();

  const copy = page.getByRole("button", { name: "Copier" });
  const entry = page.getByText('"comptoir": {', { exact: false });

  expect(await roomDown(copy, entry)).toBe(8);
});

test("Recette rc.5, entry 2: Remplacer and Retirer stand apart", async ({ page }) => {
  await openWith(page, KEPT, "key-buttons-apart");

  const replace = page.getByRole("button", { name: "Remplacer" });
  const remove = page.getByRole("button", { name: "Retirer" });

  expect(await roomAcross(replace, remove)).toBe(8);
});

test("Entry 34 of rc.5: each assistant of the journal takes a name typed in Réglages, and an empty one gives back its name by default", async ({
  page,
}) => {
  const claude = anAssistantActor("local-agent-mode-comptoir", THIS_STATION, "Claude");
  answerCommand(page, {
    command: "listChanges",
    arguments: [{ actor: claude.key }],
    answer: OF_THE_ASSISTANT,
  });
  await openWith(page, KEPT, "names", {
    actors: [
      { actor: claude, countShown: "3", hue: "blue" },
      { actor: PERSON, countShown: "4", hue: "slate" },
    ],
    countShown: "7",
  });
  const field = page.getByLabel("Nom de local-agent-mode-comptoir");
  await expect(field).toHaveValue("Claude");
  await expect(page.getByText("Se déclare local-agent-mode-comptoir")).toBeVisible();
  await keepScreen(page);

  const named = answerCommand(page, {
    command: "nameAssistant",
    arguments: ["local-agent-mode-comptoir", "Claude du labo"],
    answer: null,
  });
  answerCommand(page, {
    command: "listActors",
    arguments: [],
    answer: {
      actors: [
        {
          actor: anAssistantActor("local-agent-mode-comptoir", THIS_STATION, "Claude du labo"),
          countShown: "3",
          hue: "blue",
        },
      ],
      countShown: "3",
    },
  });
  await field.fill("Claude du labo");
  await field.press("Enter");

  await expect(page.locator(".settings-row").filter({ has: field })).toContainText(
    "Claude du labo",
  );
  expect(named).toHaveLength(1);

  const emptied = answerCommand(page, {
    command: "nameAssistant",
    arguments: ["local-agent-mode-comptoir", ""],
    answer: null,
  });
  answerCommand(page, {
    command: "listActors",
    arguments: [],
    answer: {
      actors: [{ actor: claude, countShown: "3", hue: "blue" }],
      countShown: "3",
    },
  });
  await field.fill("");
  await field.blur();

  await expect(field).toHaveValue("Claude");
  expect(emptied).toHaveLength(1);
});
