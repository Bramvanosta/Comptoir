import { renderToStaticMarkup } from "react-dom/server";
import { expect, it } from "vitest";
import { BadgeColour } from "../badge/badge.tsx";
import { iconOf } from "../icons.tsx";
import { EmptyState, RecipeCard } from "./cards.tsx";

// Examples, on a fictional case.
const TriangleAlertIcon = iconOf("triangle-alert");

it("an empty state without a sentence draws no paragraph under its title", () => {
  const markup = renderToStaticMarkup(
    <EmptyState
      marks={[{ colour: BadgeColour.Red, icon: TriangleAlertIcon }]}
      title="Les recettes n'ont pas pu être chargées"
    />,
  );

  expect(markup).toContain("Les recettes n&#x27;ont pas pu être chargées</h2>");
  expect(markup).not.toMatch(/<p[ >]/u);
});

it("a recipe card writes its unit as it is given, the slash included", () => {
  const markup = renderToStaticMarkup(
    <RecipeCard
      colour={BadgeColour.Gold}
      name="Flan exemple"
      batch="8 parts"
      cost="0,62 €"
      per="/ part"
    />,
  );

  expect(markup).toContain("<b>0,62 €</b><span>/ part</span>");
});
