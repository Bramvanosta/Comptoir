import type { ReactElement } from "react";
import {
  ButtonSize,
  CopyIcon,
  EllipsisIcon,
  Menu,
  type MenuItem,
  MenuItemTone,
  PrinterIcon,
  Trash2Icon,
  TriggerLook,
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

/** The actions of a recipe with their keys, what removes last after its separator: an example. */
const KEYED_ACTIONS_OF_A_RECIPE: readonly MenuItem[] = [
  { value: "dupliquer", label: "Dupliquer", icon: CopyIcon, shortcut: "⌘D" },
  { value: "imprimer", label: "Imprimer la fiche", icon: PrinterIcon, shortcut: "⌘P" },
  {
    value: "supprimer",
    label: "Supprimer la recette",
    icon: Trash2Icon,
    tone: MenuItemTone.Danger,
    shortcut: "⌘⌫",
  },
];

/** The menu "…" of a recipe with the keys of its entries, as a context menu of macOS has them. */
export function KeyedMenuOfARecipe({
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
      items={KEYED_ACTIONS_OF_A_RECIPE}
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

/** The channels a list of recipes shows its margins on, the tea room chosen: an example. */
const CHANNELS: readonly MenuItem[] = [
  { value: "salon", label: "Salon de thé", isChecked: true },
  { value: "commande", label: "Commande" },
  { value: "marche", label: "Marché" },
];

export const MENU_VIEWS: readonly View[] = [
  { ...MENU, state: "rest", render: () => <MenuOfARecipe /> },
  // Opened with the keyboard: its first entry holds the focus.
  { ...MENU, state: "open", interaction: Interaction.Unfold, render: inItsRoom },
  // Its keys after each entry, what removes after a separator: Prune A's context menu.
  {
    ...MENU,
    state: "keys",
    interaction: Interaction.Unfold,
    render: () => (
      <div className="room-for-a-popup at-the-end">
        <KeyedMenuOfARecipe />
      </div>
    ),
  },
  // A pop-up that says what it chooses before the entry chosen (CPT-14.4): "Marge sur".
  {
    ...MENU,
    state: "pop-up-prefixed",
    render: () => (
      <Menu
        trigger={{
          look: TriggerLook.PopUp,
          prefix: "Marge sur",
          label: "Salon de thé",
          name: "Marge sur Salon de thé",
        }}
        isAlignedOnTheStart
        items={CHANNELS}
        onChoose={() => {}}
      />
    ),
  },
  // The entry that removes, reached with the keyboard.
  {
    ...MENU,
    state: "danger-highlighted",
    interaction: Interaction.UnfoldThenNext,
    render: inItsRoom,
  },
];
