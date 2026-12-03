import { type ReactElement, useState } from "react";
import { FieldType, InlineField, type InlineFieldProps, InlineFieldSize } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const INLINE_FIELD = {
  component: "inline-field",
  isFixture: false,
  interaction: Interaction.None,
} as const;

/** An inline field that keeps what is committed, as a screen does once the API has answered. */
function Kept(field: Omit<InlineFieldProps, "onCommit" | "value"> & { readonly value: string }) {
  const [value, setValue] = useState(field.value);
  const keep = (typed: string) => {
    setValue(typed);
    return Promise.resolve(true);
  };
  return <InlineField {...field} value={value} onCommit={keep} />;
}

function aLine(field: Partial<InlineFieldProps>): () => ReactElement {
  return () => (
    <div className="column">
      <p>
        <Kept label="Note de Beurre doux" value="pour les moules" {...field} />
      </p>
    </div>
  );
}

export const INLINE_FIELD_VIEWS: readonly View[] = [
  { ...INLINE_FIELD, state: "rest", render: aLine({}) },
  { ...INLINE_FIELD, state: "focus", interaction: Interaction.Focus, render: aLine({}) },
  {
    // An empty field shows what it is for.
    ...INLINE_FIELD,
    state: "empty",
    render: aLine({ value: "", placeholder: "note" }),
  },
  {
    ...INLINE_FIELD,
    state: "invalid",
    render: aLine({
      label: "Quantité de Beurre doux",
      type: FieldType.Decimal,
      value: "2O",
      after: "g",
      error: "Écris un nombre plus grand que zéro.",
    }),
  },
  {
    // The note of a supplier, of several lines, in its panel (an example).
    ...INLINE_FIELD,
    state: "lines",
    render: () => (
      <div className="column">
        <Kept
          label="Note du fournisseur"
          value={"Livraison le mardi et le vendredi.\nCommande avant midi la veille."}
          isMultiline
        />
      </div>
    ),
  },
  {
    // The name of a recipe at the head of its page.
    ...INLINE_FIELD,
    state: "title",
    render: () => (
      <div className="column">
        <Kept
          label="Nom de la recette"
          value="Tartelette citron meringuée"
          size={InlineFieldSize.Title}
        />
      </div>
    ),
  },
];
