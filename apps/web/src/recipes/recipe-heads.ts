import type { BadgeColour, Icon } from "@comptoir/ui";
import { useEffect } from "react";

/**
 * The head of a recipe as its toolbar last showed it: its name, the line under it, and its badge.
 * Its page or its sheet, while the core reads it again, shows this head rather than an empty
 * toolbar, so that going back or forward between the two moves nothing.
 */
export type RecipeHead = {
  readonly name: string;
  readonly subtitle: string;
  readonly badge: { readonly colour: BadgeColour; readonly icon: Icon };
};

// The heads shown since the window opened, by the identifier of their recipe.
const heads = new Map<string, RecipeHead>();

/** Keeps the head the toolbar of the recipe shows, for the next time it loads. */
export function useHeadKept(id: string, head: RecipeHead): void {
  const { name, subtitle } = head;
  const { colour, icon } = head.badge;
  useEffect(() => {
    heads.set(id, { name, subtitle, badge: { colour, icon } });
  }, [id, name, subtitle, colour, icon]);
}

/** The head the toolbar of the recipe last showed, none if it never showed. */
export function headOf(id: string): RecipeHead | undefined {
  return heads.get(id);
}
