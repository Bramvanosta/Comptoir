import { Segmented } from "@comptoir/ui";
import { type ReactElement, useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useLocation, useNavigate } from "react-router";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { PRINT_ASKED } from "./recipe-sheet.ts";

/** The three modes of the page of a recipe, each at its path. */
export const RecipeMode = {
  Sheet: Path.RecipeSheet,
  Editing: Path.Recipe,
  Label: Path.RecipeLabel,
} as const;
export type RecipeMode = (typeof RecipeMode)[keyof typeof RecipeMode];

/** What the switch leaves in the state of the location it opens, so that the next one takes the focus. */
const SWITCHED = "switchedMode";

function isSwitched(state: unknown): boolean {
  return typeof state === "object" && state !== null && SWITCHED in state;
}

/**
 * The mode switch of the page of a recipe (CPT-07.7, CPT-26.9): its technical sheet, its editing
 * or its tab Étiquette, each at its own path, so that a link opens any. Choosing another mode opens
 * its path; the switch of the mode opened then takes the focus back on the mode chosen, where the
 * keyboard left it. In the menu Présentation, "Fiche technique ou édition" (⌘E) opens the editing
 * from the sheet and the sheet from the two others; "Étiquette" (⌥⌘E) opens the tab, and is checked
 * while it shows. Off the sheet, "Imprimer la fiche technique" (⌘P) in Fichier opens the sheet,
 * which then prints.
 */
export function RecipeModeSwitch({
  recipeId,
  mode,
}: {
  readonly recipeId: string;
  readonly mode: RecipeMode;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { state } = useLocation();
  const frame = useRef<HTMLDivElement>(null);
  const wasSwitched = isSwitched(state);
  const open = (chosen: string) =>
    navigate(generatePath(chosen, { id: recipeId }), { state: { [SWITCHED]: true } });
  useMenuItem(
    MenuItem.SheetOrEditing,
    () => void open(mode === RecipeMode.Sheet ? RecipeMode.Editing : RecipeMode.Sheet),
  );
  useMenuItem(MenuItem.Label, () => void open(RecipeMode.Label), {
    isChecked: mode === RecipeMode.Label,
  });
  useMenuItem(
    MenuItem.PrintSheet,
    mode === RecipeMode.Sheet
      ? undefined
      : () =>
          void navigate(generatePath(Path.RecipeSheet, { id: recipeId }), { state: PRINT_ASKED }),
  );

  useEffect(() => {
    if (wasSwitched) {
      frame.current?.querySelector<HTMLElement>('[aria-checked="true"]')?.focus();
    }
  }, [wasSwitched]);

  return (
    <div ref={frame} className="recipe-mode-switch">
      <Segmented
        label={t("recipes.mode.name")}
        options={[
          { value: RecipeMode.Sheet, label: t("recipes.mode.sheet") },
          { value: RecipeMode.Editing, label: t("recipes.mode.editing") },
          { value: RecipeMode.Label, label: t("recipes.mode.label") },
        ]}
        value={mode}
        onValueChange={(chosen) => void open(chosen)}
      />
    </div>
  );
}
