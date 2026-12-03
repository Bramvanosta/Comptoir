import { Badge, BadgeSize, Button, PrinterIcon, ScaleIcon } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, Link } from "react-router";
import { TYPE_SHOWN } from "../purchasing/article-types.ts";
import { Path } from "../routes/paths.ts";
import type { BadgeShown } from "./component-line.tsx";
import type { Category } from "./listed-recipes.ts";
import { RecipeMode, RecipeModeSwitch } from "./recipe-mode-switch.tsx";
import { badgeOfCategory, type Sheet, type SheetShown } from "./recipe-sheet.ts";
import { RecipePrintedPage } from "./recipe-printed-page.tsx";
import { StepTimePills } from "./step-time-pills.tsx";
import "./recipe-sheet.css";

type Base = Sheet["bases"][number];
type Ingredient = Sheet["ingredients"][number];

/** A line of the sheet: its badge, its name and what is under it, its quantity on the right. */
function SheetLine({
  badge,
  name,
  quantity,
}: {
  readonly badge: BadgeShown | undefined;
  readonly name: ReactElement;
  readonly quantity: string;
}): ReactElement {
  return (
    <li className="recipe-sheet-line">
      <span className="recipe-sheet-line-badge">
        {badge === undefined ? null : <Badge colour={badge.colour} icon={badge.icon} />}
      </span>
      {name}
      <span className="recipe-sheet-quantity">{quantity}</span>
    </li>
  );
}

/** A base to prepare, whose name opens its own sheet. */
function BaseLine({
  base,
  categories,
}: {
  readonly base: Base;
  readonly categories: ReadonlyMap<string, Category>;
}): ReactElement {
  const { t } = useTranslation();
  const category = base.categoryId === null ? undefined : categories.get(base.categoryId);
  return (
    <SheetLine
      badge={badgeOfCategory(category)}
      name={
        <Link
          className="recipe-sheet-name"
          to={generatePath(Path.RecipeSheet, { id: base.recipeId })}
        >
          <strong>{base.nameShown}</strong>
          <span className="recipe-sheet-hint">{t("recipes.sheet.seeItsSheet")}</span>
        </Link>
      }
      quantity={base.quantityShown}
    />
  );
}

/** An article to weigh. */
function IngredientLine({ ingredient }: { readonly ingredient: Ingredient }): ReactElement {
  const { colour, icon } = TYPE_SHOWN[ingredient.type];
  return (
    <SheetLine
      badge={{ colour, icon }}
      name={
        <span className="recipe-sheet-name">
          <strong>{ingredient.nameShown}</strong>
        </span>
      }
      quantity={ingredient.quantityShown}
    />
  );
}

/** A list of the sheet under its heading and its count, when it holds anything. */
function SheetList({
  id,
  title,
  count,
  children,
}: {
  readonly id: string;
  readonly title: string;
  readonly count: string;
  readonly children: readonly ReactElement[];
}): ReactElement | null {
  if (children.length === 0) {
    return null;
  }
  return (
    <section className="recipe-sheet-part" aria-labelledby={id}>
      <h2 className="recipe-page-heading" id={id}>
        <span className="recipe-page-heading-line">
          <span>{title} </span>
          <small>{count}</small>
        </span>
      </h2>
      <ul className="recipe-sheet-lines">{children}</ul>
    </section>
  );
}

/** The quantities: the bases to prepare, then what to weigh. */
function Quantities({ shown }: { readonly shown: SheetShown }): ReactElement {
  const { t } = useTranslation();
  const { sheet, categories } = shown;
  const isEmpty = sheet.bases.length === 0 && sheet.ingredients.length === 0;
  return (
    <div className="recipe-sheet-quantities">
      {isEmpty ? <p className="recipe-sheet-none">{t("recipes.sheet.noComponent")}</p> : null}
      <SheetList id="recipe-sheet-bases" title={t("recipes.sheet.bases")} count={sheet.basesShown}>
        {sheet.bases.map((base) => (
          <BaseLine key={base.id} base={base} categories={categories} />
        ))}
      </SheetList>
      <SheetList
        id="recipe-sheet-ingredients"
        title={t("recipes.sheet.ingredients")}
        count={sheet.ingredientsShown}
      >
        {sheet.ingredients.map((ingredient) => (
          <IngredientLine key={ingredient.id} ingredient={ingredient} />
        ))}
      </SheetList>
    </div>
  );
}

/** The method: the steps numbered by the core, each with its times. */
function Method({ sheet }: { readonly sheet: Sheet }): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="recipe-sheet-part" aria-labelledby="recipe-sheet-method">
      <h2 className="recipe-page-heading" id="recipe-sheet-method">
        <span className="recipe-page-heading-line">
          <span>
            {t("recipes.sheet.method")}
            {sheet.stepTotals === null ? null : " "}
          </span>
          {sheet.stepTotals === null ? null : <small>{sheet.stepTotals}</small>}
        </span>
      </h2>
      {sheet.steps.length === 0 ? (
        <p className="recipe-sheet-none">{t("recipes.sheet.noStep")}</p>
      ) : (
        <ol className="recipe-sheet-steps">
          {sheet.steps.map((step) => (
            <li key={step.id} className="recipe-sheet-step">
              <span className="recipe-sheet-step-number">{step.number}</span>
              <span className="recipe-sheet-step-text">{step.text}</span>
              <span className="recipe-sheet-step-times">
                <StepTimePills step={step} />
              </span>
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}

/** The head of the sheet: the badge, the name, the category and the batch, then the tools. */
function SheetHead({ shown }: { readonly shown: SheetShown }): ReactElement {
  const { t } = useTranslation();
  const { sheet, categories } = shown;
  const category = sheet.categoryId === null ? undefined : categories.get(sheet.categoryId);
  const badge = badgeOfCategory(category);
  return (
    <header className="recipe-page-head">
      <div className="recipe-page-title">
        {badge === undefined ? null : (
          <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Large} />
        )}
        <div className="recipe-page-name">
          <p className="ui-label">{t("recipes.title")}</p>
          <h1 className="recipe-sheet-title">{sheet.name}</h1>
        </div>
      </div>
      <div className="recipe-sheet-bar">
        <p className="recipe-page-chips">
          {category === undefined || badge === undefined ? null : (
            <span className="recipe-sheet-chip" data-badged="">
              <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Small} />
              {category.name}
            </span>
          )}
          <span className="recipe-sheet-chip">
            <ScaleIcon aria-hidden />
            {sheet.batchShown} <small>{t("recipes.page.perBatch")}</small>
          </span>
        </p>
        <div className="recipe-sheet-tools">
          {sheet.printAvailable ? (
            <Button onClick={() => window.print()}>
              <PrinterIcon aria-hidden />
              {t("recipes.sheet.print")}
            </Button>
          ) : null}
          <RecipeModeSwitch recipeId={sheet.id} mode={RecipeMode.Sheet} />
        </div>
      </div>
    </header>
  );
}

/**
 * The technical sheet of a recipe (CPT-07.7): the reading mode of its page, for the tablet and for
 * paper. Its quantities in a narrow column, the bases to prepare apart from what to weigh, its
 * method in a wide one; nothing is edited and no cost shows. Its printed page is laid out beside
 * it, which only paper shows.
 */
export function RecipeSheet({ shown }: { readonly shown: SheetShown }): ReactElement {
  return (
    <>
      <div className="recipe-sheet recipe-sheet-on-screen">
        <SheetHead shown={shown} />
        <div className="recipe-sheet-columns">
          <Quantities shown={shown} />
          <Method sheet={shown.sheet} />
        </div>
      </div>
      <RecipePrintedPage shown={shown} />
    </>
  );
}
