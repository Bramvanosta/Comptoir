import { readFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import type { PhotoGiven, PhotoReading, ReadingPhoto } from "../api/bindings.ts";
import { answerCommand } from "../testing/command-answers.ts";
import { boxOf } from "../testing/geometry.ts";
import { answerTheRecipes } from "../testing/recipes-answered.ts";
import { OF_THE_MOCKUP } from "../testing/recipes-of-the-mockup.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

// Examples: a fictional sheet, a lemon and poppy seed cake, photographed as a JPEG, and the
// readings the core answers for it (ia1.html, views 2 bis to 3 bis). No photo leaves the test.
const PHOTO = readFileSync(new URL("../testing/photos/fiche-cake.jpg", import.meta.url)).toString(
  "base64",
);
const FILE_NAME = "fiche-cake.jpg";
const PATH_CHOSEN = "/Users/exemple/Images/fiche-cake.heic";

const NONE: PhotoReading = { state: "none" };
const READING: PhotoReading = { state: "reading" };
const UNREACHABLE: PhotoReading = {
  state: "failed",
  reason: "provider_unreachable",
  shown: {
    title: "Pas de réseau.",
    hint: "La photo n'est pas partie. Rien n'a été lu ni créé.",
  },
};
const NOT_A_RECIPE: PhotoReading = {
  state: "failed",
  reason: "not_a_recipe",
  shown: {
    title: "Aucune recette sur cette photo.",
    hint: "Essaie une photo plus nette, la fiche à plat et bien éclairée.",
  },
};
const READY: ReadingPhoto = { name: FILE_NAME, jpeg: PHOTO };

const DROPPED: PhotoGiven = { kind: "bytes", base64: PHOTO, name: FILE_NAME };
const PASTED: PhotoGiven = { kind: "bytes", base64: PHOTO };
const CHOSEN: PhotoGiven = { kind: "path", path: PATH_CHOSEN };

/**
 * Opens the sheet of the photo over the list of the recipes of the mockup, the reading on, the core
 * holding `held` and the photo of a reading once made ready.
 */
async function openThePhoto(page: Page, state: string, held: PhotoReading = NONE): Promise<void> {
  answerTheRecipes(page, OF_THE_MOCKUP);
  answerCommand(page, {
    command: "readAssistantSettings",
    arguments: [],
    answer: { on: true, keyEnding: "7Qa2" },
  });
  answerCommand(page, { command: "readPhotoReading", arguments: [], answer: held });
  answerCommand(page, {
    command: "readReadingPhoto",
    arguments: [],
    answer: held.state === "none" ? null : READY,
  });
  await openScreen(page, { screen: Screen.RecipePhoto, state });
}

/** From now on, the reading started for `photo` answers `answer`, then reads where it stands as `then`. */
function readingOf(page: Page, photo: PhotoGiven, then: PhotoReading): readonly unknown[] {
  answerCommand(page, { command: "readPhotoReading", arguments: [], answer: then });
  answerCommand(page, { command: "readReadingPhoto", arguments: [], answer: READY });
  return answerCommand(page, { command: "startPhotoReading", arguments: [photo], answer: READING });
}

/** A file of the photo, carried by a transfer the page builds, as a drop or a paste carries it. */
async function sendThePhoto(page: Page, how: "drop" | "paste"): Promise<void> {
  await page.evaluate(
    ({ base64, name, how }) => {
      const bytes = Uint8Array.from(atob(base64), (letter) => letter.charCodeAt(0));
      const transfer = new DataTransfer();
      transfer.items.add(new File([bytes], name, { type: "image/jpeg" }));
      const event =
        how === "drop"
          ? new DragEvent("drop", { dataTransfer: transfer, bubbles: true, cancelable: true })
          : new ClipboardEvent("paste", {
              clipboardData: transfer,
              bubbles: true,
              cancelable: true,
            });
      document.body.dispatchEvent(event);
    },
    { base64: PHOTO, name: how === "drop" ? FILE_NAME : "image.jpg", how },
  );
}

const readingSaid = (page: Page) => page.getByRole("status").filter({ hasText: "Lecture" });

test("CPT-24.8: the screen of the photo says where to drop, paste or choose it, and what leaves the Mac", async ({
  page,
}) => {
  await openThePhoto(page, "choose");

  await expect(
    page.getByRole("dialog", { name: "Nouvelle recette depuis une photo" }),
  ).toBeVisible();
  await expect(page.getByRole("heading", { name: "Dépose la photo de la fiche" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Choisir une photo…" })).toBeVisible();
  await expect(page.getByText("partent chez Anthropic pour la lecture")).toBeVisible();
  await keepScreen(page);
});

test("CPT-24.8 AC2: a photo dropped is sent to the core with its name, and shows while its sheet is read", async ({
  page,
}) => {
  await openThePhoto(page, "reading");
  const started = readingOf(page, DROPPED, READING);

  await sendThePhoto(page, "drop");

  await expect(readingSaid(page)).toContainText("Lecture de la fiche…");
  await expect(page.getByRole("img", { name: "La photo de la fiche" })).toBeVisible();
  await expect(page.getByText(FILE_NAME)).toBeVisible();
  expect(started).toEqual([[DROPPED]]);
  await keepScreen(page);
});

test("Recette rc.5, entry 15: the photo stands on the top of what the reading says, its name under it", async ({
  page,
}) => {
  await openThePhoto(page, "name-under");
  readingOf(page, DROPPED, READING);

  await sendThePhoto(page, "drop");

  await expect(readingSaid(page)).toContainText("Lecture de la fiche…");
  const [paper, name, state] = await Promise.all([
    boxOf(page.locator(".photo-sheet-paper")),
    boxOf(page.getByText(FILE_NAME)),
    boxOf(page.locator(".photo-reading > :last-child")),
  ]);
  // The paper is turned a little: its box stands a few points above its top.
  expect(Math.abs(paper.y - state.y)).toBeLessThanOrEqual(3);
  expect(name.y).toBeGreaterThan(paper.y + paper.height - 3);
  await keepScreen(page);
});

test("CPT-24.8 AC2: a photo pasted with ⌘V is sent to the core without a name, and said pasted", async ({
  page,
}) => {
  await openThePhoto(page, "pasted");
  const started = readingOf(page, PASTED, READING);
  answerCommand(page, {
    command: "readReadingPhoto",
    arguments: [],
    answer: { name: null, jpeg: PHOTO },
  });

  await sendThePhoto(page, "paste");

  await expect(readingSaid(page)).toContainText("Lecture de la fiche…");
  await expect(page.getByText("Photo collée")).toBeVisible();
  expect(started).toEqual([[PASTED]]);
});

test("CPT-24.8 AC2: a photo chosen in the open panel is sent to the core by its path", async ({
  page,
}) => {
  await openThePhoto(page, "chosen");
  answerCommand(page, { command: "chooseRecipePhoto", arguments: [], answer: PATH_CHOSEN });
  const started = readingOf(page, CHOSEN, READING);

  await page.getByRole("button", { name: "Choisir une photo…" }).click();

  await expect(readingSaid(page)).toContainText("Lecture de la fiche…");
  expect(started).toEqual([[CHOSEN]]);
});

test("CPT-24.8 AC2: a choice the open panel ends without a photo leaves the screen as it was", async ({
  page,
}) => {
  await openThePhoto(page, "chosen-none");
  answerCommand(page, { command: "chooseRecipePhoto", arguments: [], answer: null });

  await page.getByRole("button", { name: "Choisir une photo…" }).click();

  await expect(page.getByRole("heading", { name: "Dépose la photo de la fiche" })).toBeVisible();
});

for (const failed of [UNREACHABLE, NOT_A_RECIPE]) {
  if (failed.state !== "failed") {
    continue;
  }
  test(`CPT-24.8 AC3: a reading that fails as ${failed.reason} is said in the core's words, with a new try or another photo`, async ({
    page,
  }) => {
    await openThePhoto(page, `failed-${failed.reason}`);
    const started = readingOf(page, DROPPED, failed);

    await sendThePhoto(page, "drop");

    await expect(page.getByText(failed.shown.title)).toBeVisible();
    await expect(page.getByText(failed.shown.hint)).toBeVisible();
    await expect(page.getByRole("button", { name: "Choisir une autre photo…" })).toBeVisible();
    if (failed === UNREACHABLE) {
      await keepScreen(page);
    }
    await page.getByRole("button", { name: "Réessayer" }).click();
    await expect.poll(() => started.length).toBe(2);
    expect(started).toEqual([[DROPPED], [DROPPED]]);
  });
}

test("CPT-24.8 AC3: Choisir une autre photo… opens the open panel and reads the photo chosen", async ({
  page,
}) => {
  await openThePhoto(page, "another", UNREACHABLE);
  answerCommand(page, { command: "chooseRecipePhoto", arguments: [], answer: PATH_CHOSEN });
  const started = readingOf(page, CHOSEN, READING);

  await page.getByRole("button", { name: "Choisir une autre photo…" }).click();

  await expect(readingSaid(page)).toContainText("Lecture de la fiche…");
  expect(started).toEqual([[CHOSEN]]);
});

test("CPT-24.8: the screen opened again shows the reading the core holds, without a new try for a photo it did not send", async ({
  page,
}) => {
  await openThePhoto(page, "held", UNREACHABLE);

  await expect(page.getByText("Pas de réseau.")).toBeVisible();
  await expect(page.getByRole("img", { name: "La photo de la fiche" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Réessayer" })).toHaveCount(0);
});

for (const how of ["Annuler", "Escape"] as const) {
  test(`CPT-24.8 AC4, CPT-25.23: ${how} cancels the reading in the core, and the list of recipes shows, the focus on Nouvelle recette`, async ({
    page,
  }) => {
    await openThePhoto(page, `cancelled-${how.toLowerCase()}`, READING);
    const cancelled = answerCommand(page, {
      command: "cancelPhotoReading",
      arguments: [],
      answer: NONE,
    });

    if (how === "Annuler") {
      await page.getByRole("button", { name: "Annuler" }).click();
    } else {
      await page.keyboard.press("Escape");
    }

    await expect(page.getByRole("dialog")).toHaveCount(0);
    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
    await expect(page.getByRole("button", { name: "Nouvelle recette" })).toBeFocused();
    expect(cancelled).toHaveLength(1);
  });
}
