import CitrusIcon from "lucide-react/icons/citrus";
import CookieIcon from "lucide-react/icons/cookie";
import LayersIcon from "lucide-react/icons/layers";
import TriangleAlertIcon from "lucide-react/icons/triangle-alert";
import type { ReactElement } from "react";
import { BadgeColour, type FilterChip, FilterChips } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const FILTER_CHIPS = {
  component: "filter-chips",
  isFixture: false,
  interaction: Interaction.None,
} as const;

/** The categories of the recipes of the example, with the recipes to complete. */
export const CATEGORIES: readonly FilterChip[] = [
  { value: "toutes", label: "Toutes", count: "10" },
  {
    value: "a-completer",
    label: "À compléter",
    count: "1",
    badge: { colour: BadgeColour.Incomplete, icon: TriangleAlertIcon },
  },
  {
    value: "tartes",
    label: "Tartes et flans",
    count: "2",
    badge: { colour: BadgeColour.CatGold, icon: CitrusIcon },
  },
  {
    value: "biscuits",
    label: "Biscuits",
    count: "2",
    badge: { colour: BadgeColour.CatAmber, icon: CookieIcon },
  },
  {
    value: "bases",
    label: "Bases",
    count: "4",
    badge: { colour: BadgeColour.CatLavender, icon: LayersIcon },
  },
];

/** The filter of the recipes by category, with the chip of the value chosen. */
export function Categories({ chosen }: { readonly chosen: string }): ReactElement {
  return <FilterChips label="Catégorie" chips={CATEGORIES} defaultValue={chosen} />;
}

const categories = (chosen: string) => () => <Categories chosen={chosen} />;

export const FILTER_CHIPS_VIEWS: readonly View[] = [
  { ...FILTER_CHIPS, state: "rest", render: categories("toutes") },
  { ...FILTER_CHIPS, state: "chosen", render: categories("tartes") },
  {
    // Chips with neither a badge nor a count.
    ...FILTER_CHIPS,
    state: "plain",
    render: () => (
      <FilterChips
        label="Unité"
        chips={[
          { value: "toutes", label: "Toutes" },
          { value: "grammes", label: "En grammes" },
          { value: "pieces", label: "En pièces" },
        ]}
        defaultValue="toutes"
      />
    ),
  },
  // The first chip is not the chosen one, so that the pointer hovers a chip that is not chosen.
  { ...FILTER_CHIPS, state: "hover", interaction: Interaction.Hover, render: categories("tartes") },
  // The chosen chip is the first: Tab reaches the chosen chip of a group.
  { ...FILTER_CHIPS, state: "focus", interaction: Interaction.Focus, render: categories("toutes") },
];
