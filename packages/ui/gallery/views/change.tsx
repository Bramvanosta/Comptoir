import {
  BadgeColour,
  BadgeSize,
  Change,
  LeafIcon,
  List,
  ListRow,
  TruckIcon,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const CHANGE = {
  component: "change",
  isFixture: false,
  interaction: Interaction.None,
  holdsNoControl: true,
} as const;

// Examples, on the fictional pastry shop: the change of a write as the inspector of Activité shows
// it (CPT-16.13), a price before and after, a quantity before and after, a value created and one
// removed.
export const CHANGE_VIEWS: readonly View[] = [
  {
    ...CHANGE,
    state: "values",
    render: () => (
      <div className="content">
        <List label="Le changement">
          <ListRow
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon, size: BadgeSize.Line }}
            title="Prix"
            subtitle="Laiterie exemple"
          >
            <Change before="9,40 €" after="9,70 €" />
          </ListRow>
          <ListRow
            badge={{ colour: BadgeColour.Lavender, icon: LeafIcon, size: BadgeSize.Line }}
            title="Crème citron"
            subtitle="quantité"
          >
            <Change before="550 g" after="600 g" />
          </ListRow>
          <ListRow title="Quantité" subtitle="créée">
            <Change after="120 g" />
          </ListRow>
          <ListRow title="Note" subtitle="retirée">
            <Change before="pour les moules" />
          </ListRow>
        </List>
      </div>
    ),
  },
];
