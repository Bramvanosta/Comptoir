import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  ChefHatIcon,
  DownloadIcon,
  EmptyState,
  List,
  ListRow,
  PlusIcon,
} from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import type { RecipesInTheSidebar } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { Path } from "../routes/paths.ts";
import { CATEGORY_COLOUR, categoryIcon } from "./category-shown.ts";
import { NewRecipeMenu, useReadingIsOn } from "./new-recipe-menu.tsx";

/** How many categories the empty state shows the badges of, at most: the five of the mockup. */
const MARKS_SHOWN = 5;

/** The badges of the categories, the first five in their order; a recipe's hat with none yet. */
function marksOf(sidebar: RecipesInTheSidebar | undefined) {
  const categories = sidebar?.categories ?? [];
  if (categories.length === 0) {
    return [{ colour: BadgeColour.Grey, icon: ChefHatIcon }];
  }
  return categories.slice(0, MARKS_SHOWN).map(({ category }) => ({
    colour: CATEGORY_COLOUR[category.colour],
    icon: categoryIcon(category.icon),
  }));
}

/**
 * The list with no recipe at all: the badges of the categories, where to begin, "Nouvelle recette"
 * and "Importer des données", which starts the import of the menu Fichier, its dialogs the
 * shell's; then where to begin: the name of the venue, whose button opens Réglages on its tab
 * Établissement (acceptance of 0.3.0-rc.2, CPT-35), and the articles and their prices, whose
 * "Commencer" opens Articles. While the reading of a photo is on, "Nouvelle recette" offers its ways, as the one of the
 * toolbar does. An import that does not start is said under the buttons.
 */
export function RecipesEmpty({
  sidebar,
  onCreate,
}: {
  readonly sidebar: RecipesInTheSidebar | undefined;
  readonly onCreate: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [hasImportFailed, setHasImportFailed] = useState(false);
  const isReadingOn = useReadingIsOn();

  const [haveSettingsFailed, setHaveSettingsFailed] = useState(false);

  function openTheVenueSettings(): void {
    setHaveSettingsFailed(false);
    desktopApi.openSettings("venue").catch(() => setHaveSettingsFailed(true));
  }

  function startImport(): void {
    setHasImportFailed(false);
    desktopApi.startImport().catch(() => setHasImportFailed(true));
  }

  return (
    <EmptyState
      marks={marksOf(sidebar)}
      title={t("recipes.list.empty.title")}
      text={t("recipes.list.empty.text")}
    >
      <div className="recipes-empty-actions">
        {isReadingOn ? (
          <NewRecipeMenu onEmpty={onCreate} />
        ) : (
          <Button variant={ButtonVariant.Primary} onClick={onCreate}>
            <PlusIcon />
            {t("recipes.list.newRecipe")}
          </Button>
        )}
        <Button onClick={startImport}>
          <DownloadIcon />
          {t("recipes.list.empty.import")}
        </Button>
        {hasImportFailed ? (
          <p className="recipes-empty-failure" role="alert">
            {t("recipes.list.empty.importFailed")}
          </p>
        ) : null}
      </div>
      <List label={t("recipes.list.empty.steps")}>
        <ListRow
          number="1"
          title={t("recipes.list.empty.venue")}
          subtitle={t("recipes.list.empty.venueWhere")}
        >
          <Button size={ButtonSize.Small} onClick={openTheVenueSettings}>
            {t("recipes.list.empty.openSettings")}
          </Button>
        </ListRow>
        <ListRow
          number="2"
          title={t("recipes.list.empty.articles")}
          subtitle={t("recipes.list.empty.articlesWhere")}
        >
          <Button size={ButtonSize.Small} onClick={() => void navigate(Path.Purchasing)}>
            {t("recipes.list.empty.start")}
          </Button>
        </ListRow>
      </List>
      {haveSettingsFailed ? (
        <p className="recipes-empty-failure" role="alert">
          {t("recipes.list.empty.settingsNotOpened")}
        </p>
      ) : null}
    </EmptyState>
  );
}
