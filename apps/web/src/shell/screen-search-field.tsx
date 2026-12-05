import { SearchField, type SearchFieldProps } from "@comptoir/ui";
import { type ReactElement, useRef } from "react";
import { useMenuItem } from "./menu-events.tsx";
import { MenuItem } from "./menu-items.ts";

/**
 * The search field of a list in its toolbar, which "Rechercher" (⌘F) in the menu Édition brings
 * the focus to while it is shown.
 */
export function ScreenSearchField(props: Omit<SearchFieldProps, "ref">): ReactElement {
  const field = useRef<HTMLInputElement>(null);
  useMenuItem(MenuItem.Search, () => field.current?.focus());
  return <SearchField {...props} ref={field} />;
}
