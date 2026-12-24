import { type ReactElement, useState } from "react";
import { Checkbox } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const CHECKBOX = { component: "checkbox", isFixture: false } as const;

/** A box its owner keeps checked or not, as a form holds what was chosen. */
function Held({
  label,
  hint,
  isChecked,
}: {
  readonly label: string;
  readonly hint?: string;
  readonly isChecked: boolean;
}): ReactElement {
  const [checked, setChecked] = useState(isChecked);
  return (
    <Checkbox
      label={label}
      checked={checked}
      onCheckedChange={setChecked}
      {...(hint === undefined ? {} : { hint })}
    />
  );
}

// Examples, on the fictional pastry shop: the mark of a recipe without nutrition values in the form
// of its yield (CPT-26.23), checked and not, and a box without a hint.
const HINT =
  "Pour une infusion, dont les valeurs ne se tirent pas des feuilles\u202f: ses allergènes seuls, sur l'onglet Étiquette et les étiquettes.";

const boxes = () => (
  <div className="column as-wide-as-an-inspector">
    <Held label="Sans valeurs nutritionnelles" hint={HINT} isChecked={false} />
    <Held label="Sans valeurs nutritionnelles" hint={HINT} isChecked />
    <Held label="Coûts" isChecked />
  </div>
);

export const CHECKBOX_VIEWS: readonly View[] = [
  { ...CHECKBOX, state: "boxes", interaction: Interaction.None, render: boxes },
  { ...CHECKBOX, state: "focus", interaction: Interaction.Focus, render: boxes },
];
