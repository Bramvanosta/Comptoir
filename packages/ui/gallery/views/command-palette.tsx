import { type ReactElement, useState } from "react";
import {
  BadgeColour,
  Button,
  CommandPalette,
  iconOf,
  type PaletteGroup,
  PlusIcon,
} from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

const TartIcon = iconOf("tartelette");
const CitrusIcon = iconOf("citrus");
const BoxIcon = iconOf("boite");

const OPEN = "Ouvrir";

/** What an example screen finds, grouped as Prune A's palette draws it: an example. */
const EVERY_GROUP: readonly PaletteGroup[] = [
  {
    key: "recipes",
    title: "Recettes",
    results: [
      {
        key: "tartelette",
        label: "Tartelette citron meringuée",
        detail: "3,74 € / pièce",
        action: OPEN,
        badge: { colour: BadgeColour.Gold, icon: TartIcon },
      },
      {
        key: "tartes",
        label: "Tartes et flans",
        detail: "catégorie, 4 recettes",
        action: OPEN,
        badge: { colour: BadgeColour.Gold, icon: CitrusIcon },
      },
    ],
  },
  {
    key: "articles",
    title: "Articles",
    results: [
      {
        key: "boite",
        label: "Boîte à tartelette",
        detail: "0,28 € / pièce",
        action: OPEN,
        badge: { colour: BadgeColour.Blue, icon: BoxIcon },
      },
    ],
  },
  {
    key: "commands",
    title: "Commandes",
    results: [{ key: "nouvelle-recette", label: "Nouvelle recette", icon: PlusIcon, keys: "⌘N" }],
  },
];

/** The words each result is also found by, beside its name: a recipe is what a command makes. */
const ALSO_FOUND_BY: Readonly<Record<string, string>> = { "nouvelle-recette": "tartelette" };

/** The groups with the results whose names or words hold the text, those left empty left out. */
function found(typed: string): readonly PaletteGroup[] {
  const searched = typed.trim().toLowerCase();
  const holds = (key: string, label: string): boolean =>
    `${label} ${ALSO_FOUND_BY[key] ?? ""}`.toLowerCase().includes(searched);
  return EVERY_GROUP.map((group) => ({
    ...group,
    results: group.results.filter((result) => holds(result.key, result.label)),
  })).filter((group) => group.results.length > 0);
}

/**
 * A button of an example screen that opens the palette, which keeps the text "tar" typed; the
 * name chosen shows under it once the palette is closed.
 */
function GoingTo(): ReactElement {
  const [isOpen, setIsOpen] = useState(false);
  const [typed, setTyped] = useState("tar");
  const [chosen, setChosen] = useState("");
  const groups = found(typed);
  const count = groups.reduce((sum, group) => sum + group.results.length, 0);
  return (
    <div className="room-for-a-dialog">
      <Button onClick={() => setIsOpen(true)}>Aller à…</Button>
      <output>{chosen}</output>
      {isOpen ? (
        <CommandPalette
          label="Aller à"
          fieldLabel="Chercher une recette, un article ou une commande"
          value={typed}
          onValueChange={setTyped}
          groups={groups}
          onChoose={(key) => {
            setIsOpen(false);
            setChosen(key);
          }}
          onClose={() => setIsOpen(false)}
          closeKey="Échap"
          hints={["↑ ↓ pour choisir", "⏎ pour ouvrir"]}
          status={`${count} résultats`}
          none="Aucun résultat"
        />
      ) : null}
    </div>
  );
}

const goingTo = () => <GoingTo />;

export const COMMAND_PALETTE_VIEWS: readonly View[] = [
  {
    component: "command-palette",
    state: "open",
    isFixture: false,
    interaction: Interaction.Unfold,
    render: goingTo,
  },
];
