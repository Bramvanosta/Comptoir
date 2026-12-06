import { type ReactElement, useState } from "react";
import {
  Button,
  Field,
  FieldGrid,
  FieldGridColumns,
  SearchField,
  type StepDirection,
  Stepper,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const INPUT = { isFixture: false, interaction: Interaction.None } as const;

const search = () => <SearchField label="Chercher une recette" shortcut="⌘F" />;

/** The quantity of a line, as the core of the example writes it after each step. */
const ANSWERS: Readonly<Record<StepDirection, string>> = { down: "0,55 kg", up: "0,65 kg" };

/**
 * A stepper whose owner plays the core: it tells the steps asked, and answers each with a quantity
 * written as the core would write it, never computed from the one shown.
 */
function AnsweredStepper(): ReactElement {
  const [value, setValue] = useState("600 g");
  const [asked, setAsked] = useState<readonly StepDirection[]>([]);
  return (
    <div className="column">
      <Stepper
        label="Quantité de beurre doux"
        value={value}
        downLabel="Retirer 50 g"
        upLabel="Ajouter 50 g"
        onStep={(direction) => {
          setAsked((before) => [...before, direction]);
          setValue(ANSWERS[direction]);
        }}
      />
      <p role="status">{asked.join(" ")}</p>
    </div>
  );
}

// Examples, on a fictional case.
export const INPUT_VIEWS: readonly View[] = [
  { ...INPUT, component: "search-field", state: "rest", render: search },
  {
    ...INPUT,
    component: "search-field",
    state: "focus",
    interaction: Interaction.Focus,
    render: search,
  },
  {
    ...INPUT,
    component: "search-field",
    state: "filled",
    render: () => <SearchField label="Chercher une recette" defaultValue="tarte" />,
  },
  {
    ...INPUT,
    component: "field-grid",
    state: "two",
    render: () => (
      <div className="as-wide-as-a-form">
        <FieldGrid columns={FieldGridColumns.Two}>
          <Field label="Conditionnement" defaultValue="Plaque de 1 kg" />
          <Field label="Prix HT" defaultValue="8,40 €" />
        </FieldGrid>
      </div>
    ),
  },
  {
    ...INPUT,
    component: "field-grid",
    state: "name-and-three",
    render: () => (
      <FieldGrid columns={FieldGridColumns.NameAndThree}>
        <Field label="Nom" defaultValue="Marché exemple" />
        <Field label="TVA par défaut" defaultValue="5,5 %" />
        <Field label="Forfait par pièce" defaultValue="0,15 €" />
        <Field label="Objectif de taux de marque" defaultValue="35 %" />
      </FieldGrid>
    ),
  },
  {
    ...INPUT,
    component: "field-grid",
    state: "name-and-two",
    render: () => (
      <FieldGrid columns={FieldGridColumns.NameAndTwo}>
        <Field label="Nom" defaultValue="Marché exemple" />
        <Field label="Forfait par pièce" defaultValue="0,15 €" />
        <Field label="Objectif de taux de marque" defaultValue="35 %" />
      </FieldGrid>
    ),
  },
  {
    ...INPUT,
    component: "field-grid",
    state: "action",
    render: () => (
      <div className="as-wide-as-a-form">
        <FieldGrid columns={FieldGridColumns.WithAction}>
          <Field label="Nouvelle catégorie" defaultValue="Viennoiseries" />
          <Button>Créer</Button>
        </FieldGrid>
      </div>
    ),
  },
  {
    ...INPUT,
    component: "stepper",
    state: "rest",
    render: () => (
      <Stepper
        label="Quantité de beurre doux"
        value="600 g"
        downLabel="Retirer 50 g"
        upLabel="Ajouter 50 g"
        onStep={() => {}}
      />
    ),
  },
  {
    ...INPUT,
    component: "stepper",
    state: "at-its-least",
    render: () => (
      <Stepper
        label="Quantité de beurre doux"
        value="0 g"
        downLabel="Retirer 50 g"
        upLabel="Ajouter 50 g"
        onStep={() => {}}
        isDownDisabled
      />
    ),
  },
];

/** The stepper answered by its owner, for the test of what it shows. */
export const STEPPER_FIXTURE: View = {
  isFixture: true,
  interaction: Interaction.None,
  component: "stepper",
  state: "answered",
  render: () => <AnsweredStepper />,
};
