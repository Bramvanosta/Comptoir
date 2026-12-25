import type { ScreenAction } from "../api/bindings.ts";

/**
 * The event the desktop shell sends the window when an item of the application's own is chosen in
 * a menu, `MENU_ITEM_EVENT` of `src-tauri/src/menu.rs`: its `detail` is the id of the item.
 */
export const MENU_ITEM_EVENT = "comptoir:menu-item";

/**
 * The items of the menu bar the window does, by their ids in `src-tauri/src/menu.rs`: Réglages,
 * the export and the import are the shell's.
 */
export const MenuItem = {
  NewRecipe: "new-recipe",
  NewArticle: "new-article",
  RecipeFromAPhoto: "recipe-from-a-photo",
  GoTo: "go-to",
  PrintSheet: "print-sheet",
  AddComponent: "add-component",
  AddStep: "add-step",
  EnterNewPrice: "enter-new-price",
  Duplicate: "duplicate",
  Delete: "delete",
  Search: "search",
  Recipes: "recipes",
  Purchasing: "purchasing",
  Profitability: "profitability",
  Activity: "activity",
  SheetOrEditing: "sheet-or-editing",
  Label: "label",
} as const;
export type MenuItem = (typeof MenuItem)[keyof typeof MenuItem];

/**
 * What the id of a channel under "Marge sur le canal" in Présentation starts with, its identifier
 * after it (`CHANNEL_MENU_ITEM` of `src-tauri/src/menu.rs`).
 */
export const CHANNEL_MENU_ITEM = "channel:";

/**
 * The action of a screen each item waits for, the core's word for it: the shell greys such an
 * item until a screen says it applies. The others always apply.
 */
export const ACTION_OF: Partial<Record<MenuItem, ScreenAction>> = {
  [MenuItem.PrintSheet]: "print_sheet",
  [MenuItem.AddComponent]: "add_component",
  [MenuItem.AddStep]: "add_step",
  [MenuItem.EnterNewPrice]: "enter_new_price",
  [MenuItem.Duplicate]: "duplicate",
  [MenuItem.Delete]: "delete",
  [MenuItem.Search]: "search",
  [MenuItem.SheetOrEditing]: "sheet_or_editing",
  [MenuItem.Label]: "label",
};

/**
 * The action of a screen that checks an item, the core's word for it: the shell checks such an
 * item while a screen says it shows what the item opens, and unchecks it otherwise.
 */
export const CHECK_OF: Partial<Record<MenuItem, ScreenAction>> = {
  [MenuItem.Label]: "label_shown",
};
