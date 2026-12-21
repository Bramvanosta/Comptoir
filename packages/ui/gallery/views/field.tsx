import type { ReactElement } from "react";
import { Field, type FieldProps, FieldType, SparklesIcon } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const FIELD = { component: "field", isFixture: false, interaction: Interaction.None } as const;

function supplierName(field: Partial<FieldProps>): () => ReactElement {
  return () => (
    <div className="column">
      <Field label="Nom" {...field} />
    </div>
  );
}

export const FIELD_VIEWS: readonly View[] = [
  { ...FIELD, state: "rest", render: supplierName({}) },
  { ...FIELD, state: "filled", render: supplierName({ defaultValue: "Grossiste exemple" }) },
  { ...FIELD, state: "focus", interaction: Interaction.Focus, render: supplierName({}) },
  {
    ...FIELD,
    state: "hint",
    render: supplierName({
      label: "Note",
      defaultValue: "Livraison le mardi et le vendredi",
      hint: "Ce qui aide à commander chez ce fournisseur.",
    }),
  },
  {
    // A field that may stay empty: the exception, said after its label.
    ...FIELD,
    state: "optional",
    render: supplierName({ label: "Note", optional: "facultatif" }),
  },
  {
    ...FIELD,
    state: "invalid",
    render: supplierName({
      label: "Nouveau prix",
      type: FieldType.Decimal,
      defaultValue: "9,4O",
      error: "Écris un montant, comme 9,40.",
    }),
  },
  {
    ...FIELD,
    state: "disabled",
    render: supplierName({ defaultValue: "Grossiste exemple", disabled: true }),
  },
  {
    ...FIELD,
    state: "read-only",
    render: supplierName({ defaultValue: "Grossiste exemple", readOnly: true }),
  },
  {
    ...FIELD,
    state: "email",
    render: supplierName({
      label: "E-mail",
      type: FieldType.Email,
      defaultValue: "patissiere@exemple.test",
    }),
  },
  {
    ...FIELD,
    state: "password",
    render: supplierName({
      label: "Mot de passe",
      type: FieldType.Password,
      defaultValue: "exemple-exemple",
    }),
  },
  {
    ...FIELD,
    state: "decimal",
    render: supplierName({ label: "Nouveau prix", type: FieldType.Decimal, placeholder: "0,00 €" }),
  },
  {
    // A day of the calendar, as the date of a new price: the browser draws it in its own language.
    ...FIELD,
    state: "date",
    render: supplierName({ label: "Date", type: FieldType.Date, defaultValue: "2026-11-30" }),
  },
  {
    ...FIELD,
    state: "label-hidden",
    render: supplierName({
      label: "Chercher un article",
      isLabelHidden: true,
      placeholder: "Chercher un article",
    }),
  },
  // A label followed by the mark of a value a reading by AI proposed, at the gap of every field
  // (CPT-19 of the acceptance of 0.3.0-rc.2).
  {
    ...FIELD,
    state: "label-after",
    render: supplierName({
      label: "Contenant",
      defaultValue: "sac",
      labelAfter: (
        <span className="gallery-mark" role="img" aria-label="Interprété par l'IA">
          <SparklesIcon />
        </span>
      ),
    }),
  },
  // A text of a few lines, the note of a supplier (CPT-29.9).
  {
    ...FIELD,
    state: "multiline",
    render: supplierName({
      label: "Note",
      isMultiline: true,
      defaultValue: "Minimum de commande : 60 €\nLivraison le mardi",
    }),
  },
  // A text of one line that wraps and grows with it, the note of an offer (Recette 0.3.0-rc.2
  // CPT-21).
  {
    ...FIELD,
    state: "wrapping",
    render: supplierName({
      label: "Note de l'offre",
      isWrapping: true,
      defaultValue: "Réf. EX-500, à commander le lundi pour une livraison le jeudi suivant",
    }),
  },
];
