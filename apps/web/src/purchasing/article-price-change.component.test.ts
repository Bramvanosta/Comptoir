import type { Locator, Page } from "@playwright/test";
import { answerTheArticlesOfTheExample } from "../testing/articles-of-the-example.ts";
import { answerCommand, callsHandedBackTo, failCommand } from "../testing/command-answers.ts";
import { BUTTER } from "../testing/offer-comparison-of-the-example.ts";
import {
  answerElevenEurosOnThePlaque,
  answerTheCartonRetained,
  answerTheFlourAndTheDarkChocolate,
  DARK_CHOCOLATE,
  FLOUR,
  THE_BUTTERS_LAST_CHANGE,
} from "../testing/price-changes-of-the-example.ts";
import { openThePriceForm } from "../testing/price-change-form.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set: Articles and what the last change of a price did,
// as the core answers them on the set's today, 30 November 2026 (CPT-15.9, CPT-15.2); the core is
// the test's, in the stage.

const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
/** The section of what the last change did, whatever the core titles it. */
const changeOf = (page: Page): Locator =>
  inspectorOf(page).getByRole("region", { name: /^Ce que la (hausse|baisse) a changé/u });
const lineOf = (page: Page, name: string) =>
  changeOf(page).locator(".ui-line").filter({ hasText: name });
const sentencesOf = (page: Page) => changeOf(page).locator(".ui-callout p");

/** Opens Articles on an article of the example data set, its inspector shown. */
async function openTheArticle(page: Page, state: string, id: string): Promise<void> {
  answerTheArticlesOfTheExample(page);
  answerTheFlourAndTheDarkChocolate(page);
  await openScreen(page, { screen: Screen.Article, state, path: `/achats/articles/${id}` });
  await expect(
    inspectorOf(page).getByRole("heading", { name: "Prix de l'offre retenue" }),
  ).toBeVisible();
}

/** The label, the detail, the cost before and the cost after of a line, its spaces made plain. */
async function partsOf(line: Locator): Promise<string[]> {
  return await line.evaluate((element) =>
    [".ui-line-label", ".article-price-change-detail", ".ui-line-before", ".ui-line-value"].map(
      (selector) =>
        (element.querySelector(selector)?.textContent ?? "").replaceAll(" ", " ").trim(),
    ),
  );
}

test("CPT-15.2 AC1: the butter's inspector shows under Prix de l'offre retenue what its rise changed, six recipes, the tart and the paris-brest before and after, and a warning of four sentences", async ({
  page,
}) => {
  await openTheArticle(page, "price-rise", BUTTER);

  await expect(changeOf(page)).toHaveAccessibleName("Ce que la hausse a changé 6 recettes");
  // Under the prices of the preferred offer and where its price came from (CPT-29.8), after the
  // allergens and the values of the butter (CPT-26.3).
  const headings = inspectorOf(page).locator(".article-inspector-section > h2");
  await expect(headings.nth(3)).toHaveText("Prix de l'offre retenue");
  await expect(headings.nth(4)).toHaveText("D'où vient ce prix");
  await expect(headings.nth(5)).toHaveText("Ce que la hausse a changé 6 recettes");
  await expect(changeOf(page).locator(".ui-line")).toHaveCount(6);
  // The recipes sold by the piece first, the bases last, in the core's order.
  await expect(changeOf(page).locator(".ui-line-label").first()).toContainText(
    "Tartelette citron meringuée",
  );
  await expect(changeOf(page).locator(".ui-line-label").last()).toContainText("Crème citron");
  expect(await partsOf(lineOf(page, "Tartelette citron meringuée"))).toEqual([
    "Tartelette citron meringuée",
    "par pièce",
    "3,74 €",
    "3,74 €",
  ]);
  expect(await partsOf(lineOf(page, "Paris-brest individuel"))).toEqual([
    "Paris-brest individuel",
    "par pièce",
    "2,86 €",
    "2,88 €",
  ]);
  await expect(changeOf(page).locator(".ui-callout")).toHaveAttribute("data-tone", "warn");
  await expect(changeOf(page).locator(".ui-callout")).toHaveAttribute("data-compact", "");
  await expect(sentencesOf(page)).toHaveCount(4);
  await expect(sentencesOf(page)).toContainText([
    "Paris-brest individuel passe de 31,5 % à 31,2 % sur Salon de thé, sous l'objectif de 40 %.",
  ]);
  await changeOf(page).scrollIntoViewIfNeeded();
  await keepScreen(page);
});

test("CPT-15.2 AC2: a price of 11,00 € added to the plaque on the set's today from the inspector reads the section again, five sentences, the tart on Salon de thé under its target", async ({
  page,
}) => {
  await openTheArticle(page, "price-rise-under-target", BUTTER);
  await expect(sentencesOf(page)).toHaveCount(4);
  const added = answerElevenEurosOnThePlaque(page);
  const before = await callsHandedBackTo(page, "read_last_price_change_of_article");

  const form = await openThePriceForm(page, "Laiterie exemple");
  await form.getByRole("textbox", { name: "Nouveau prix" }).fill("11,00");
  await form.getByRole("button", { name: "Enregistrer" }).click();

  await expect(sentencesOf(page)).toHaveCount(5);
  expect(added).toHaveLength(1);
  expect(await callsHandedBackTo(page, "read_last_price_change_of_article")).toBeGreaterThan(
    before,
  );
  await expect(sentencesOf(page).first()).toHaveText(
    "Tartelette citron meringuée passe de 40,3 % à 39,6 % sur Salon de thé, sous l'objectif de 40 %.",
  );
  expect(await partsOf(lineOf(page, "Tartelette citron meringuée"))).toEqual([
    "Tartelette citron meringuée",
    "par pièce",
    "3,74 €",
    "3,79 €",
  ]);
  await changeOf(page).scrollIntoViewIfNeeded();
  await keepScreen(page);
});

test("CPT-15.2 AC3: the flour, whose preferred offer has one price, shows no section of a change", async ({
  page,
}) => {
  await openTheArticle(page, "flour-one-price", FLOUR);

  await expect(inspectorOf(page).getByRole("heading", { name: /^Sert dans/u })).toBeVisible();
  expect(await callsHandedBackTo(page, "read_last_price_change_of_article")).toBe(1);
  await expect(changeOf(page)).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-15.2 AC4: the dark chocolate's last change counts two recipes, the entremets at least, as the core words its detail", async ({
  page,
}) => {
  await openTheArticle(page, "dark-chocolate-change", DARK_CHOCOLATE);

  await expect(changeOf(page)).toHaveAccessibleName("Ce que la hausse a changé 2 recettes");
  expect(await partsOf(lineOf(page, "Entremets framboise"))).toEqual([
    "Entremets framboise",
    "au moins, par pièce",
    "au moins 16,21 €",
    "au moins 16,65 €",
  ]);
  // No margin crosses its target: no callout.
  await expect(changeOf(page).locator(".ui-callout")).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-15.2: a fall says what it raised in the callout of the info tone, as the core titles and tones it", async ({
  page,
}) => {
  answerTheArticlesOfTheExample(page);
  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [BUTTER],
    answer: {
      // Example: the butter's change written as a fall, the wording the core gives one.
      ...THE_BUTTERS_LAST_CHANGE,
      title: "Ce que la baisse a changé",
      tone: "info",
      said: [
        "Tartelette citron meringuée passe de 39,6 % à 40,3 % sur Salon de thé et atteint l'objectif de 40 %.",
      ],
    },
  });
  await openScreen(page, {
    screen: Screen.Article,
    state: "price-fall",
    path: `/achats/articles/${BUTTER}`,
  });

  await expect(changeOf(page)).toHaveAccessibleName("Ce que la baisse a changé 6 recettes");
  await expect(changeOf(page).locator(".ui-callout")).toHaveAttribute("data-tone", "info");
  await expect(sentencesOf(page)).toHaveText([
    "Tartelette citron meringuée passe de 39,6 % à 40,3 % sur Salon de thé et atteint l'objectif de 40 %.",
  ]);
  await checkScreen(page);
});

test("CPT-15.2: a change the core does not answer says so with a new try, which reads it again", async ({
  page,
}) => {
  answerTheArticlesOfTheExample(page);
  failCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [BUTTER],
    refusal: { kind: "database", message: "The database could not be read." },
  });
  await openScreen(page, {
    screen: Screen.Article,
    state: "price-change-failed",
    path: `/achats/articles/${BUTTER}`,
  });
  await expect(
    inspectorOf(page).getByText(
      "Ce que le dernier changement de prix a fait n'a pas pu être chargé.",
    ),
  ).toBeVisible();
  await checkScreen(page);

  answerCommand(page, {
    command: "readLastPriceChangeOfArticle",
    arguments: [BUTTER],
    answer: THE_BUTTERS_LAST_CHANGE,
  });
  await inspectorOf(page).getByRole("button", { name: "Réessayer" }).click();

  await expect(changeOf(page)).toHaveAccessibleName("Ce que la hausse a changé 6 recettes");
  await expect(
    inspectorOf(page).getByText(
      "Ce que le dernier changement de prix a fait n'a pas pu être chargé.",
    ),
  ).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-15.2: another offer retained from the inspector reads the change again, once, and shows what the core answers of the carton: no change", async ({
  page,
}) => {
  await openTheArticle(page, "carton-retained", BUTTER);
  await expect(changeOf(page)).toHaveAccessibleName("Ce que la hausse a changé 6 recettes");
  const before = await callsHandedBackTo(page, "read_last_price_change_of_article");
  const chosen = answerTheCartonRetained(page);

  await inspectorOf(page)
    .getByRole("button", { name: "Retenir l'offre Grossiste exemple, carton de 10 kg" })
    .click();

  await expect(page.getByRole("status").filter({ hasText: "est retenue" })).toHaveText(
    "L'offre Grossiste exemple, carton de 10 kg est retenue.",
  );
  expect(chosen).toHaveLength(1);
  await expect
    .poll(() => callsHandedBackTo(page, "read_last_price_change_of_article"))
    .toBe(before + 1);
  // The carton has one price up to the set's today: the core answers no change.
  await expect(changeOf(page)).toHaveCount(0);
  await checkScreen(page);
  expect(await callsHandedBackTo(page, "read_last_price_change_of_article")).toBe(before + 1);
});

test("CPT-13: in the inspector, each recipe's name takes a line as wide as the section, its detail and its cost before and after under it, the costs at its end", async ({
  page,
}) => {
  await openTheArticle(page, "price-rise-names-on-their-line", BUTTER);
  await expect(changeOf(page).locator(".ui-line")).toHaveCount(6);

  // Where the parts of each line sit, or what is out of place.
  const placed = await changeOf(page)
    .locator(".ui-line")
    .evaluateAll((lines) =>
      lines.map((line) => {
        const whole = line.getBoundingClientRect();
        const label = line.querySelector(".ui-line-label")?.getBoundingClientRect();
        const before = line.querySelector(".ui-line-before")?.getBoundingClientRect();
        const value = line.querySelector(".ui-line-value")?.getBoundingClientRect();
        if (label === undefined || before === undefined || value === undefined) {
          return "a part is missing";
        }
        if (label.width !== whole.width) {
          return "the name is narrower than the line";
        }
        if (before.top < label.bottom) {
          return "the cost before is beside the name";
        }
        return Math.abs(value.right - whole.right) < 1
          ? "placed"
          : "the cost after is not at the end";
      }),
    );
  expect(placed).toEqual(Array.from({ length: 6 }, () => "placed"));
  // Above it, in D'où vient ce prix, who recorded the price ends before its label's text begins.
  const recorded = inspectorOf(page)
    .locator(".price-source .ui-line")
    .filter({ hasText: "Enregistré par" });
  const overlap = await recorded.evaluate((line) => {
    const label = line.querySelector(".ui-line-label");
    const value = line.querySelector(".ui-line-value")?.getBoundingClientRect();
    if (label === null || value === undefined) {
      return Number.POSITIVE_INFINITY;
    }
    return label.getBoundingClientRect().left + label.scrollWidth - value.left;
  });
  expect(overlap).toBeLessThanOrEqual(0);
  await changeOf(page).scrollIntoViewIfNeeded();
  await keepScreen(page);
});
