import { expect, it } from "vitest";
import { BadgeColour } from "../badge/badge.tsx";
import { hueOfIcon, iconsOfTheGroup } from "./icon-grid.tsx";

it("CPT-25.18: the icons of a group of the catalogue come in its order, each with its name and its hue", () => {
  const icons = iconsOfTheGroup("Pâtisseries et viennoiseries");

  expect(icons.slice(0, 2)).toEqual([
    { key: "tartelette", name: "Tartelette", hue: "gold" },
    { key: "tarte", name: "Tarte", hue: "gold" },
  ]);
  expect(icons.map(({ key }) => key)).toContain("croissant");
  expect(icons.map(({ key }) => key)).not.toContain("citron");
  expect(iconsOfTheGroup("A group of no icon")).toEqual([]);
});

it("CPT-25.18: the hue of an icon is the catalogue's, or the one given for a key it does not hold", () => {
  expect(hueOfIcon("citron", BadgeColour.Grey)).toBe("gold");
  expect(hueOfIcon("an-icon-of-a-newer-version", BadgeColour.Grey)).toBe("grey");
});
