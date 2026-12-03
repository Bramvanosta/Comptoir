import CitrusIcon from "lucide-react/icons/citrus";
import type { ReactElement } from "react";
import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  Field,
  FieldType,
  Popover,
  PointTone,
  TriggerLook,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const POPOVER = { component: "popover", isFixture: false, interaction: Interaction.None } as const;

/**
 * The chip of the category of a recipe and what it opens: a form for a new category, as a screen
 * would fill it. An example.
 */
export function CategoryOfARecipe(): ReactElement {
  return (
    <Popover
      trigger={{
        look: TriggerLook.Chip,
        label: "Tartes et flans",
        badge: { colour: BadgeColour.CatGold, icon: CitrusIcon },
      }}
      label="Catégorie de la recette"
    >
      <Field label="Nouvelle catégorie" placeholder="Nom" />
      <Button variant={ButtonVariant.Primary} size={ButtonSize.Small}>
        Créer
      </Button>
    </Popover>
  );
}

/**
 * Three points of the curve of the prices of an offer, each opening its price: one of the past,
 * the current one, one that waits. An example.
 */
function PointsOfACurve(): ReactElement {
  const points = [
    { label: "9,10 € le 2 oct. 2026", tone: PointTone.Past },
    { label: "9,40 € le 12 nov. 2026, prix actuel", tone: PointTone.Current },
    { label: "9,60 € le 1 déc. 2026, en attente", tone: PointTone.Waiting },
  ];
  return (
    <div className="row">
      {points.map(({ label, tone }) => (
        <Popover key={label} trigger={{ look: TriggerLook.Point, label, tone }} label={label}>
          <Field label="Montant" type={FieldType.Decimal} defaultValue="9,40" />
        </Popover>
      ))}
    </div>
  );
}

export const POPOVER_VIEWS: readonly View[] = [
  { ...POPOVER, state: "rest", render: () => <CategoryOfARecipe /> },
  {
    ...POPOVER,
    state: "hover",
    interaction: Interaction.Hover,
    render: () => <CategoryOfARecipe />,
  },
  {
    // Opened with the keyboard: its first control holds the focus. The view keeps room for it
    // below, so that its screenshot holds the popover.
    ...POPOVER,
    state: "open",
    interaction: Interaction.Unfold,
    render: () => (
      <div className="room-for-a-popup">
        <CategoryOfARecipe />
      </div>
    ),
  },
  // The points of a curve: the current one in the accent, one that waits open.
  { ...POPOVER, state: "points", render: () => <PointsOfACurve /> },
];
