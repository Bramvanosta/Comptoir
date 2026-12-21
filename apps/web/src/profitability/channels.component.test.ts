import type { Locator, Page } from "@playwright/test";
import type { ProductsSoldOnChannel, ShownChannel } from "../api/bindings.ts";
import {
  answerTheChannelsScreen,
  MARCHE,
  NOTHING_SOLD,
  ON_MARCHE,
  ON_MARCHE_WITHOUT_LABOUR,
  ON_MARCHE_WITHOUT_VAT,
  sidebarCountingChannels,
  THE_CHANNELS,
  TRAITEUR,
} from "../testing/channels-of-the-mockup.ts";
import { answerCommand, callsHandedBackTo, failCommand } from "../testing/command-answers.ts";
import { COUNTING_EVERY_PART, COUNTING_NO_LABOUR } from "../testing/counted-parts.ts";
import { checkScreen, expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples, on the fictional example data set: Marché and its five products as the core answers
// them on the set's today (the reference cases of CPT-14.9); the core is the test's, in the stage.

const mainOf = (page: Page) => page.getByRole("main");
const toolbarOf = (page: Page) => mainOf(page).locator(".ui-toolbar");
const channelChoice = (page: Page, name: string) =>
  mainOf(page).getByRole("radiogroup", { name: "Canal" }).getByRole("radio", { name });
const field = (page: Page, name: string) => mainOf(page).getByRole("textbox", { name });
const tableOf = (page: Page, channel: string) =>
  mainOf(page).getByRole("table", { name: `Produits vendus sur ${channel}` });
const rowsOf = (page: Page, channel: string) => tableOf(page, channel).locator("tbody tr");
const channelsEntry = (page: Page) =>
  page
    .getByRole("navigation", { name: "Navigation" })
    .getByRole("link")
    .filter({ has: page.getByText("Canaux", { exact: true }) });
const productsSection = (page: Page): Locator =>
  mainOf(page)
    .locator(".ui-section")
    .filter({
      has: page.locator(".ui-section-title", { hasText: "Produits vendus sur ce canal" }),
    });

/** The red of a rate under its target, `--bad` of the light appearance. */
const BAD = "rgb(176, 58, 11)";
/** The green of a rate at its target or above, `--good` of the light appearance. */
const GOOD = "rgb(25, 112, 77)";

/**
 * The text of each cell of a row, in the order of the columns, as the table draws them: the price
 * changed in place is the value of its field (CPT-13.10).
 */
async function cellsOf(rows: Locator): Promise<string[][]> {
  return await rows.evaluateAll((elements) =>
    elements.map((row) =>
      [...row.querySelectorAll("td")].map((cell) => {
        const input = cell.querySelector("input");
        const text = input === null ? (cell.textContent ?? "") : input.value;
        return text.replaceAll(" ", " ").trim();
      }),
    ),
  );
}

/** What a row of the answer of the core holds, as the table draws its cells. */
function cellsAnswered(sold: ProductsSoldOnChannel): string[][] {
  const plain = (text: string) => text.replaceAll(" ", " ");
  return sold.products.map(({ name, subtitleShown, packagingNamed, margin, ...cells }) =>
    [
      `${name}${subtitleShown}`,
      margin.priceShown,
      ...(sold.subjectToVat ? [margin.vatRateShown ?? ""] : []),
      packagingNamed === null ? margin.packagingShown : `${packagingNamed}${margin.packagingShown}`,
      margin.fullCostShown,
      cells.marginCellShown ?? "",
      cells.rateCellShown,
    ].map(plain),
  );
}

test("CPT-13.5 AC1: on the example data, Canaux opens on Marché with the four channels, its settings and its five products, the tart first, marked, at 11,9 % in red", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "default" });

  const main = mainOf(page);
  await expect(main.getByRole("heading", { level: 1 })).toHaveText("Canaux");
  await expect(toolbarOf(page)).toContainText("4 canaux de vente");
  await expect(main.getByRole("radiogroup", { name: "Canal" }).getByRole("radio")).toHaveText([
    "Salon de thé",
    "Commande",
    "Marché",
    "Événement",
  ]);
  await expect(channelChoice(page, "Marché")).toHaveAttribute("aria-checked", "true");
  await expect(toolbarOf(page).getByRole("button", { name: "Nouveau canal" })).toBeVisible();
  await expect(channelsEntry(page)).toHaveText("Canaux4");

  await expect(main.locator(".ui-content").getByRole("heading", { level: 2 })).toHaveText([
    "Réglages du canal Marché",
    "Produits vendus sur ce canal",
  ]);
  await expect(field(page, "Nom")).toHaveValue("Marché");
  await expect(field(page, "TVA par défaut")).toHaveValue("5,5 %");
  await expect(field(page, "Forfait par pièce")).toHaveValue("0,15 €");
  await expect(field(page, "Objectif de taux de marque")).toHaveValue("35 %");

  await expect(productsSection(page).locator(".ui-section-meta")).toHaveText(
    "5, dont 1 sous l'objectif",
  );
  await expect(tableOf(page, "Marché").locator("th")).toHaveText([
    "Produit",
    "Prix TTC",
    "TVA",
    "Emballage",
    "Coût complet",
    "Marge",
    "Taux de marque",
  ]);
  const rows = rowsOf(page, "Marché");
  await expect(rows).toHaveCount(5);
  expect(await cellsOf(rows)).toEqual(cellsAnswered(ON_MARCHE));
  await expect(rows.first()).toContainText("Tartelette citron meringuée");
  await expect(rows.first()).toHaveAttribute("data-flagged", "");
  await expect(mainOf(page).locator("tbody tr[data-flagged]")).toHaveCount(1);
  const tartRate = rows.first().locator(".ui-cell-figure");
  await expect(tartRate).toHaveText("11,9 %");
  await expect(tartRate).toHaveCSS("color", BAD);
  await expect(rows.nth(1).locator(".ui-cell-figure")).toHaveCSS("color", GOOD);
  await expect(
    productsSection(page).getByRole("button", {
      name: "Vendre une recette ou un article revendu sur ce canal",
    }),
  ).toBeVisible();
  await keepScreen(page);
});

test("CPT-13.5 AC2: a target of 45 % sent as typed brings the products the core answers under it to the top, marked in red; 100 % is refused on its field and the target stays 45 %", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "target-45" });
  const at45: ShownChannel = { ...MARCHE, targetMarginRate: "45 %", targetMarginRateValue: "45" };
  const lookAt = (name: string) => ON_MARCHE.products.find((sold) => sold.name === name);
  const under45 = ["Cookie chocolat noisette", "Financier noisette", "Flan vanille"];
  const answeredAt45: ProductsSoldOnChannel = {
    ...ON_MARCHE,
    productsShown: "5, dont 4 sous l'objectif",
    products: [...under45, "Tartelette citron meringuée", "Limonade 33 cl"].flatMap((name) => {
      const sold = lookAt(name);
      if (sold === undefined) {
        return [];
      }
      const isUnder = name !== "Limonade 33 cl";
      return [
        {
          ...sold,
          isToLookAt: isUnder,
          margin: { ...sold.margin, state: isUnder ? "under" : "reached" },
        },
      ];
    }),
  };
  const changed = answerCommand(page, {
    command: "changeChannel",
    arguments: [MARCHE.id, { targetMarginRate: "45 %" }],
    answer: at45,
  });
  answerCommand(page, {
    command: "listChannels",
    arguments: [],
    answer: {
      ...THE_CHANNELS,
      channels: THE_CHANNELS.channels.map((on) => (on.id === MARCHE.id ? at45 : on)),
    },
  });
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [MARCHE.id, COUNTING_EVERY_PART],
    answer: answeredAt45,
  });

  const target = field(page, "Objectif de taux de marque");
  await target.fill("45 %");
  await target.press("Enter");

  await expect.poll(() => changed.length).toBe(1);
  await expect(target).toHaveValue("45 %");
  await expect(productsSection(page).locator(".ui-section-meta")).toHaveText(
    "5, dont 4 sous l'objectif",
  );
  const rows = rowsOf(page, "Marché");
  expect(await cellsOf(rows)).toEqual(cellsAnswered(answeredAt45));
  for (const index of [0, 1, 2, 3]) {
    await expect(rows.nth(index)).toHaveAttribute("data-flagged", "");
    await expect(rows.nth(index).locator(".ui-cell-figure")).toHaveCSS("color", BAD);
  }
  await expect(rows.nth(4)).not.toHaveAttribute("data-flagged");
  await checkScreen(page);

  const productsRead = await callsHandedBackTo(page, "read_products_sold_on_channel");
  const refused = failCommand(page, {
    command: "changeChannel",
    arguments: [MARCHE.id, { targetMarginRate: "100 %" }],
    refusal: {
      kind: "invalid_input",
      message: "A target margin rate is below a hundred percent.",
      data: { field: "targetMarginRate", reason: "not_below_a_hundred" },
    },
  });
  await target.fill("100 %");
  await target.press("Enter");

  await expect(target).toHaveAttribute("aria-invalid", "true");
  await expect(target).toHaveAccessibleDescription("Écris un taux sous 100 %.");
  await expect(target).toHaveValue("100 %");
  expect(refused).toHaveLength(1);
  // Nothing changed: the products are not read again, the core keeping 45 %.
  expect(await callsHandedBackTo(page, "read_products_sold_on_channel")).toBe(productsRead);
  expect(await cellsOf(rows)).toEqual(cellsAnswered(answeredAt45));
  await keepScreen(page);
});

test("CPT-13.5 AC3: labour left out in Réglages, Canaux shows every full cost, margin and rate the core answers without labour, and finds it opened again", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "without-labour" });
  const rows = rowsOf(page, "Marché");
  await expect(rows).toHaveCount(5);
  // Réglages keeps labour left out, and the shell tells the main window.
  answerTheChannelsScreen(page, {
    preferences: { countedParts: COUNTING_NO_LABOUR, channelId: MARCHE.id },
  });

  await page.evaluate(() =>
    window.dispatchEvent(new Event("comptoir:station-preferences-changed")),
  );

  await expect(rows.first()).toContainText("Cookie chocolat noisette");
  expect(await cellsOf(rows)).toEqual(cellsAnswered(ON_MARCHE_WITHOUT_LABOUR));
  await expect(productsSection(page).locator(".ui-section-meta")).toHaveText("5");
  await expect(mainOf(page).locator("tbody tr[data-flagged]")).toHaveCount(0);
  await expect(mainOf(page).getByRole("radiogroup", { name: "Main d'oeuvre" })).toHaveCount(0);
  await checkScreen(page);

  await page.reload();
  await expect(rows.first()).toContainText("Cookie chocolat noisette");
  expect(await cellsOf(rows)).toEqual(cellsAnswered(ON_MARCHE_WITHOUT_LABOUR));
  await keepScreen(page);
});

/** Opens the sheet of Nouveau canal from the toolbar and types the name, focused as it opens. */
async function typedInTheSheet(page: Page, name: string): Promise<Locator> {
  await toolbarOf(page).getByRole("button", { name: "Nouveau canal" }).click();
  const sheet = page.getByRole("dialog", { name: "Nouveau canal" });
  const field = sheet.getByRole("textbox", { name: "Nom" });
  await expect(field).toBeFocused();
  await field.fill(name);
  return sheet;
}

test("CPT-13.5 AC4: Nouveau canal opens its sheet under the toolbar, its name focused, over Marché", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "new-channel" });

  const sheet = await typedInTheSheet(page, "Traiteur");

  await expect(sheet.getByRole("button", { name: "Annuler" })).toBeVisible();
  await expect(sheet.getByRole("button", { name: "Créer le canal" })).toBeVisible();
  await keepScreen(page);
});

test("CPT-13.5 AC4: Traiteur typed in the sheet of Nouveau canal and created joins the segmented control, chosen, its settings empty and its products aucun", async ({
  page,
}) => {
  answerTheChannelsScreen(page);
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "empty-channel" });
  const sheet = await typedInTheSheet(page, "Traiteur");

  const created = answerCommand(page, {
    command: "createChannel",
    arguments: [{ name: "Traiteur" }],
    answer: TRAITEUR,
  });
  const chosen = answerCommand(page, {
    command: "chooseChannel",
    arguments: [TRAITEUR.id],
    answer: {
      countedParts: { labour: true, energy: true, workshop: true },
      channelId: TRAITEUR.id,
    },
  });
  answerCommand(page, {
    command: "listChannels",
    arguments: [],
    answer: { channels: [...THE_CHANNELS.channels, TRAITEUR], countShown: "5 canaux de vente" },
  });
  answerCommand(page, {
    command: "readProductsSoldOnChannel",
    arguments: [TRAITEUR.id, COUNTING_EVERY_PART],
    answer: NOTHING_SOLD,
  });
  answerCommand(page, {
    command: "readSidebar",
    arguments: [],
    answer: sidebarCountingChannels("5"),
  });
  await sheet.getByRole("button", { name: "Créer le canal" }).click();

  await expect(sheet).toHaveCount(0);
  expect(created).toHaveLength(1);
  expect(chosen).toHaveLength(1);
  await expect(
    mainOf(page).getByRole("radiogroup", { name: "Canal" }).getByRole("radio"),
  ).toHaveText(["Salon de thé", "Commande", "Marché", "Événement", "Traiteur"]);
  await expect(channelChoice(page, "Traiteur")).toHaveAttribute("aria-checked", "true");
  await expect(toolbarOf(page)).toContainText("5 canaux de vente");
  await expect(channelsEntry(page)).toHaveText("Canaux5");
  await expect(mainOf(page).getByRole("heading", { level: 2 }).first()).toHaveText(
    "Réglages du canal Traiteur",
  );
  await expect(field(page, "Nom")).toHaveValue("Traiteur");
  for (const [setting, placeholder] of [
    ["TVA par défaut", "%"],
    ["Forfait par pièce", "0,00 €"],
    ["Objectif de taux de marque", "%"],
  ] as const) {
    await expect(field(page, setting)).toHaveValue("");
    await expect(field(page, setting)).toHaveAttribute("placeholder", placeholder);
  }
  await expect(productsSection(page).locator(".ui-section-meta")).toHaveText("aucun");
  await expect(mainOf(page).getByRole("table")).toHaveCount(0);
  await expect(mainOf(page).getByRole("radiogroup", { name: "Main d'oeuvre" })).toHaveCount(0);
  await expect(
    mainOf(page)
      .getByRole("list", { name: "Produits vendus sur Traiteur" })
      .getByRole("button", { name: "Vendre une recette ou un article revendu sur ce canal" }),
  ).toBeVisible();
  await keepScreen(page);
});

test("CPT-13.5 AC5: at a venue not subject to VAT, Canaux shows no VAT by default, no column TVA, Prix for Prix TTC, and the margins the core computes on the price typed", async ({
  page,
}) => {
  answerTheChannelsScreen(page, { sold: ON_MARCHE_WITHOUT_VAT });
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "without-vat" });

  await expect(field(page, "Nom")).toHaveValue("Marché");
  await expect(field(page, "TVA par défaut")).toHaveCount(0);
  await expect(field(page, "Forfait par pièce")).toHaveValue("0,15 €");
  await expect(field(page, "Objectif de taux de marque")).toHaveValue("35 %");
  await expect(tableOf(page, "Marché").locator("th")).toHaveText([
    "Produit",
    "Prix",
    "Emballage",
    "Coût complet",
    "Marge",
    "Taux de marque",
  ]);
  const rows = rowsOf(page, "Marché");
  expect(await cellsOf(rows)).toEqual(cellsAnswered(ON_MARCHE_WITHOUT_VAT));
  await expect(rows.first().locator(".ui-cell-figure")).toHaveText("16,5 %");
  await expect(rows.first().locator(".ui-cell-figure")).toHaveCSS("color", BAD);
  await keepScreen(page);
});

test("CPT-14: a station without a channel shows the empty state of Canaux, whose Nouveau canal opens the sheet, its name focused", async ({
  page,
}) => {
  answerTheChannelsScreen(page, {
    channels: { channels: [], countShown: "Aucun canal de vente" },
    preferences: { countedParts: COUNTING_EVERY_PART, channelId: null },
  });
  await openScreen(page, { screen: Screen.ProfitabilityChannels, state: "no-channel" });

  const empty = mainOf(page).locator(".ui-empty");
  await expect(empty.getByRole("heading", { level: 2 })).toHaveText("Pas encore de canal de vente");
  await expect(empty.locator(".ui-empty-text")).toHaveText(
    "Un canal est un endroit où tu vends, comme le salon de thé, la vente à emporter ou un marché : chaque recette y prend son prix et sa marge.",
  );
  await expect(empty.locator(".ui-badge")).toHaveCount(3);
  await keepScreen(page);

  await empty.getByRole("button", { name: "Nouveau canal" }).click();
  const sheet = page.getByRole("dialog", { name: "Nouveau canal" });
  await expect(sheet.getByRole("textbox", { name: "Nom" })).toBeFocused();
  await checkScreen(page);
});
