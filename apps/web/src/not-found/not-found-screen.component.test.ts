import { answerNoRecipe } from "../testing/recipes-answered.ts";
import { expect, keepScreen, openScreen, Screen, test } from "../testing/stage.ts";

test("a path the application has no screen for says so, with the way back to the home page", async ({
  page,
}) => {
  await openScreen(page, { screen: Screen.NotFound, state: "default" });

  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Page introuvable");
  await keepScreen(page);

  answerNoRecipe(page);
  await page.getByRole("link", { name: "Revenir à l'accueil" }).click();
  await expect(page.getByRole("heading", { level: 1 })).toHaveText("Recettes");
});

// The router decodes a path before it looks for its route, and its catch-all stops at a line
// break: these paths matched no route at all, and the page stayed blank.
for (const [name, path] of [
  ["an encoded line break", "/%0a"],
  ["an encoded line break inside", "/a%0Ab"],
  ["an encoded carriage return", "/a%0d"],
  ["an encoded line separator", "/%E2%80%A8"],
] as const) {
  test(`a path with ${name} is a path the application has no screen for, like any other`, async ({
    page,
  }) => {
    await openScreen(page, { screen: Screen.NotFound, state: "line-break", path });

    await expect(page.getByRole("heading", { level: 1 })).toHaveText("Page introuvable");
    expect(new URL(page.url()).pathname.toLowerCase()).toBe(path.toLowerCase());
  });
}
