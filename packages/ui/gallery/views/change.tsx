import {
  BadgeColour,
  BadgeSize,
  Change,
  ChangeTone,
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
// removed; and the price of a line of an invoice (CPT-29.7) that rises, in the bad tone, and one
// that falls, in the good tone.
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
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon, size: BadgeSize.Line }}
            title="Hausse"
            subtitle="Laiterie exemple"
          >
            <Change before="9,40 €" after="9,60 €" tone={ChangeTone.Bad} />
          </ListRow>
          <ListRow
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon, size: BadgeSize.Line }}
            title="Baisse"
            subtitle="Grossiste exemple"
          >
            <Change before="9,10 €" after="8,90 €" tone={ChangeTone.Good} />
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
  // In the width of the inspector, each title keeps the width it needs: a change beside its title
  // while both hold on one line, else under it at the end of the row (acceptance of 0.3.0-rc.2,
  // CPT-34).
  {
    ...CHANGE,
    state: "wrapping",
    render: () => (
      <div className="as-wide-as-an-inspector">
        <List label="Le changement">
          <ListRow
            badge={{ colour: BadgeColour.Slate, icon: TruckIcon, size: BadgeSize.Line }}
            title="Prix"
            subtitle="Laiterie exemple"
            isEndWrapping
          >
            <Change before="9,40 €" after="9,70 €" />
          </ListRow>
          <ListRow
            badge={{ colour: BadgeColour.Lavender, icon: LeafIcon, size: BadgeSize.Line }}
            title="bicarbonate alimentaire"
            subtitle="quantité"
            isEndWrapping
          >
            <Change before="4 g" after="5 g" />
          </ListRow>
          <ListRow title="Nom" isEndWrapping>
            <Change before="Tarte citron" after="Tartelette citron" />
          </ListRow>
        </List>
      </div>
    ),
  },
];
