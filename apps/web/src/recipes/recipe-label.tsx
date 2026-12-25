import {
  BadgeColour,
  Button,
  ButtonSize,
  Callout,
  CalloutTone,
  Content,
  Inspector,
  List,
  Section,
  SectionHeader,
  Split,
  TagTone,
  ToolbarSeparator,
} from "@comptoir/ui";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type { AllergenBrought, ProductLabel, RecipeLabelShown } from "../api/bindings.ts";
import { Path } from "../routes/paths.ts";
import { PrintSheet } from "./print-sheet.tsx";
import {
  AllergenTagShown,
  BroughtRow,
  Tags,
  ToTypeLines,
  useTypeIn,
  ValuesTableShown,
} from "./recipe-facts.tsx";
import type { LabelShown } from "./recipe-label.ts";
import { RecipeMode } from "./recipe-mode-switch.tsx";
import { RecipeReadingToolbar } from "./recipe-sheet.tsx";
import { useRecipesInTheSidebar } from "./recipes-in-the-sidebar.ts";
import { badgeOfTheRecipe } from "./window-labels.tsx";
import { YIELD_ASKED } from "./yield-asked.ts";
import "./recipe-facts.css";
import "./recipe-label.css";

/** A list of allergens with what brings each, in the hue of what it contains or, traces, in grey. */
function BroughtList({
  label,
  brought,
  colour,
}: {
  readonly label: string;
  readonly brought: readonly AllergenBrought[];
  readonly colour: BadgeColour;
}): ReactElement | null {
  if (brought.length === 0) {
    return null;
  }
  return (
    <List label={label}>
      {brought.map((one) => (
        <BroughtRow key={one.tag.key} brought={one} colour={colour} />
      ))}
    </List>
  );
}

/**
 * "Valeurs": what they are, then their table, for 100 g and a piece, the columns the core gives;
 * or, for a recipe marked without them, "aucune", what that means, and "Modifier", which opens the
 * yield's form in Édition where the mark is (AL, choice 16).
 */
function ValuesPart({
  recipeId,
  values,
}: {
  readonly recipeId: string;
  readonly values: RecipeLabelShown["values"];
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  if (values.state === "drawn") {
    return (
      <Section>
        <SectionHeader title={t("recipes.label.values")} meta={values.shown} />
        <ValuesTableShown table={values.table} />
      </Section>
    );
  }
  return (
    <Section>
      <SectionHeader
        title={t("recipes.label.values")}
        meta={values.shown}
        actions={
          <Button
            size={ButtonSize.Small}
            onClick={() =>
              void navigate(generatePath(Path.Recipe, { id: recipeId }), { state: YIELD_ASKED })
            }
          >
            {t("recipes.label.modify")}
          </Button>
        }
      />
      <Callout tone={CalloutTone.Info}>
        <p className="recipe-label-without-values">{values.text}</p>
      </Callout>
    </Section>
  );
}

/**
 * The product label as it prints (CPT-26.12), on its paper: the recipe's name, its list of
 * ingredients with the allergens in bold, its traces, its values declared with the words of Annex
 * XV, and its foot, every word the core's.
 */
function ProductLabelShown({ label }: { readonly label: ProductLabel }): ReactElement {
  return (
    <div className="recipe-label-paper">
      <p className="recipe-label-name">{label.name}</p>
      <p>
        {label.list.map((run, at) =>
          run.bold ? (
            // biome-ignore lint/suspicious/noArrayIndexKey: the runs are written again as a whole.
            <b key={at}>{run.text}</b>
          ) : (
            // biome-ignore lint/suspicious/noArrayIndexKey: the runs are written again as a whole.
            <span key={at}>{run.text}</span>
          ),
        )}
      </p>
      {label.traces === null ? null : <p>{label.traces}</p>}
      {label.declaration === null ? null : <p>{label.declaration}</p>}
      <p className="recipe-label-foot">{label.foot}</p>
    </div>
  );
}

/** A part of the inspector, Prune A's `InspectorSection`: under a hairline after the one before. */
function InspectorPart({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <Section>
      <SectionHeader title={title} {...(meta === undefined ? {} : { meta })} />
      {children}
    </Section>
  );
}

/**
 * The tab Étiquette of a recipe (CPT-26.9, `AL-etiquette`, M1, M9 and M13 of `SCREENS_AL`), its
 * third mode beside its technical sheet and its editing: in its content its allergens with what
 * brings each, its traces with theirs, and its values table, the seven rows for 100 g and a piece
 * as the core gives them; in its inspector the product label as it prints, "Incomplet" with each
 * thing to type and its "Saisir", none when the recipe is complete, and "Ne contient pas" with its
 * outlined tags. "Saisir" opens the sheet "Modifier" of an article over the recipe, a base on its
 * own tab, the yield's form in Édition for the weight after baking; once an article is saved, the
 * tab is read again. "Imprimer" in its toolbar opens the sheet that prints its poster of the
 * allergens (CPT-26.10). Every word, figure and tone is the core's.
 */
export function RecipeLabel({
  shown,
  onChanged,
}: {
  readonly shown: LabelShown;
  /** Reads the tab again, once the facts of one of its articles are saved. */
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { sheet, label } = shown;
  useRecipesInTheSidebar(sheet.categoryId, sheet.categoryId ?? "");
  const { typeIn, articleSheet } = useTypeIn<never>({ recipeId: sheet.id, onSaved: onChanged });
  return (
    <Split>
      <Content focusableAs={sheet.name}>
        <RecipeReadingToolbar shown={shown} mode={RecipeMode.Label}>
          <ToolbarSeparator />
          <PrintSheet
            recipe={{
              id: sheet.id,
              name: sheet.name,
              badge: badgeOfTheRecipe(
                sheet.icon,
                sheet.categoryId === null
                  ? undefined
                  : shown.categories.get(sheet.categoryId)?.colour,
              ),
            }}
          />
        </RecipeReadingToolbar>
        <div className="recipe-label">
          <Section>
            <SectionHeader title={t("recipes.label.allergens")} meta={label.allergensShown} />
            <BroughtList
              label={t("recipes.label.allergens")}
              brought={label.allergens}
              colour={BadgeColour.Amber}
            />
          </Section>
          {label.tracesShown === null ? null : (
            <Section>
              <SectionHeader title={t("recipes.label.mayContain")} meta={label.tracesShown} />
              <BroughtList
                label={t("recipes.label.mayContain")}
                brought={label.traces}
                colour={BadgeColour.Grey}
              />
            </Section>
          )}
          <ValuesPart recipeId={sheet.id} values={label.values} />
        </div>
      </Content>
      <Inspector label={t("recipes.label.inspector")} isFocusable>
        <div className="recipe-label-inspector">
          <InspectorPart title={t("recipes.label.productLabel")} meta={label.label.sizeShown}>
            <ProductLabelShown label={label.label} />
          </InspectorPart>
          {label.toType.length === 0 ? null : (
            <InspectorPart title={t("recipes.label.incomplete")}>
              <ToTypeLines toType={label.toType} onTypeIn={typeIn} />
            </InspectorPart>
          )}
          <InspectorPart title={t("recipes.label.notContained")} meta={label.notContainedShown}>
            <Tags>
              {label.notContained.map((tag) => (
                <AllergenTagShown key={tag.key} tag={tag} tone={TagTone.Outline} />
              ))}
            </Tags>
          </InspectorPart>
        </div>
      </Inspector>
      {articleSheet}
    </Split>
  );
}
