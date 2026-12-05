import { CATALOGUE, type CatalogueEntry } from "@comptoir/icons";
import { Badge, BadgeColour, BadgeSize, iconOf } from "../../src/index.ts";
import { Interaction } from "../view.ts";
import type { View } from "../views.tsx";

/** The groups of the catalogue, in its order, each with its icons. */
function groupsOf(entries: readonly CatalogueEntry[]): ReadonlyMap<string, CatalogueEntry[]> {
  const groups = new Map<string, CatalogueEntry[]>();
  for (const entry of entries) {
    groups.set(entry.group, [...(groups.get(entry.group) ?? []), entry]);
  }
  return groups;
}

const ICONS_OF = new Map(CATALOGUE.map((entry) => [entry.key, iconOf(entry.key)]));

export const ICON_VIEWS: readonly View[] = [
  {
    // Every icon of the catalogue, group by group, on a badge: what a regression of a path shows.
    component: "icon",
    state: "catalogue",
    isFixture: false,
    interaction: Interaction.None,
    holdsNoControl: true,
    render: () => (
      <div className="catalogue">
        {[...groupsOf(CATALOGUE)].map(([group, entries]) => (
          <section key={group}>
            <h2>{group}</h2>
            <div className="row">
              {entries.map(({ key }) => {
                const Drawn = ICONS_OF.get(key);
                return Drawn === undefined ? null : (
                  <Badge
                    key={key}
                    colour={BadgeColour.CatLavender}
                    icon={Drawn}
                    size={BadgeSize.Small}
                  />
                );
              })}
            </div>
          </section>
        ))}
      </div>
    ),
  },
];
