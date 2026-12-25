import {
  BadgeColour,
  ChefHatIcon,
  Content,
  iconOfKey,
  List,
  ListRow,
  Section,
  SectionHeader,
  StepRow,
  Text,
  TextTone,
  ToolbarSeparator,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link, useLocation, useNavigate } from "react-router";
import { badgeOfArticle, TYPE_SHOWN } from "../purchasing/article-types.ts";
import { OfferTags } from "../purchasing/offer-details.tsx";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { CATEGORY_COLOUR } from "./category-shown.ts";
import type { BadgeShown } from "./component-line.tsx";
import type { Category } from "./listed-recipes.ts";
import { asksThePrint } from "./print-asked.ts";
import { TechnicalSheetPrint } from "./print-sheet.tsx";
import { useHeadKept } from "./recipe-heads.ts";
import { RecipeFacts } from "./recipe-facts.tsx";
import { RecipeMode, RecipeModeSwitch } from "./recipe-mode-switch.tsx";
import { RecipePrintedPage } from "./recipe-printed-page.tsx";
import type { Sheet, SheetShown } from "./recipe-sheet.ts";
import { useRecipesInTheSidebar } from "./recipes-in-the-sidebar.ts";
import { timesOfAStep } from "./step-time-pills.tsx";
import "./recipe-sheet.css";

type Base = Sheet["bases"][number];
type Ingredient = Sheet["ingredients"][number];

/** The badge of a recipe: its own icon in the hue of its category, grey out of one. */
function badgeOfARecipe(icon: string, category: Category | undefined): BadgeShown {
  return {
    colour: category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour],
    icon: iconOfKey(icon, ChefHatIcon),
  };
}

const categoryOf = (
  categories: ReadonlyMap<string, Category>,
  id: string | null,
): Category | undefined => (id === null ? undefined : categories.get(id));

/** A base to prepare, its name a link to its own sheet, its quantity as a figure. */
function BaseRow({
  base,
  categories,
}: {
  readonly base: Base;
  readonly categories: ReadonlyMap<string, Category>;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <ListRow
      badge={badgeOfARecipe(base.icon, categoryOf(categories, base.categoryId))}
      title={
        <Link
          className="recipe-sheet-link"
          to={generatePath(Path.RecipeSheet, { id: base.recipeId })}
        >
          {base.nameShown}
        </Link>
      }
      subtitle={t("recipes.sheet.seeItsSheet")}
      value={base.quantityShown}
      isFigure
    />
  );
}

/**
 * An article to weigh: its own badge, the name of its type, or the supplier of the offer it is
 * pinned on and its brand, range and label as tags, which the cook buys (mockup
 * Offre-recette-fiche), its quantity as a figure.
 */
function IngredientRow({ ingredient }: { readonly ingredient: Ingredient }): ReactElement {
  const { t } = useTranslation();
  return (
    <ListRow
      badge={badgeOfArticle(ingredient)}
      title={ingredient.nameShown}
      subtitle={
        ingredient.offerShown === null ? (
          t(TYPE_SHOWN[ingredient.type].label)
        ) : (
          <>
            {ingredient.offerShown}
            {ingredient.offerTags.length === 0 ? null : (
              <span className="recipe-sheet-offer-tags">
                <OfferTags tags={ingredient.offerTags} />
              </span>
            )}
          </>
        )
      }
      value={ingredient.quantityShown}
      isFigure
      isTop={ingredient.offerTags.length > 0}
    />
  );
}

/**
 * The column of 328 points: the bases to prepare, then what to weigh, then the allergens and the
 * values of the recipe (CPT-26.7).
 */
function Quantities({
  shown,
  onChanged,
}: {
  readonly shown: SheetShown;
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { sheet, categories } = shown;
  const facts = <RecipeFacts shown={shown} onChanged={onChanged} />;
  if (sheet.bases.length === 0 && sheet.ingredients.length === 0) {
    return (
      <div className="recipe-sheet-quantities">
        <div className="recipe-sheet-no-component">
          <Text tone={TextTone.Muted}>{t("recipes.sheet.noComponent")}</Text>
        </div>
        {facts}
      </div>
    );
  }
  return (
    <div className="recipe-sheet-quantities">
      {sheet.bases.length === 0 ? null : (
        <Section>
          <SectionHeader title={t("recipes.sheet.bases")} meta={sheet.basesShown} />
          <List label={t("recipes.sheet.bases")}>
            {sheet.bases.map((base) => (
              <BaseRow key={base.id} base={base} categories={categories} />
            ))}
          </List>
        </Section>
      )}
      {sheet.ingredients.length === 0 ? null : (
        <Section>
          <SectionHeader title={t("recipes.sheet.ingredients")} meta={sheet.ingredientsShown} />
          <List label={t("recipes.sheet.ingredients")}>
            {sheet.ingredients.map((ingredient) => (
              <IngredientRow key={ingredient.id} ingredient={ingredient} />
            ))}
          </List>
        </Section>
      )}
      {facts}
    </div>
  );
}

/** The method: the steps numbered by the core, each a `StepRow` `reading` with its times. */
function Method({ sheet }: { readonly sheet: Sheet }): ReactElement {
  const { t } = useTranslation();
  return (
    <Section>
      <SectionHeader
        title={t("recipes.sheet.method")}
        {...(sheet.stepTotals === null ? {} : { meta: sheet.stepTotals })}
      />
      {sheet.steps.length === 0 ? (
        <Text tone={TextTone.Muted}>{t("recipes.sheet.noStep")}</Text>
      ) : (
        <List label={t("recipes.sheet.method")}>
          {sheet.steps.map((step) => (
            <StepRow
              key={step.id}
              number={step.number}
              text={step.text}
              times={timesOfAStep(t, step)}
              isReading
            />
          ))}
        </List>
      )}
    </Section>
  );
}

/**
 * Whether the sheet "Imprimer" of the technical sheet is open (CPT-26.13), and what opens it:
 * "Imprimer la fiche technique" (⌘P) in the menu Fichier, and a technical sheet opened to be
 * printed, from the editing, the tab Étiquette or the right click on a card, once it shows, the
 * location then forgetting it so that going back does not open it again.
 */
function usePrintAsked(): readonly [boolean, (open: boolean) => void] {
  const navigate = useNavigate();
  const { pathname, state } = useLocation();
  const isAsked = asksThePrint(state);
  const [isOpen, setIsOpen] = useState(false);
  useMenuItem(MenuItem.PrintSheet, () => setIsOpen(true));
  useEffect(() => {
    if (!isAsked) {
      return;
    }
    void navigate(pathname, { replace: true, state: null });
    setIsOpen(true);
  }, [isAsked, navigate, pathname]);
  return [isOpen, setIsOpen];
}

/**
 * The toolbar of a recipe read, its technical sheet or its tab Étiquette: back and forward, the
 * recipe's own icon in the hue of its category, its name, its category and its batch; the mode
 * switch, then what the mode adds.
 */
export function RecipeReadingToolbar({
  shown,
  mode,
  children,
}: {
  readonly shown: SheetShown;
  readonly mode: RecipeMode;
  readonly children?: ReactNode;
}): ReactElement {
  const { t } = useTranslation();
  const { sheet, categories } = shown;
  const category = categoryOf(categories, sheet.categoryId);
  const subtitle =
    category === undefined
      ? t("recipes.page.batch", { batch: sheet.batchShown })
      : t("recipes.sheet.subtitle", { category: category.name, batch: sheet.batchShown });
  const badge = badgeOfARecipe(sheet.icon, category);
  useHeadKept(sheet.id, { name: sheet.name, subtitle, badge });
  return (
    <ScreenToolbar title={sheet.name} subtitle={subtitle} isReachedFromAList badge={badge}>
      <RecipeModeSwitch recipeId={sheet.id} mode={mode} />
      {children}
    </ScreenToolbar>
  );
}

/**
 * The toolbar of the sheet, "Imprimer" after the mode switch, which opens the sheet "Imprimer" on
 * "Fiche technique": the core writes the PDF, on every Mac (CPT-26.13).
 */
function SheetToolbar({ shown }: { readonly shown: SheetShown }): ReactElement {
  const { sheet } = shown;
  const [isPrintOpen, setIsPrintOpen] = usePrintAsked();
  return (
    <RecipeReadingToolbar shown={shown} mode={RecipeMode.Sheet}>
      <ToolbarSeparator />
      <TechnicalSheetPrint
        recipeId={sheet.id}
        name={sheet.name}
        open={isPrintOpen}
        onOpenChange={setIsPrintOpen}
      />
    </RecipeReadingToolbar>
  );
}

/**
 * The technical sheet of a recipe (CPT-07.7, CPT-25.19): the reading mode of its page, for the
 * tablet and for paper. Its quantities in a column of 328 points, the bases to prepare apart from
 * what to weigh, its method beside them; nothing is edited and no cost shows. The sidebar gives
 * Recettes its sub-entries, the recipe's category current. Under the quantities, its allergens and
 * its values, each with its detail (CPT-26.7). Its printed page is laid out beside it, which only
 * paper shows.
 */
export function RecipeSheet({
  shown,
  onChanged,
}: {
  readonly shown: SheetShown;
  /** Reads the sheet again, once something it shows was changed from it. */
  readonly onChanged: () => void;
}): ReactElement {
  const { sheet } = shown;
  useRecipesInTheSidebar(sheet.categoryId, sheet.categoryId ?? "");
  return (
    <Content>
      <SheetToolbar shown={shown} />
      <div className="recipe-sheet recipe-sheet-on-screen">
        <Quantities shown={shown} onChanged={onChanged} />
        <Method sheet={sheet} />
      </div>
      <RecipePrintedPage shown={shown} />
    </Content>
  );
}
