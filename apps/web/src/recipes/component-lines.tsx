import { BadgeColour, ChefHatIcon, iconOfKey, List } from "@comptoir/ui";
import { type ReactElement, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type { DatedPriceOnItsPage } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { badgeOfArticle, TYPE_SHOWN } from "../purchasing/article-types.ts";
import { useIsDrawn, usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { CATEGORY_COLOUR } from "./category-shown.ts";
import { ComponentAdder } from "./component-adder.tsx";
import { type BadgeShown, ComponentLine, nameOfComponent } from "./component-line.tsx";
import type { Component, RecipeShown } from "./recipe-page.ts";

/**
 * The components of the recipe under their heading, its count and, pushed to its end, the total
 * weight of their ingredients as the core writes it, a `List` of their rows in the
 * order of the recipe, the row that adds one last. A line whose bin is pressed is removed at once
 * behind the banner of its removal, the focus on the heading: "Annuler" brings it back at its
 * place, the focus on its bin when the banner had it. The count is the core's, read again after an
 * addition, a removal or its undo; when that read fails, the section says so.
 */
export function ComponentLines({
  shown,
  oldPrices = [],
  isRecipeStale,
  onChanged,
  onAdded,
  onRemoved,
  onBack,
}: {
  readonly shown: RecipeShown;
  /** The prices the cost is costed at that grew old, each on the line that holds it. */
  readonly oldPrices?: readonly DatedPriceOnItsPage[];
  readonly isRecipeStale: boolean;
  readonly onChanged: (component: Component) => Promise<void>;
  readonly onAdded: (component: Component) => Promise<void>;
  /** Forgets a component the core removed, and reads the recipe and its cost again. */
  readonly onRemoved: (component: Component) => Promise<void>;
  /** Reads the recipe and its cost again once a component removed is back. */
  readonly onBack: () => Promise<void>;
}): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { isHidden, removeLater } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const heading = useRef<HTMLHeadingElement>(null);
  const list = useRef<HTMLDivElement>(null);
  // The component the last right click was on, whose line takes the item chosen in its menu.
  const menuOf = useRef<string | undefined>(undefined);
  const { recipe, cost } = shown;
  const components = recipe.components.filter(({ id }) => !isHidden(id));

  /** Sends the removal of a line, and says why when it did not go through. */
  async function send(component: Component): Promise<string | undefined> {
    const removed = await sent(() =>
      answerOrError(desktopApi.removeComponent(recipe.id, component.id)),
    );
    // A line the core no longer has is removed all the same.
    if (
      "data" in removed ||
      ("failure" in removed && removed.failure.kind === "unknown_component")
    ) {
      // A removal sent once the page was left reads nothing again.
      if (isDrawn.current) {
        await onRemoved(component);
      }
      return undefined;
    }
    const why =
      "isUnreachable" in removed ? t("recipes.page.unreachable") : t("recipes.page.changeFailed");
    return t("recipes.page.notRemoved", { name: nameOfComponent(component), why });
  }

  function remove(component: Component): void {
    removeLater({
      id: component.id,
      message: t("recipes.page.removed", { name: nameOfComponent(component) }),
      page: pathname,
      send: () => send(component),
      undo: async () => {
        const said = await undoneOrSaid(t, { kind: "component", id: component.id });
        if (said === undefined && isDrawn.current) {
          await onBack();
        }
        return said;
      },
      focusWhenBack: () =>
        list.current
          ?.querySelector<HTMLElement>(`[data-component-remove="${component.id}"]`)
          ?.focus(),
      focusWhenSent: () => heading.current?.focus(),
    });
    heading.current?.focus();
  }
  /**
   * What a component is, said under its name, and its badge, by what its line carries: the type
   * of its article and its own icon, or "Recette" and the category of the recipe it nests, its own icon in the hue
   * of that category, grey out of one.
   */
  function kindOf(component: Component): { readonly kind: string; readonly badge: BadgeShown } {
    if (component.kind === "ingredient") {
      return {
        kind: t(TYPE_SHOWN[component.type].label),
        badge: badgeOfArticle({ type: component.type, icon: component.ingredient.icon }),
      };
    }
    const category =
      component.categoryId === null ? undefined : shown.categories.get(component.categoryId);
    const icon = iconOfKey(component.recipe.icon, ChefHatIcon);
    return category === undefined
      ? { kind: t("recipes.page.nestedRecipe"), badge: { colour: BadgeColour.Grey, icon } }
      : {
          kind: t("recipes.page.nestedRecipeIn", { category: category.name }),
          badge: { colour: CATEGORY_COLOUR[category.colour], icon },
        };
  }

  const lineOf = new Map(cost.lines.map((line) => [line.componentId, line]));
  /** Its price grown old, as the line says it after what it is, none when no price did. */
  function agedOf(component: Component): { readonly aged?: string } {
    const aged = oldPrices.filter(({ componentId }) => componentId === component.id);
    const own = aged.find(({ throughShown }) => throughShown === null);
    if (component.kind === "ingredient" && own !== undefined) {
      return { aged: t("recipes.page.priceOf", { day: own.dayShown }) };
    }
    return aged.length === 0 ? {} : { aged: t("recipes.page.oldPrices", { count: aged.length }) };
  }
  // The lines that hold a price grown old, as the heading counts them.
  const withAnOldPrice = new Set(oldPrices.map(({ componentId }) => componentId)).size;
  // Counted as the core counts the components: a line hidden until its removal is sent counts.
  const pinned = recipe.components.filter(
    (component) => component.kind === "ingredient" && component.offerId !== null,
  ).length;
  return (
    <section className="component-lines" aria-labelledby="components-heading">
      <h2 id="components-heading" className="recipe-page-heading" ref={heading} tabIndex={-1}>
        <span className="recipe-page-heading-line">
          <span>{t("recipes.page.components")} </span>
          <small>
            {recipe.componentsShown}
            {pinned === 0 ? null : t("recipes.page.pinnedOnAnOffer", { count: pinned })}
            {withAnOldPrice === 0
              ? null
              : t("recipes.page.withAnOldPrice", { count: withAnOldPrice })}
          </small>
          {cost.ingredientsWeightShown === null ? null : (
            <>
              {" "}
              <small className="recipe-page-heading-aside">
                {t("recipes.page.ingredientsWeight", { weight: cost.ingredientsWeightShown })}
              </small>
            </>
          )}
        </span>
      </h2>
      {components.length === 0 ? (
        <p className="component-lines-none">{t("recipes.page.noComponent")}</p>
      ) : null}
      <div ref={list}>
        <List label={t("recipes.page.components")}>
          {components.map((component) => (
            <ComponentLine
              key={component.id}
              recipeId={recipe.id}
              component={component}
              costLine={lineOf.get(component.id)}
              {...kindOf(component)}
              {...agedOf(component)}
              menuOf={menuOf}
              onChanged={onChanged}
              onRemove={remove}
            />
          ))}
          <ComponentAdder shown={shown} onAdded={onAdded} />
        </List>
      </div>
      {/* There before a failure, so that what it then says is announced. */}
      <p className="recipe-page-refusal component-lines-status" role="status">
        {isRecipeStale ? t("recipes.page.recipeStale") : ""}
      </p>
    </section>
  );
}
