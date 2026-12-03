import type { Page } from "@playwright/test";
import type { AssistantSettings } from "../api/bindings.ts";
import { answerCommand, failCommand } from "../testing/command-answers.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: a fictional key and its ending, as the core answers them (ia1.html, views 1 and 1 bis).
const KEY = "sk-ant-exemple-0000-fictive-7Qa2";
const OFF: AssistantSettings = { on: false, keyEnding: null };
const KEPT: AssistantSettings = { on: true, keyEnding: "7Qa2" };

const theSwitch = (page: Page) =>
  page.getByRole("switch", { name: "Lire une recette depuis une photo" });
const theKey = (page: Page) => page.getByLabel("Clé API Anthropic");
const LEAVES = "Ce qui part du Mac";

async function openWith(page: Page, settings: AssistantSettings, state: string): Promise<void> {
  answerCommand(page, { command: "readAssistantSettings", arguments: [], answer: settings });
  await openScreen(page, { screen: Screen.Settings, state });
}

test("CPT-24.2 AC1: without a key the switch is off, no field shows, and what leaves the Mac is said", async ({
  page,
}) => {
  await openWith(page, OFF, "off");

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Réglages");
  await expect(page.getByRole("tab", { name: "Assistant" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(theSwitch(page)).toHaveAttribute("aria-checked", "false");
  await expect(theKey(page)).toHaveCount(0);
  await expect(page.getByText(LEAVES)).toBeVisible();
  await keepScreen(page);
});

test("CPT-24.2 AC1: turning the switch on shows the field of the key, which takes the focus", async ({
  page,
}) => {
  await openWith(page, OFF, "asking");

  await theSwitch(page).click();

  await expect(theSwitch(page)).toHaveAttribute("aria-checked", "true");
  await expect(theKey(page)).toBeFocused();
  await expect(page.getByRole("button", { name: "Enregistrer la clé" })).toBeVisible();
  await keepScreen(page);
});

test("CPT-24.2 AC2: a key the core accepts is said kept by its ending, and the field is gone", async ({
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

  await expect(page.getByText("Clé enregistrée")).toBeVisible();
  await expect(page.getByText("Dans le trousseau de ce Mac, se termine par 7Qa2.")).toBeVisible();
  await expect(theKey(page)).toHaveCount(0);
  expect(saved).toEqual([[KEY]]);
  await keepScreen(page);
});

for (const [kind, said] of [
  ["key_refused", "Clé refusée par Anthropic. Vérifie-la et colle-la de nouveau."],
  ["provider_unreachable", "Anthropic n'a pas pu être joint. Vérifie la connexion et réessaie."],
] as const) {
  test(`CPT-24.2 AC2: a key the core refuses as ${kind} is said on the field, which keeps what was typed`, async ({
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

test("CPT-24.2 AC2: a key that is no key is said on the field in the screen's words", async ({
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
  test(`CPT-24.2 AC3: a key kept is removed by ${how}, and the switch shows off`, async ({
    page,
  }) => {
    await openWith(page, KEPT, how === "Retirer" ? "key" : "key-switch");
    const removed = answerCommand(page, {
      command: "removeAssistantKey",
      arguments: [],
      answer: OFF,
    });
    if (how === "Retirer") {
      await keepScreen(page);
      await page.getByRole("button", { name: "Retirer" }).click();
    } else {
      await theSwitch(page).click();
    }

    await expect(theSwitch(page)).toHaveAttribute("aria-checked", "false");
    await expect(page.getByText("Clé enregistrée")).toHaveCount(0);
    expect(removed).toHaveLength(1);
    await checkScreen(page);
  });
}

test("CPT-24.2: Remplacer shows the field of the key again, the key kept still said", async ({
  page,
}) => {
  await openWith(page, KEPT, "replacing");

  await page.getByRole("button", { name: "Remplacer" }).click();

  await expect(theKey(page)).toBeFocused();
  await expect(page.getByText("Clé enregistrée")).toBeVisible();
});
