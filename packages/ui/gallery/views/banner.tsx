import type { ReactElement } from "react";
import { Banner, type BannerClock } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const BANNER = { component: "banner", isFixture: false, interaction: Interaction.None } as const;

// A clock stopped at one time: the timed banner of a view never closes. An example date. A banner
// without a time looks the same: it has no view of its own.
const STOPPED: BannerClock = { now: () => new Date("2026-12-01T10:00:00Z") };
const EIGHT_SECONDS = 8;

const banner = (message: string) => (): ReactElement => (
  <div className="column for-a-banner">
    <Banner
      clock={STOPPED}
      seconds={EIGHT_SECONDS}
      message={message}
      action="Annuler"
      closeLabel="Fermer"
      onClose={() => {}}
    />
  </div>
);

const REMOVED_RECIPE = "Tarte au citron supprimée.";

export const BANNER_VIEWS: readonly View[] = [
  { ...BANNER, state: "rest", render: banner(REMOVED_RECIPE) },
  { ...BANNER, state: "hover", interaction: Interaction.Hover, render: banner(REMOVED_RECIPE) },
  { ...BANNER, state: "focus", interaction: Interaction.Focus, render: banner(REMOVED_RECIPE) },
  {
    // A message on two lines: the action and the close button stay at the end, in the middle of its height.
    ...BANNER,
    state: "long",
    render: banner("Le composant Crème citron est retiré de la tarte au citron."),
  },
];
