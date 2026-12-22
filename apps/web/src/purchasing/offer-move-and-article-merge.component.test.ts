import type { Page } from "@playwright/test";
import { MenuItem } from "../shell/menu-items.ts";
import { CUP } from "../testing/articles-of-the-example.ts";
import {
  answerCommandOnceReleased,
  commandsCalledBy,
  failCommand,
} from "../testing/command-answers.ts";
import { chooseInTheMenu } from "../testing/menu-chosen.ts";
import {
  A_QUANTITY_NOT_CONVERTING,
  answerTheCartonMoved,
  answerTheMerge,
  answerTheMergeOfBeurreDoux,
  answerTheMergeOfBeurreDouxWithTheCarton,
  answerTheMergeUndone,
  answerTheMoveOfTheCarton,
  answerWhatTheMoveLeft,
  BEURRE_DOUX,
  BEURRE_DOUX_INTO_THE_BUTTER,
  CARTON_TO_THE_CUP_REFUSED,
  OF_ANOTHER_TYPE,
  THE_CARTON_RETAINED_IN_THE_MERGE,
} from "../testing/moves-of-the-example.ts";
import { BUTTER, CARTON } from "../testing/offer-comparison-of-the-example.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";
import { withoutPointerEvents } from "../testing/without-pointer-events.ts";

// Examples, on the fictional example data set with "Beurre doux" made beside "Beurre doux 82 %" as
// CPT-15.4 does, and a recipe made for the test that holds it: the move of Grossiste exemple's
// carton and the merge of "Beurre doux" into the butter, as the core answers them on the set's
// today, 30 November 2026 (CPT-15.11); the core is the test's, in the stage.

const CARTON_NAMED = "Grossiste exemple, carton de 10 kg";
const PLAQUE_NAMED = "Laiterie exemple, plaque de 1 kg";

const inspectorOf = (page: Page) => page.getByRole("region", { name: "Inspecteur de l'article" });
const offerMenuOf = (page: Page, offer: string) =>
  inspectorOf(page).getByRole("button", { name: `Autres actions, l'offre ${offer}` });
const articleMenuOf = (page: Page) =>
  inspectorOf(page).getByRole("button", { name: "Autres actions", exact: true });
const sheetOf = (page: Page) => page.getByRole("dialog");
const rowsOfTheTable = (page: Page) =>
  page.getByRole("table", { name: "Articles" }).locator("tbody tr td:first-child b");
const rowOf = (page: Page, name: string) =>
  page
    .getByRole("table", { name: "Articles" })
    .locator("tbody tr")
    .filter({
      has: page.getByText(name, { exact: true }),
    });
const usesOf = (page: Page) =>
  inspectorOf(page)
    .locator(".article-inspector-section")
    .filter({ has: page.getByRole("heading", { name: /^Sert dans/u }) });
const offerCardsOf = (page: Page) =>
  inspectorOf(page)
    .getByRole("region", { name: /^Offres/u })
    .locator(".offer-card-name");
const banner = (page: Page) => page.getByRole("status").filter({ hasText: "Annuler" });

/** The text of each line of what changes, its label, its detail and its value. */
async function changesOf(page: Page, part: string): Promise<string[]> {
  return await sheetOf(page)
    .getByRole("group", { name: part })
    .locator(".ui-line")
    .evaluateAll((lines) =>
      lines.map((line) => (line.textContent ?? "").replaceAll(" ", " ").replaceAll(" ", " ")),
    );
}

/** Opens the butter in Articles, "Beurre doux" made beside it. */
async function openTheButter(page: Page, state: string): Promise<void> {
  answerTheMoveOfTheCarton(page);
  await openScreen(page, { screen: Screen.Article, state, path: `/achats/articles/${BUTTER}` });
  await expect(offerCardsOf(page)).toHaveCount(2);
}

/** Opens the sheet of the move of the carton from its menu. */
async function openTheMove(page: Page): Promise<void> {
  await offerMenuOf(page, CARTON_NAMED).click();
  await page.getByRole("menuitem", { name: "Déplacer vers un autre article" }).click();
  await expect(sheetOf(page)).toBeVisible();
}

/** Chooses the article named in the pop-up of the sheet, after typing what finds it. */
async function choose(page: Page, field: string, typed: string, name: string): Promise<void> {
  await sheetOf(page)
    .getByRole("button", { name: new RegExp(`^${field}`, "u") })
    .click();
  if (typed !== "") {
    await page.getByRole("combobox", { name: "Chercher un article" }).fill(typed);
  }
  await page.getByRole("option", { name: new RegExp(`^${name}`, "u") }).click();
}

/** Opens "Beurre doux" in Articles, and the sheet of its merge from its menu. */
async function openTheMerge(
  page: Page,
  state: string,
  answer: (page: Page) => void = answerTheMergeOfBeurreDoux,
): Promise<void> {
  answer(page);
  await openScreen(page, {
    screen: Screen.Article,
    state,
    path: `/achats/articles/${BEURRE_DOUX}`,
  });
  await expect(usesOf(page)).toContainText("Recette exemple");
  await articleMenuOf(page).click();
  await page.getByRole("menuitem", { name: "Fusionner avec un autre article" }).click();
  await expect(sheetOf(page)).toBeVisible();
}

test("CPT-15.13 AC1: the menu of Grossiste exemple's carton holds Déplacer vers un autre article beside Modifier l'offre and Supprimer l'offre; the plaque, preferred, does not", async ({
  page,
}) => {
  await openTheButter(page, "offer-menu");

  await offerMenuOf(page, CARTON_NAMED).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Changer le prix",
    "Modifier l'offre",
    "Déplacer vers un autre article",
    "Supprimer l'offre",
  ]);
  await page.getByRole("menuitem", { name: "Déplacer vers un autre article" }).hover();
  await keepScreen(page);
  await page.keyboard.press("Escape");

  await offerMenuOf(page, PLAQUE_NAMED).click();
  await expect(page.getByRole("menuitem")).toHaveText([
    "Changer le prix",
    "Modifier l'offre",
    "Supprimer l'offre",
  ]);
});

test("CPT-15.13 AC2: Beurre doux chosen in Vers l'article, the sheet says the carton and its price, the note of the core and that Beurre doux retains it, nothing written", async ({
  page,
}) => {
  await openTheButter(page, "offer-move");
  await openTheMove(page);

  const sheet = sheetOf(page);
  await expect(sheet.getByRole("heading")).toHaveText("Déplacer l'offre de Grossiste exemple");
  await expect(sheet).toContainText(
    "Carton de 10 kg à 89,00 €. Elle part avec son prix vers l'article que tu choisis.",
  );
  await expect(sheet.getByRole("button", { name: "Déplacer", exact: true })).toBeDisabled();
  // The core leaves out the butter the offer is on, and counts what it found.
  await sheet.getByRole("button", { name: /^Vers l'article/u }).click();
  await expect(page.getByRole("dialog").getByRole("status")).toHaveText("17 articles");
  await page.getByRole("combobox", { name: "Chercher un article" }).fill("beurre");
  await expect(page.getByRole("dialog").getByRole("status")).toHaveText("1 article");
  await expect(page.getByRole("option")).toHaveCount(1);
  await page.getByRole("option", { name: /^Beurre doux/u }).click();

  const chosen = sheet.getByRole("button", { name: /^Vers l'article/u });
  await expect(chosen).toHaveText("Beurre doux");
  // The core's note is said under the pop-up, which it describes.
  await expect(chosen).toHaveAccessibleDescription(
    "Un article qui se dose en grammes, comme le conditionnement de l'offre : carton de 10 kg.",
  );
  expect(await changesOf(page, "Ce qui change")).toEqual([
    "Beurre douxsans offre jusqu'icila retient, 8,90 € / kg",
    "Beurre doux 82 %garde son offre retenue9,40 € / kg",
  ]);
  await expect(sheet.getByRole("button", { name: "Déplacer", exact: true })).toBeEnabled();
  expect(commandsCalledBy(page)).not.toContain("move_offer");
  await keepScreen(page);
});

test("CPT-15.13 AC3: Déplacer sends the move, the carton leaves the butter, which shows Laiterie exemple alone, and is read on Beurre doux as its preferred offer", async ({
  page,
}) => {
  await openTheButter(page, "offer-moved");
  await openTheMove(page);
  await choose(page, "Vers l'article", "beurre", "Beurre doux");
  answerTheCartonMoved(page);
  answerWhatTheMoveLeft(page);

  await sheetOf(page).getByRole("button", { name: "Déplacer", exact: true }).click();

  await expect(sheetOf(page)).toHaveCount(0);
  await expect(offerCardsOf(page)).toHaveText(["Laiterie exemple"]);
  await expect(rowOf(page, "Beurre doux")).toContainText("Grossiste exemple");
  await expect(rowOf(page, "Beurre doux")).toContainText("8,90 €");
  await expect(inspectorOf(page).locator("p[role=status]")).toHaveText(
    "L'offre Grossiste exemple, carton de 10 kg est déplacée vers Beurre doux.",
  );
  expect(commandsCalledBy(page).filter((called) => called === "move_offer")).toHaveLength(1);
  await checkScreen(page);
});

test("CPT-15.13 AC4: Beurre doux 82 % kept, the merge sheet says the recipe that follows with its cost, Offres reprises aucune and the butter's preferred offer, nothing written", async ({
  page,
}) => {
  await openTheMerge(page, "merge");

  const sheet = sheetOf(page);
  await expect(sheet.getByRole("heading")).toHaveText("Fusionner Beurre doux");
  await expect(sheet.getByRole("button", { name: "Fusionner", exact: true })).toBeDisabled();
  // "Garder" lists the ingredients, "Beurre doux" left out, as the core keeps and counts them.
  await sheet.getByRole("button", { name: /^Garder/u }).click();
  await expect(page.getByRole("dialog").getByRole("status")).toHaveText("12 articles");
  await expect(page.getByRole("option", { name: /^Beurre doux 82 %/u })).toBeVisible();
  await expect(page.getByRole("option", { name: /Gobelet/u })).toHaveCount(0);
  await expect(page.getByRole("option", { name: /^Beurre doux Ingrédient/u })).toHaveCount(0);
  await page.getByRole("option", { name: /^Beurre doux 82 %/u }).click();

  await expect(sheet).toContainText(
    "Beurre doux disparaît : ses recettes et ses offres passent à l'article que tu gardes.",
  );
  await expect(sheet).toContainText(
    "Du même type, Ingrédient. Ses offres et ses prix restent les siens.",
  );
  expect(await changesOf(page, "Ce que la fusion change")).toEqual([
    "Recette exempleBeurre doux devient Beurre doux 82 %au moins 0,94 € / kg",
    "Offres reprisesaucune",
    "Offre retenuecelle de Beurre doux 82 %Laiterie exemple",
  ]);
  await expect(sheet).toContainText(BEURRE_DOUX_INTO_THE_BUTTER.footnote);
  // "Beurre doux" has no offer: there is no preferred offer to choose.
  await expect(sheet.getByRole("combobox", { name: "Offre retenue" })).toHaveCount(0);
  expect(commandsCalledBy(page)).not.toContain("merge_articles");
  await keepScreen(page);
});

test("CPT-15.13 AC4: the menu of Beurre doux holds Fusionner avec un autre article before Supprimer l'article", async ({
  page,
}) => {
  answerTheMergeOfBeurreDoux(page);
  await openScreen(page, {
    screen: Screen.Article,
    state: "menu-merge",
    path: `/achats/articles/${BEURRE_DOUX}`,
  });
  await expect(usesOf(page)).toContainText("Recette exemple");

  await articleMenuOf(page).click();

  await expect(page.getByRole("menuitem")).toHaveText([
    "Fusionner avec un autre article",
    "Supprimer l'article⌘⌫",
  ]);
  await page.getByRole("menuitem", { name: "Fusionner avec un autre article" }).hover();
  await keepScreen(page);
});

test("CPT-15.13 AC5: Fusionner sends the merge, Beurre doux leaves the list behind its banner, the butter opens with the recipe among its uses, and Annuler brings Beurre doux back with its recipe", async ({
  page,
}) => {
  await openTheMerge(page, "merged");
  await choose(page, "Garder", "", "Beurre doux 82 %");
  await expect(sheetOf(page)).toContainText("Ce que la fusion change");
  answerTheMerge(page);

  await sheetOf(page).getByRole("button", { name: "Fusionner", exact: true }).click();

  await expect(sheetOf(page)).toHaveCount(0);
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BUTTER}$`, "u"));
  await expect(banner(page)).toContainText("Article fusionné dans Beurre doux 82 % : Beurre doux.");
  await expect(rowsOfTheTable(page).getByText("Beurre doux", { exact: true })).toHaveCount(0);
  await expect(usesOf(page)).toContainText("Recette exemple");
  expect(commandsCalledBy(page).filter((called) => called === "merge_articles")).toHaveLength(1);
  await checkScreen(page);

  answerTheMergeUndone(page);
  await banner(page).getByRole("button", { name: "Annuler", exact: true }).click();

  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BEURRE_DOUX}$`, "u"));
  await expect(rowsOfTheTable(page).getByText("Beurre doux", { exact: true })).toHaveCount(1);
  await expect(usesOf(page)).toContainText("Recette exemple");
  expect(commandsCalledBy(page)).toContain("undo_deletion");
});

test("CPT-15.13 AC6: a move the core refuses, an offer whose pack does not convert, is said in the sheet with the core's sentence, which stays open, nothing written", async ({
  page,
}) => {
  await openTheButter(page, "offer-move-refused");
  failCommand(page, {
    command: "previewOfferMove",
    arguments: [CARTON, CUP, null],
    refusal: CARTON_TO_THE_CUP_REFUSED,
  });
  await openTheMove(page);

  await choose(page, "Vers l'article", "", "Gobelet à emporter");

  await expect(sheetOf(page).getByRole("alert")).toHaveText(CARTON_TO_THE_CUP_REFUSED.message);
  await expect(sheetOf(page)).toBeVisible();
  await expect(sheetOf(page).getByRole("button", { name: "Déplacer", exact: true })).toBeDisabled();
  expect(commandsCalledBy(page)).not.toContain("move_offer");
  await checkScreen(page);
});

test("CPT-15.13 AC6: a merge the core refuses as it is sent, an article of another type kept, is said in the sheet with the core's sentence, which stays open", async ({
  page,
}) => {
  await openTheMerge(page, "merge-refused");
  await choose(page, "Garder", "", "Beurre doux 82 %");
  await expect(sheetOf(page)).toContainText("Ce que la fusion change");
  failCommand(page, {
    command: "mergeArticles",
    arguments: [BUTTER, BEURRE_DOUX, "30000000-0000-4000-8000-000000000001"],
    refusal: OF_ANOTHER_TYPE,
  });

  await sheetOf(page).getByRole("button", { name: "Fusionner", exact: true }).click();

  await expect(sheetOf(page).getByRole("alert")).toHaveText(OF_ANOTHER_TYPE.message);
  await expect(sheetOf(page)).toBeVisible();
  await expect(page).toHaveURL(new RegExp(`/achats/articles/${BEURRE_DOUX}$`, "u"));
  await expect(banner(page)).toHaveCount(0);
  await checkScreen(page);
});

test("CPT-15.13 AC4: the carton chosen in Offre retenue, Fusionner waits for its preview and sends the merge with the carton, the choice kept in the pop-up", async ({
  page,
}) => {
  await openTheMerge(page, "merge-offer-chosen", answerTheMergeOfBeurreDouxWithTheCarton);
  await choose(page, "Garder", "", "Beurre doux 82 %");
  const offer = sheetOf(page).getByRole("combobox", { name: "Offre retenue" });
  await expect(offer).toHaveText(PLAQUE_NAMED);
  answerTheMerge(page);
  // The merge with the plaque, the choice before the carton, is refused: it must not be sent.
  failCommand(page, {
    command: "mergeArticles",
    arguments: [BUTTER, BEURRE_DOUX, "30000000-0000-4000-8000-000000000001"],
    refusal: OF_ANOTHER_TYPE,
  });
  const preview = answerCommandOnceReleased(page, {
    command: "previewArticleMerge",
    arguments: [BUTTER, BEURRE_DOUX, CARTON],
    answer: THE_CARTON_RETAINED_IN_THE_MERGE,
  });

  await offer.click();
  await page.getByRole("option", { name: CARTON_NAMED }).click();

  // While the carton is previewed, the pop-up says it and Fusionner waits.
  await expect.poll(() => preview.received.length).toBe(1);
  await expect(offer).toHaveText(CARTON_NAMED);
  const merge = sheetOf(page).getByRole("button", { name: "Fusionner", exact: true });
  await expect(merge).toBeDisabled();
  preview.release();
  await preview.handedBack();
  await expect(sheetOf(page)).toContainText("celle de Beurre doux");
  await merge.click();

  await expect(banner(page)).toContainText("Article fusionné dans Beurre doux 82 %");
  expect(commandsCalledBy(page).filter((called) => called === "merge_articles")).toHaveLength(1);
});

test("CPT-15.13 AC4: the carton chosen, its preview refused, the sheet says why with Offre retenue kept on the carton and Fusionner disabled", async ({
  page,
}) => {
  await openTheMerge(page, "merge-offer-refused", answerTheMergeOfBeurreDouxWithTheCarton);
  await choose(page, "Garder", "", "Beurre doux 82 %");
  failCommand(page, {
    command: "previewArticleMerge",
    arguments: [BUTTER, BEURRE_DOUX, CARTON],
    refusal: OF_ANOTHER_TYPE,
  });

  const offer = sheetOf(page).getByRole("combobox", { name: "Offre retenue" });
  await offer.click();
  await page.getByRole("option", { name: CARTON_NAMED }).click();

  await expect(sheetOf(page).getByRole("alert")).toHaveText(OF_ANOTHER_TYPE.message);
  await expect(offer).toHaveText(CARTON_NAMED);
  await expect(
    sheetOf(page).getByRole("button", { name: "Fusionner", exact: true }),
  ).toBeDisabled();
});

test("CPT-15.13: Supprimer (⌘⌫) of the menu Édition, while the merge sheet is open, asks no deletion of the article behind it, and asks it again once the sheet is closed", async ({
  page,
}) => {
  await openTheMerge(page, "merge-delete");

  await chooseInTheMenu(page, MenuItem.Delete);
  // A call to the core after the item: what the item would have read is answered by then.
  await sheetOf(page)
    .getByRole("button", { name: /^Garder/u })
    .click();
  await expect(page.getByRole("dialog").getByRole("status")).toHaveText("12 articles");
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await expect(sheetOf(page)).toHaveCount(0);

  // The sheet closed, the item deletes again: Beurre doux, in a recipe, is kept, as the sheet says.
  await chooseInTheMenu(page, MenuItem.Delete);
  await expect(page.getByRole("alertdialog")).toHaveCount(1);
  // Only the one deletion asked once the sheet closed read what uses the article.
  await page.keyboard.press("Escape");
  await expect(page.getByRole("alertdialog")).toHaveCount(0);
  await expect(page.getByRole("dialog")).toHaveCount(0);
  await expect(banner(page)).toHaveCount(0);
});

test("CPT-15.17 AC4: the butter chosen in Garder, the preview refused as a quantity of Beurre doux would not convert, the sheet says the core's sentence naming the recipe and Fusionner sends nothing", async ({
  page,
}) => {
  await openTheMerge(page, "merge-quantity-refused");
  failCommand(page, {
    command: "previewArticleMerge",
    arguments: [BUTTER, BEURRE_DOUX, null],
    refusal: A_QUANTITY_NOT_CONVERTING,
  });

  await choose(page, "Garder", "", "Beurre doux 82 %");

  const sheet = sheetOf(page);
  await expect(sheet.getByRole("alert")).toHaveText(A_QUANTITY_NOT_CONVERTING.message);
  await expect(sheet.getByRole("alert")).toContainText("Recette exemple");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByText("Ce que la fusion change")).toHaveCount(0);
  const merge = sheet.getByRole("button", { name: "Fusionner", exact: true });
  await expect(merge).toBeDisabled();
  expect(commandsCalledBy(page)).not.toContain("merge_articles");
  await keepScreen(page);
});

test("High Sierra: without pointer events, the article the pointer moves over in Vers l'article is highlighted", async ({
  page,
}) => {
  await withoutPointerEvents(page);
  await openTheButter(page, "offer-move");
  await openTheMove(page);
  await sheetOf(page)
    .getByRole("button", { name: /^Vers l'article/u })
    .click();
  const third = page.getByRole("option").nth(2);
  await expect(third).toBeVisible();

  await third.hover();

  await expect(third).toHaveAttribute("data-highlighted");
});
