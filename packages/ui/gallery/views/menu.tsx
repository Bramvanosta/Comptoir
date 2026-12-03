import type { ReactElement } from "react";
import {
  ButtonSize,
  CopyIcon,
  EllipsisIcon,
  Menu,
  type MenuItem,
  MenuItemTone,
  Trash2Icon,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const MENU = { component: "menu", isFixture: false, interaction: Interaction.None } as const;

/** The actions of a recipe, as the mockup has them. */
const ACTIONS_OF_A_RECIPE: readonly MenuItem[] = [
  { value: "dupliquer", label: "Dupliquer", icon: CopyIcon },
  {
    value: "supprimer",
    label: "Supprimer la recette",
    icon: Trash2Icon,
    tone: MenuItemTone.Danger,
  },
];

/** The menu "…" of a recipe: an example. */
export function MenuOfARecipe({
  onChoose = () => {},
}: {
  readonly onChoose?: (value: string) => void;
}): ReactElement {
  return (
    <Menu
      trigger={{
        label: "Autres actions",
        icon: EllipsisIcon,
        isLabelHidden: true,
        size: ButtonSize.Small,
      }}
      items={ACTIONS_OF_A_RECIPE}
      onChoose={onChoose}
    />
  );
}

// The menu drops under its trigger, aligned on its right edge: the view keeps room for it on the
// left and below, so that its screenshot holds the menu.
const inItsRoom = () => (
  <div className="room-for-a-popup at-the-end">
    <MenuOfARecipe />
  </div>
);

export const MENU_VIEWS: readonly View[] = [
  { ...MENU, state: "rest", render: () => <MenuOfARecipe /> },
  // Opened with the keyboard: its first entry holds the focus.
  { ...MENU, state: "open", interaction: Interaction.Unfold, render: inItsRoom },
  // The entry that removes, reached with the keyboard.
  {
    ...MENU,
    state: "danger-highlighted",
    interaction: Interaction.UnfoldThenNext,
    render: inItsRoom,
  },
];
