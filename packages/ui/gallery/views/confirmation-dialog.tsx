import Trash2Icon from "lucide-react/icons/trash-2";
import type { ReactElement } from "react";
import { ButtonVariant, ConfirmationDialog } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const DIALOG = { component: "dialog", isFixture: false, interaction: Interaction.None } as const;

/** The deletion of a recipe, confirmed first: an example. */
export function DeletionOfARecipe({
  onConfirm = () => {},
}: {
  readonly onConfirm?: () => void;
}): ReactElement {
  return (
    <ConfirmationDialog
      trigger={{ label: "Supprimer la recette", icon: Trash2Icon, variant: ButtonVariant.Danger }}
      title="Supprimer la recette ?"
      sentence="La tarte au citron sera retirée de la carte et de la liste des recettes."
      confirmLabel="Supprimer"
      cancelLabel="Garder la recette"
      isDestructive
      onConfirm={onConfirm}
    />
  );
}

/** The duplication of a recipe, confirmed first: an example of a confirmation that removes nothing. */
function DuplicationOfARecipe(): ReactElement {
  return (
    <ConfirmationDialog
      trigger={{ label: "Dupliquer" }}
      title="Dupliquer la recette ?"
      sentence="Une copie de la tarte au citron s'ouvrira en édition."
      confirmLabel="Dupliquer"
      cancelLabel="Annuler"
      onConfirm={() => {}}
    />
  );
}

// The dialog is drawn in the middle of the window, over the page: the view covers the window, so
// that its screenshot holds the dialog and the backdrop.
const overTheWindow = (dialog: ReactElement) => () => (
  <div className="room-for-a-dialog">{dialog}</div>
);

/**
 * The deletion of a recipe beside a band the page stacks over its content, as a sticky header or the
 * proposals of a field are: the dialog and its backdrop are drawn over the band.
 */
function DeletionBesideAStackedBand(): ReactElement {
  return (
    <div className="room-for-a-dialog">
      <DeletionOfARecipe />
      <p className="stacked-band">Un bandeau que la page pose au-dessus de son contenu.</p>
    </div>
  );
}

export const DIALOG_VIEWS: readonly View[] = [
  { ...DIALOG, state: "rest", render: () => <DeletionOfARecipe /> },
  // Opened with the keyboard: the cancel holds the focus.
  {
    ...DIALOG,
    state: "destructive",
    interaction: Interaction.Unfold,
    render: overTheWindow(<DeletionOfARecipe />),
  },
  // Opened with the keyboard: the confirming action holds the focus.
  {
    ...DIALOG,
    state: "confirm",
    interaction: Interaction.Unfold,
    render: overTheWindow(<DuplicationOfARecipe />),
  },
  // Opened over a band the page stacks: the backdrop dims it, the dialog is over it.
  {
    ...DIALOG,
    state: "stacked",
    interaction: Interaction.Unfold,
    render: () => <DeletionBesideAStackedBand />,
  },
];
