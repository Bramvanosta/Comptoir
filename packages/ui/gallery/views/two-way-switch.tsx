import { type ReactElement, useState } from "react";
import {
  iconOf,
  Segmented,
  SegmentedSize,
  type SwitchOption,
  TwoWaySwitch,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const TWO_WAY_SWITCH = {
  component: "two-way-switch",
  isFixture: false,
  interaction: Interaction.None,
} as const;

/** The two modes of a recipe, as the mockup has them. */
export const MODES: readonly [SwitchOption, SwitchOption] = [
  { value: "fiche", label: "Fiche technique" },
  { value: "edition", label: "Édition" },
];

/** The mode switch of a recipe, with the mode of the value chosen. */
export function Mode({ chosen }: { readonly chosen: string }): ReactElement {
  return <TwoWaySwitch label="Mode" options={MODES} defaultValue={chosen} />;
}

const mode = (chosen: string) => () => <Mode chosen={chosen} />;

export const TWO_WAY_SWITCH_VIEWS: readonly View[] = [
  { ...TWO_WAY_SWITCH, state: "rest", render: mode("fiche") },
  { ...TWO_WAY_SWITCH, state: "chosen", render: mode("edition") },
  // The first way is not the chosen one, so that the pointer hovers a way that is not chosen.
  {
    ...TWO_WAY_SWITCH,
    state: "hover",
    interaction: Interaction.Hover,
    render: mode("edition"),
  },
  // The chosen way is the first: Tab reaches the chosen radio of a group.
  { ...TWO_WAY_SWITCH, state: "focus", interaction: Interaction.Focus, render: mode("fiche") },
];

const VIEWS_OF_A_LIST: readonly SwitchOption[] = [
  { value: "cartes", label: "Cartes", icon: iconOf("layers") },
  { value: "liste", label: "Liste", icon: iconOf("list-ordered") },
  { value: "tableau", label: "Tableau", icon: iconOf("file-text") },
];

// Examples, on a fictional case: a segmented control of three ways, with icons, at both sizes.
export const SEGMENTED_VIEWS: readonly View[] = [
  {
    component: "segmented",
    isFixture: false,
    interaction: Interaction.None,
    state: "three",
    render: () => (
      <div className="row">
        <Segmented label="Affichage" options={VIEWS_OF_A_LIST} defaultValue="liste" />
        <Segmented
          label="Affichage"
          options={VIEWS_OF_A_LIST}
          defaultValue="cartes"
          size={SegmentedSize.Small}
        />
      </div>
    ),
  },
  // A way chosen from the menu its segment opens (CPT-29.9): "Période", its month chosen.
  {
    component: "segmented",
    isFixture: false,
    interaction: Interaction.None,
    state: "with-menu",
    render: () => <Period />,
  },
  // Its menu opened with the keyboard, on the month checked.
  {
    component: "segmented",
    isFixture: false,
    interaction: Interaction.Unfold,
    state: "with-menu-open",
    render: () => (
      <div className="room-for-a-popup">
        <Period />
      </div>
    ),
  },
];

// Examples, on a fictional case: the periods of a spending, the first chosen from the months.
const MONTHS = ["Septembre", "Octobre", "Novembre"];

/** "Période", the month chosen from the menu of its first way, the others chosen at once. */
function Period(): ReactElement {
  const [period, setPeriod] = useState("month");
  const [month, setMonth] = useState("Novembre");
  return (
    <Segmented
      label="Période"
      value={period}
      onValueChange={setPeriod}
      options={[
        {
          value: "month",
          label: month,
          menu: {
            name: `Mois : ${month}`,
            items: MONTHS.map((one) => ({
              value: one,
              label: one,
              isChecked: period === "month" && one === month,
            })),
            onChoose: (chosen) => {
              setMonth(chosen);
              setPeriod("month");
            },
          },
        },
        { value: "three", label: "3 mois" },
        { value: "twelve", label: "12 mois" },
      ]}
    />
  );
}
