import { type ReactElement, useState } from "react";
import { BadgeColour, iconOf, type ToggleChip, ToggleChips } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const TOGGLE_CHIPS = { component: "toggle-chips", isFixture: false } as const;

// Examples, on the fictional pastry shop: four of the fourteen allergens of an article, two of
// them on as in the sheet "Modifier" of the chocolat noir 64 % (CPT-26.4), and the cereals of its
// gluten, which have no icon.
const ALLERGENS: readonly ToggleChip[] = [
  { value: "gluten", label: "Gluten", badge: { colour: BadgeColour.Amber, icon: iconOf("wheat") } },
  { value: "eggs", label: "Œufs", badge: { colour: BadgeColour.Amber, icon: iconOf("egg") } },
  { value: "soybeans", label: "Soja", badge: { colour: BadgeColour.Amber, icon: iconOf("bean") } },
  { value: "milk", label: "Lait", badge: { colour: BadgeColour.Amber, icon: iconOf("milk") } },
];

const CEREALS: readonly ToggleChip[] = [
  { value: "wheat", label: "Blé" },
  { value: "rye", label: "Seigle" },
  { value: "barley", label: "Orge" },
];

/** Chips their owner keeps on or off, as a form holds what was chosen. */
function Held({
  label,
  chips,
  on,
}: {
  readonly label: string;
  readonly chips: readonly ToggleChip[];
  readonly on: readonly string[];
}): ReactElement {
  const [values, setValues] = useState(on);
  return <ToggleChips label={label} chips={chips} values={values} onValuesChange={setValues} />;
}

const allergens = () => <Held label="Allergènes" chips={ALLERGENS} on={["soybeans", "milk"]} />;

export const TOGGLE_CHIPS_VIEWS: readonly View[] = [
  { ...TOGGLE_CHIPS, state: "rest", interaction: Interaction.None, render: allergens },
  {
    ...TOGGLE_CHIPS,
    state: "plain",
    interaction: Interaction.None,
    render: () => <Held label="Céréales du gluten" chips={CEREALS} on={["wheat"]} />,
  },
  // The first chip is off, so that the pointer hovers a chip that is off.
  { ...TOGGLE_CHIPS, state: "hover", interaction: Interaction.Hover, render: allergens },
  { ...TOGGLE_CHIPS, state: "focus", interaction: Interaction.Focus, render: allergens },
];
