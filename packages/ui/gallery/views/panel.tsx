import { Button, ButtonSize, ButtonVariant, Field, Panel, Tag } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const PANEL = { component: "panel", isFixture: false, interaction: Interaction.None } as const;

// A field reached with Tab has its text selected, in a colour that is the system's and not a
// token's: the name is empty where the view shows the focus, so that nothing is selected.
const supplier = (name: string) => () => (
  <div className="column">
    <Panel title="Grossiste exemple">
      <Field label="Nom" defaultValue={name} />
      <Field label="Note" defaultValue="Livraison le mardi et le vendredi" />
      <Button variant={ButtonVariant.Primary}>Enregistrer</Button>
    </Panel>
  </div>
);

export const PANEL_VIEWS: readonly View[] = [
  {
    ...PANEL,
    state: "plain",
    holdsNoControl: true,
    render: () => (
      <div className="column">
        <Panel>Un fournisseur est un nom et une note.</Panel>
      </div>
    ),
  },
  { ...PANEL, state: "titled", render: supplier("Grossiste exemple") },
  {
    ...PANEL,
    state: "actions",
    render: () => (
      <div className="column">
        <Panel
          title="Fournisseurs"
          actions={<Button size={ButtonSize.Small}>Nouveau fournisseur</Button>}
        >
          <span>
            Grossiste exemple <Tag>4 offres</Tag>
          </span>
          <span>
            Laiterie exemple <Tag>1 offre</Tag>
          </span>
        </Panel>
      </div>
    ),
  },
  {
    ...PANEL,
    state: "flush",
    holdsNoControl: true,
    render: () => (
      <div className="column">
        <Panel title="Fournisseurs" isFlush>
          <ul className="rows">
            <li>Grossiste exemple</li>
            <li>Laiterie exemple</li>
            <li>Minoterie exemple</li>
          </ul>
        </Panel>
      </div>
    ),
  },
  // The ring of a control against the edge of the body of a panel, which the panel must not cut.
  { ...PANEL, state: "focus-inside", interaction: Interaction.Focus, render: supplier("") },
];
