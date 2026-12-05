import { type ReactElement, useState } from "react";
import { BadgeColour, iconOf, type Proposal, ProposalField } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const CitronIcon = iconOf("citron");
const PlusIcon = iconOf("plus");

const PROPOSAL_FIELD = {
  component: "proposal-field",
  isFixture: false,
  interaction: Interaction.None,
} as const;

/**
 * What an example screen proposes for the letters typed, as Prune A's adder draws them: articles,
 * then recipes, each with its icon, what it is and its price.
 */
const PROPOSALS: readonly (Proposal & { readonly kind: string })[] = [
  {
    key: "citron-jaune",
    kind: "ingredient",
    label: "Citron jaune",
    detail: "Ingrédient",
    value: "3,20 € / kg",
    badge: { colour: BadgeColour.Gold, icon: CitronIcon },
  },
  {
    key: "citron-vert",
    kind: "ingredient",
    label: "Citron vert",
    detail: "Ingrédient, déjà dans la recette",
    value: "sans prix",
    badge: { colour: BadgeColour.Green, icon: CitronIcon },
  },
  {
    key: "creme-citron",
    kind: "recipe",
    label: "Crème citron",
    detail: "Recette, déjà dans la recette",
    value: "10,25 € / kg",
    badge: { colour: BadgeColour.Lavender, icon: CitronIcon },
  },
];

/** The creation of the name typed, which an example screen proposes when nothing matches. */
const creationOf = (typed: string): Proposal => ({
  key: "creation",
  label: `Créer l'article « ${typed.trim()} »`,
  detail: "Un nouvel ingrédient, en grammes",
  icon: PlusIcon,
  keys: "⏎",
});

/** The field of an example screen, which proposes what holds the letters typed, by kind. */
function AddingAComponent(): ReactElement {
  const [typed, setTyped] = useState("");
  const [kind, setKind] = useState("all");
  const found = PROPOSALS.filter(
    (proposal) =>
      typed.trim().length >= 2 &&
      proposal.label.toLowerCase().includes(typed.trim().toLowerCase()) &&
      (kind === "all" || proposal.kind === kind),
  );
  // A name of three letters or more that matches nothing is offered to create.
  const isNoneFound = typed.trim().length >= 3 && found.length === 0;
  return (
    <div className="room-for-proposals">
      <div className="column">
        <ProposalField
          label="Ajouter un article ou une recette"
          listLabel="Propositions"
          value={typed}
          onValueChange={setTyped}
          proposals={isNoneFound ? [creationOf(typed)] : found}
          // The name chosen becomes the text, which still has proposals: the list stays closed.
          onChoose={(key) => setTyped(PROPOSALS.find((one) => one.key === key)?.label ?? key)}
          status={`${found.length} propositions`}
          {...(isNoneFound
            ? { heading: "Aucune proposition" }
            : {
                chips: {
                  label: "Type",
                  value: kind,
                  onValueChange: setKind,
                  chips: [
                    { value: "all", label: "Tout", count: "3" },
                    { value: "ingredient", label: "Ingrédients", count: "2" },
                    { value: "recipe", label: "Mes recettes", count: "1" },
                  ],
                },
                hints: ["↑ ↓ pour choisir", "⏎ pour doser", "⇥ pour les types"],
              })}
        />
      </div>
    </div>
  );
}

const adding = () => <AddingAComponent />;

export const PROPOSAL_FIELD_VIEWS: readonly View[] = [
  { ...PROPOSAL_FIELD, state: "rest", render: adding },
  { ...PROPOSAL_FIELD, state: "focus", interaction: Interaction.Focus, render: adding },
  { ...PROPOSAL_FIELD, state: "open", interaction: Interaction.Type, render: adding },
  {
    ...PROPOSAL_FIELD,
    state: "highlighted",
    interaction: Interaction.TypeThenNext,
    render: adding,
  },
];
