import { createElement } from "react";
import { describe, expect, it } from "vitest";
import { Area } from "../routes/areas.ts";
import { APPLICATION_SCREENS, type ApplicationScreen } from "../routes/screens.tsx";
import { areaAt, entriesWithAScreen } from "./navigation.ts";

/** A screen at a path, of an area or of none: what it shows does not count here. */
function screenAt(path: string, area?: Area): ApplicationScreen {
  const element = createElement("h1");
  return area === undefined ? { path, element } : { path, area, element };
}

// Examples of paths, which no screen of the application has.
const HOME = screenAt("/");
const PURCHASES = screenAt("/exemple-achats", Area.Purchasing);
const ARTICLE = screenAt("/exemple-achats/:id", Area.Purchasing);
const RECIPES = screenAt("/exemple-recettes", Area.Recipes);
const ACTIVITY = screenAt("/exemple-activite", Area.Activity);
const PROFITABILITY = screenAt("/exemple-rentabilite", Area.Profitability);
const FORECAST = screenAt("/exemple-previsionnel", Area.Forecast);

describe("the entries of the navigation", () => {
  it("are those of the areas that have a screen, and no other", () => {
    const entries = entriesWithAScreen([HOME, ACTIVITY, PURCHASES]);

    expect(entries.map((entry) => entry.area)).toEqual([Area.Purchasing, Area.Activity]);
  });

  it("are none while no screen has an area", () => {
    expect(entriesWithAScreen([HOME])).toEqual([]);
  });

  it("come in the order Recettes, Achats, Rentabilité, Prévisionnel, Activité, whatever the order of the screens", () => {
    const entries = entriesWithAScreen([
      ACTIVITY,
      FORECAST,
      PROFITABILITY,
      ARTICLE,
      PURCHASES,
      RECIPES,
    ]);

    expect(entries.map((entry) => entry.label)).toEqual([
      "navigation.recipes",
      "navigation.purchasing",
      "navigation.profitability",
      "navigation.forecast",
      "navigation.activity",
    ]);
  });
});

describe("the area of the screen shown", () => {
  const screens = [HOME, RECIPES, PURCHASES, ARTICLE, ACTIVITY];

  it.each([
    ["the screen of an area", "/exemple-activite", Area.Activity],
    ["a screen of an area at a path with a parameter", "/exemple-achats/42", Area.Purchasing],
    ["a screen of no area", "/", undefined],
    ["a path no screen has", "/exemple-inconnu", undefined],
  ])("is the area of %s", (_, path, area) => {
    expect(areaAt(screens, path)).toBe(area);
  });
});

describe("the screens of the application", () => {
  // A screen of an area added at another path than its entry's would show an entry that leads
  // nowhere. Holds nothing while no screen has an area, and holds each one added from then on.
  it("have a screen of its area at the path of every entry the navigation shows", () => {
    const screens = APPLICATION_SCREENS;

    for (const entry of entriesWithAScreen(screens)) {
      expect(areaAt(screens, entry.path), entry.path).toBe(entry.area);
    }
  });
});
