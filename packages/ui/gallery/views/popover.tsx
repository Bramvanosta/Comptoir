import type { ReactElement } from "react";
import {
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  Field,
  FieldType,
  FlameIcon,
  iconOf,
  PointTone,
  Popover,
  TriangleAlertIcon,
  TriggerLook,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const CitrusIcon = iconOf("citrus");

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

/**
 * The subtitle of a recipe, whose yield is a text that opens its form, as a screen would fill it.
 * An example.
 */
function YieldInASubtitle(): ReactElement {
  return (
    <p className="ui-text" data-tone="muted">
      Tartes et flans,{" "}
      <Popover
        trigger={{
          look: TriggerLook.Text,
          label: "12 pièces par fournée",
          name: "Rendement : 12 pièces par fournée",
        }}
        label="Rendement"
      >
        <Field label="Rendement" type={FieldType.Decimal} defaultValue="12" />
      </Popover>
    </p>
  );
}

const TartletteIcon = iconOf("tartelette");

/**
 * The badge of a recipe, which opens the grid of the catalogue to choose its icon, as a screen
 * would fill it. An example.
 */
function IconOfARecipe(): ReactElement {
  return (
    <Popover
      trigger={{
        look: TriggerLook.Badge,
        label: "Icône : Tartelette",
        colour: BadgeColour.Gold,
        icon: TartletteIcon,
        size: BadgeSize.Medium,
      }}
      label="Icône de la recette"
    >
      <Field label="Chercher une icône" />
    </Popover>
  );
}

/**
 * The appliance of two steps, each a pop-up that opens the choice of another: one of the venue,
 * with its flame, and a name the venue does not have, in the warning with its triangle. An example.
 */
function AppliancesOfSteps(): ReactElement {
  return (
    <div className="row">
      <Popover
        trigger={{
          look: TriggerLook.PopUp,
          label: "Four ventilé",
          name: "Appareil de l'étape 2 : Four ventilé",
          icon: FlameIcon,
        }}
        label="Appareil de l'étape 2"
      >
        <Field label="Chercher ou créer un appareil" />
      </Popover>
      <Popover
        trigger={{
          look: TriggerLook.PopUp,
          label: "Four à sole",
          name: "Appareil de l'étape 3 : Four à sole",
          icon: TriangleAlertIcon,
          isWarned: true,
        }}
        label="Appareil de l'étape 3"
      >
        <Field label="Chercher ou créer un appareil" />
      </Popover>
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
  // A text of a subtitle that opens a popover, under the pointer.
  {
    ...POPOVER,
    state: "text",
    interaction: Interaction.Hover,
    render: () => <YieldInASubtitle />,
  },
  // The badge of an object that opens the grid of its icon, under the pointer.
  {
    ...POPOVER,
    state: "badge",
    interaction: Interaction.Hover,
    render: () => <IconOfARecipe />,
  },
  // Pop-ups with their icon, one in the warning, at rest.
  { ...POPOVER, state: "pop-up", render: () => <AppliancesOfSteps /> },
  // The points of a curve: the current one in the accent, one that waits open.
  { ...POPOVER, state: "points", render: () => <PointsOfACurve /> },
];
