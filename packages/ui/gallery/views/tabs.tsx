import type { ReactElement } from "react";
import {
  BotIcon,
  DatabaseIcon,
  SettingsIcon,
  type Tab,
  TabList,
  TabLook,
  TabPanel,
  Tabs,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const TABS = { component: "tabs", isFixture: false, interaction: Interaction.None } as const;

/** The tabs of Purchasing, as the mockup has them. */
export const PURCHASING: readonly Tab[] = [
  { value: "articles", label: "Articles" },
  { value: "fournisseurs", label: "Fournisseurs" },
];

/** Purchasing and its two panels, with the tab of the value chosen: an example. */
export function Purchasing({
  chosen,
  onValueChange,
}: {
  readonly chosen: string;
  readonly onValueChange?: (value: string) => void;
}): ReactElement {
  return (
    <Tabs defaultValue={chosen} {...(onValueChange === undefined ? {} : { onValueChange })}>
      <div className="column">
        <TabList label="Achats" tabs={PURCHASING} />
        <TabPanel value="articles">
          Les articles achetés, avec le prix de leur offre préférée.
        </TabPanel>
        <TabPanel value="fournisseurs">Les fournisseurs, avec le nombre de leurs offres.</TabPanel>
      </div>
    </Tabs>
  );
}

const purchasing = (chosen: string) => () => <Purchasing chosen={chosen} />;

/** The panes of the window Réglages, as the mockup has them: an example. */
const PANES: readonly Tab[] = [
  { value: "general", label: "Général", icon: SettingsIcon },
  { value: "donnees", label: "Données", icon: DatabaseIcon },
  { value: "assistant", label: "Assistant", icon: BotIcon },
];

const panes = (chosen: string) => () => (
  <Tabs defaultValue={chosen}>
    <TabList label="Réglages" tabs={PANES} look={TabLook.Toolbar} />
  </Tabs>
);

export const TABS_VIEWS: readonly View[] = [
  { ...TABS, state: "rest", render: purchasing("articles") },
  { ...TABS, state: "chosen", render: purchasing("fournisseurs") },
  {
    // A tab between two others, chosen: its frame has no edge of its own on either side.
    ...TABS,
    state: "three",
    render: () => (
      <Tabs defaultValue="semaine">
        <TabList
          label="Période"
          tabs={[
            { value: "jour", label: "Jour" },
            { value: "semaine", label: "Semaine" },
            { value: "mois", label: "Mois" },
          ]}
        />
      </Tabs>
    ),
  },
  // The first tab is not the chosen one, so that the pointer hovers a tab that is not chosen.
  { ...TABS, state: "hover", interaction: Interaction.Hover, render: purchasing("fournisseurs") },
  // The chosen tab is the first: Tab reaches the chosen tab of a list.
  { ...TABS, state: "focus", interaction: Interaction.Focus, render: purchasing("articles") },
  // The panes of a toolbar (CPT-25.28): the first chosen, the pointer on another, the focus.
  { ...TABS, state: "toolbar", render: panes("general") },
  { ...TABS, state: "toolbar-hover", interaction: Interaction.Hover, render: panes("donnees") },
  { ...TABS, state: "toolbar-focus", interaction: Interaction.Focus, render: panes("general") },
];
