import { readFile } from "node:fs/promises";
import type { Page } from "@playwright/test";
import { expect, test } from "./testing/example-data.ts";
import { checkAndKeepScreen } from "./testing/screen.ts";

// The journey of a recipe read from a photo (CPT-24.9 AC5), on the example data and the shell of
// the journeys: its key kept in memory and checked without the provider, its reading of a photo a
// fake that reads the fictional sheet of the mockup, a lemon and poppy seed cake, in 400 ms. No
// photo leaves the test, no key is real, and Anthropic's API is never asked.

const KEY = "sk-ant-exemple-0000000000000000000000000000";
const PHOTO = new URL("../src/testing/photos/fiche-cake.jpg", import.meta.url);

/** Drops the photo on the window, as a file dragged from the Finder is dropped. */
async function dropThePhoto(page: Page): Promise<void> {
  const base64 = (await readFile(PHOTO)).toString("base64");
  await page.evaluate((photo) => {
    const bytes = Uint8Array.from(atob(photo), (letter) => letter.charCodeAt(0));
    const transfer = new DataTransfer();
    transfer.items.add(new File([bytes], "fiche-cake.jpg", { type: "image/jpeg" }));
    document.body.dispatchEvent(
      new DragEvent("drop", { dataTransfer: transfer, bubbles: true, cancelable: true }),
    );
  }, base64);
}

test("CPT-24.9 AC5: a photo dropped is read into a draft, corrected and created, its new articles and its entries from a photo kept", async ({
  page,
  exampleStation,
}) => {
  // The key is saved in the window Réglages, its pane Assistant (CPT-25.28), then the main
  // window opens on Recettes.
  await page.goto(exampleStation.address("/reglages"));
  await page.getByRole("tab", { name: "Assistant" }).click();
  await page.getByRole("switch", { name: "Lecture par IA" }).click();
  await page.getByLabel("Clé API Anthropic").fill(KEY);
  await page.getByRole("button", { name: "Enregistrer la clé" }).click();
  await expect(page.getByText("se termine par", { exact: false })).toBeVisible();

  await page.goto(exampleStation.address("/"));
  // The list read first, so that its toolbar, drawn again once it is read, keeps the menu open.
  await expect(page.getByRole("list", { name: "Bases", exact: true })).toBeVisible();
  await page.getByRole("button", { name: "Nouvelle recette" }).click();
  await page.getByRole("menuitem", { name: /Depuis une photo/u }).click();
  await expect(page.getByRole("heading", { name: "Dépose la photo de la fiche" })).toBeVisible();

  await dropThePhoto(page);
  await expect(page.getByRole("textbox", { name: "Nom", exact: true })).toHaveValue(
    "Cake citron pavot",
  );
  const toReview = page.getByRole("status").filter({ hasText: "à revoir" });
  await expect(toReview).toContainText("2 lignes à revoir.");
  await checkAndKeepScreen(page, { screen: "recipe-photo", state: "journey-draft" });

  await page.getByRole("textbox", { name: "Quantité de Levure chimique" }).fill("11");
  await page.getByRole("button", { name: "Laisser la ligne Ligne illisible" }).click();
  await expect(toReview).toHaveCount(0);
  await page.getByRole("button", { name: "Créer la recette" }).last().click();

  await expect(page.getByRole("heading", { level: 1 })).toHaveAccessibleName("Cake citron pavot");
  const banner = page.getByText("Recette créée depuis la photo");
  await expect(banner).toContainText("Levure chimique");
  await expect(page.getByRole("button", { name: "Voir les articles" })).toBeVisible();
  await checkAndKeepScreen(page, { screen: "recipe-editing", state: "journey-from-a-photo" });

  await page.getByRole("navigation").getByRole("link", { name: "Activité" }).first().click();
  // The creation is one write (CPT-16.16): one line told by the recipe, from a photo, which counts
  // the new articles, the components and the steps written with it.
  const created = page
    .getByRole("main")
    .getByRole("listitem")
    .filter({ hasText: "Ce poste a créé la recette Cake citron pavot" });
  await expect(created).toHaveCount(1);
  await expect(created).toContainText(
    /Depuis une photo\. Rendement\s:\s2 cakes\. 2 articles, 7 composants, 4 étapes\./u,
  );
});
