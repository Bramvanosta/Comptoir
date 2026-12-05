import type { ReactElement } from "react";
import { Trash2Icon, UndoBanner } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const BANNER = { component: "banner", isFixture: false, interaction: Interaction.None } as const;

const banner =
  (message: string, isFull = false) =>
  (): ReactElement => (
    <div className="column for-a-banner">
      <UndoBanner
        message={message}
        action="Annuler"
        closeLabel="Fermer"
        {...(isFull ? { icon: Trash2Icon, shortcut: "⌘Z" } : {})}
        onClose={() => {}}
      />
    </div>
  );

const REMOVED_RECIPE = "Tarte au citron supprimée.";

export const BANNER_VIEWS: readonly View[] = [
  { ...BANNER, state: "rest", render: banner(REMOVED_RECIPE) },
  // Prune A's banner whole: the bin of the removal and the shortcut of its undo.
  { ...BANNER, state: "undo", render: banner(REMOVED_RECIPE, true) },
  { ...BANNER, state: "hover", interaction: Interaction.Hover, render: banner(REMOVED_RECIPE) },
  { ...BANNER, state: "focus", interaction: Interaction.Focus, render: banner(REMOVED_RECIPE) },
  {
    // A message on two lines: the action and the close button stay at the end, in the middle of its height.
    ...BANNER,
    state: "long",
    render: banner("Le composant Crème citron est retiré de la tarte au citron."),
  },
];
