import CitrusIcon from "lucide-react/icons/citrus";
import LayersIcon from "lucide-react/icons/layers";
import WheatIcon from "lucide-react/icons/wheat";
import { type ReactElement, useState } from "react";
import { BadgeColour, type Proposal, ProposalField } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const PROPOSAL_FIELD = {
  component: "proposal-field",
  isFixture: false,
  interaction: Interaction.None,
} as const;

const INGREDIENT = { colour: BadgeColour.TypeIngredient, icon: WheatIcon };
const RECIPE = { colour: BadgeColour.CatLavender, icon: LayersIcon };

/** What an example screen proposes for the letters typed: articles, then recipes. */
const PROPOSALS: readonly (Proposal & { readonly kind: string })[] = [
  {
    key: "citron-jaune",
    kind: "ingredient",
    label: "Citron jaune",
    detail: "Ingrédient, 3,20 € / kg",
    badge: INGREDIENT,
  },
  {
    key: "citron-vert",
    kind: "ingredient",
    label: "Citron vert",
    detail: "Ingrédient, sans prix",
    badge: { colour: BadgeColour.CatGold, icon: CitrusIcon },
  },
  {
    key: "creme-citron",
    kind: "recipe",
    label: "Crème citron",
    detail: "Recette, 10,25 € / kg",
    badge: RECIPE,
  },
];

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
  return (
    <div className="room-for-proposals">
      <div className="column">
        <ProposalField
          label="Ajouter un article ou une recette"
          listLabel="Propositions"
          value={typed}
          onValueChange={setTyped}
          proposals={found}
          // The name chosen becomes the text, which still has proposals: the list stays closed.
          onChoose={(key) => setTyped(PROPOSALS.find((one) => one.key === key)?.label ?? key)}
          status={`${found.length} propositions`}
          chips={{
            label: "Type",
            value: kind,
            onValueChange: setKind,
            chips: [
              { value: "all", label: "Tout", count: "3" },
              { value: "recipe", label: "Mes recettes", count: "1", badge: RECIPE },
              { value: "ingredient", label: "Ingrédients", count: "2", badge: INGREDIENT },
            ],
          }}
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
