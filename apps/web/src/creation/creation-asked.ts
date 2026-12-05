import { useEffect } from "react";
import { useLocation } from "react-router";

/** What a screen may be opened on the creation of, from "Aller à…" (CPT-25.25). */
export const Created = { Article: "article", Supplier: "supplier" } as const;
export type Created = (typeof Created)[keyof typeof Created];

/** The state a screen is opened with to show the creation of an article or a supplier at once. */
export function creationAsked(created: Created): { readonly creates: Created } {
  return { creates: created };
}

function asksToCreate(state: unknown, created: Created): boolean {
  return typeof state === "object" && state !== null && "creates" in state
    ? state.creates === created
    : false;
}

/**
 * Opens the creation, through `open`, when the screen is shown with the state that asks for it,
 * and again each time it is asked anew while the screen is shown.
 */
export function useCreationAsked(created: Created, open: () => void): void {
  const location = useLocation();
  const asked = asksToCreate(location.state, created) ? location.key : undefined;
  // biome-ignore lint/correctness/useExhaustiveDependencies(open): asked anew is a new location.
  useEffect(() => {
    if (asked !== undefined) {
      open();
    }
  }, [asked]);
}
