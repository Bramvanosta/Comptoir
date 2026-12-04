import {
  Badge,
  BadgeColour,
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  LayersIcon,
  PlusIcon,
  type Proposal,
  ProposalField,
  Select,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type KeyboardEvent,
  type ReactElement,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { TYPE_SHOWN } from "../purchasing/article-types.ts";
import { CATEGORY_COLOUR, CATEGORY_ICON } from "./category-shown.ts";
import { addition, type Chosen, chosenOf, firstUnitOf, unitsOf } from "./component-adding.ts";
import type { BadgeShown } from "./component-line.tsx";
import {
  type ComponentProposal,
  LONGEST_SEARCH,
  type Proposals,
  ProposalsStatus,
  useComponentProposals,
} from "./component-proposals.ts";
import type { Component, RecipeShown } from "./recipe-page.ts";

type Unit = ReturnType<typeof firstUnitOf>;

/** The chips of the proposals: every kind, or one. */
const Kept = { All: "all", Ingredients: "ingredient", Recipes: "recipe" } as const;
type Kept = (typeof Kept)[keyof typeof Kept];
const isKept = (value: string): value is Kept => Object.values(Kept).some((kept) => kept === value);

const CREATION_KEY = "creation";

/** The badge of the recipes, which the mockup draws as the one of the bases. */
export const RECIPE_BADGE: BadgeShown = { colour: BadgeColour.CatLavender, icon: LayersIcon };
export const CREATION_BADGE: BadgeShown = { colour: BadgeColour.Incomplete, icon: PlusIcon };

function badgeOfChosen(chosen: Chosen, { categories }: RecipeShown): BadgeShown {
  if (chosen.kind === "creation") {
    return CREATION_BADGE;
  }
  if (chosen.kind === "ingredient") {
    return TYPE_SHOWN[chosen.type];
  }
  const category = chosen.categoryId === null ? undefined : categories.get(chosen.categoryId);
  return category === undefined
    ? RECIPE_BADGE
    : { colour: CATEGORY_COLOUR[category.colour], icon: CATEGORY_ICON[category.icon] };
}

/** What a proposal is, said under its name: its kind, its price or its cost, whether it is in. */
export function saidOf(t: TFunction, proposal: ComponentProposal): string {
  const said =
    proposal.kind === "ingredient"
      ? [
          t(TYPE_SHOWN[proposal.type].label),
          proposal.unitPriceShown ?? t("recipes.page.adding.withoutPrice"),
        ]
      : [t("recipes.page.nestedRecipe"), proposal.costPerUnitShown];
  const inTheRecipe = proposal.isInTheRecipe ? [t("recipes.page.adding.inTheRecipe")] : [];
  return [...said, ...inTheRecipe].join(t("recipes.page.adding.separator"));
}

type DosingProps = {
  readonly recipeId: string;
  readonly shown: RecipeShown;
  readonly chosen: Chosen;
  readonly onChosen: (chosen: Chosen) => void;
  readonly onAdded: (component: Component) => Promise<void>;
  readonly onCancel: () => void;
};

/**
 * The quantity of what is chosen, in a unit that may be changed, then added with Enter or the
 * button, once: a second Enter while it is sent sends nothing. Escape goes back to the search.
 */
function Dosing({
  recipeId,
  shown,
  chosen,
  onChosen,
  onAdded,
  onCancel,
}: DosingProps): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const [unit, setUnit] = useState<Unit>(firstUnitOf(chosen));
  const [refusal, setRefusal] = useState<{ quantity?: string; form?: string }>({});
  const [isAdding, setIsAdding] = useState(false);
  const underWay = useRef(false);
  const quantityInput = useRef<HTMLElement>(null);
  const name = chosen.name;

  useEffect(() => {
    quantityInput.current?.focus();
  }, []);

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (underWay.current) {
      return;
    }
    underWay.current = true;
    setIsAdding(true);
    const done = await addition(t, { recipeId, chosen, quantity: { value: typed, unit } });
    underWay.current = false;
    setIsAdding(false);
    if ("added" in done) {
      await onAdded(done.added);
      return;
    }
    setRefusal(done.refused);
    onChosen(done.chosen);
    quantityInput.current?.focus();
  }

  function leaveOnEscape(event: KeyboardEvent<HTMLFormElement>): void {
    if (event.key === "Escape" && event.target === quantityInput.current) {
      event.preventDefault();
      onCancel();
    }
  }

  const badge = badgeOfChosen(chosen, shown);
  return (
    <form
      className="component-adder-dosing"
      noValidate
      onSubmit={submit}
      onKeyDown={leaveOnEscape}
      aria-label={t("recipes.page.adding.dosing", { name })}
    >
      <p className="component-adder-chosen">
        <Badge colour={badge.colour} icon={badge.icon} />
        <span className="component-adder-what">
          <strong>
            {chosen.kind === "creation" ? t("recipes.page.adding.create", { name }) : name}
          </strong>
          {chosen.kind === "creation" ? (
            <span className="component-adder-said">
              {t("recipes.page.adding.newIngredientDosed")}
            </span>
          ) : null}
        </span>
      </p>
      <div className="component-adder-fields">
        <Field
          label={t("recipes.page.adding.quantity", { name })}
          type={FieldType.Decimal}
          value={typed}
          onValueChange={setTyped}
          ref={quantityInput}
          required
          {...(refusal.quantity === undefined ? {} : { error: refusal.quantity })}
        />
        <Select
          label={t("recipes.page.adding.unit", { name })}
          options={unitsOf(chosen).map((one) => ({ value: one, label: t(`unit.${one}`) }))}
          value={unit}
          onValueChange={(one) => {
            const found = unitsOf(chosen).find((offered) => offered === one);
            if (found !== undefined) {
              setUnit(found);
            }
          }}
          required
        />
      </div>
      <div className="component-adder-actions">
        <Button
          type={ButtonType.Submit}
          busy={isAdding ? t("recipes.page.adding.adding") : undefined}
        >
          {t("recipes.page.adding.add")}
        </Button>
        <Button variant={ButtonVariant.Quiet} onClick={onCancel}>
          {t("recipes.page.adding.cancel")}
        </Button>
      </div>
      {refusal.form === undefined ? null : (
        <p className="component-adder-refusal" role="alert">
          {refusal.form}
        </p>
      )}
    </form>
  );
}

/** What the field proposes: the proposals of the chip chosen, then the creation of the name. */
function proposalsOf(
  t: TFunction,
  shown: RecipeShown,
  given: {
    readonly asked: Proposals;
    readonly kept: Kept;
    readonly typed: string;
  },
): readonly Proposal[] {
  const kept = given.asked.proposals
    .filter((proposal) => given.kept === Kept.All || proposal.kind === given.kept)
    .map((proposal) => ({
      key: `${proposal.kind}-${proposal.id}`,
      label: proposal.name,
      detail: saidOf(t, proposal),
      badge: badgeOfChosen(chosenOf(proposal), shown),
    }));
  const creation = {
    key: CREATION_KEY,
    label: t("recipes.page.adding.create", { name: given.typed.trim() }),
    detail: t("recipes.page.adding.newIngredient"),
    badge: CREATION_BADGE,
  };
  return [...kept, creation];
}

/**
 * What the list says politely once it shows: how many proposals, as the core wrote it, and the
 * chips, or a failure; nothing before the first answer.
 */
function statusOf(t: TFunction, { status, counted }: Proposals): string {
  if (status === ProposalsStatus.Failed) {
    return t("recipes.page.adding.failed");
  }
  return counted === undefined
    ? ""
    : t("recipes.page.adding.count", { proposals: counted.proposalsShown });
}

export type ComponentAdderProps = {
  readonly shown: RecipeShown;
  readonly onAdded: (component: Component) => Promise<void>;
};

/**
 * The field under the components that adds one (CPT-07.11), the `ProposalField` of the
 * components: a few letters ask the core what the recipe may take, the articles with their price
 * and the recipes with their cost, filtered by kind with chips; the arrows walk the list and
 * Enter chooses, a name that matches nothing being created as an ingredient. Then the quantity,
 * and Enter adds the line last; the field is then empty and keeps the focus.
 */
export function ComponentAdder({ shown, onAdded }: ComponentAdderProps): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const [kept, setKept] = useState<Kept>(Kept.All);
  const [chosen, setChosen] = useState<Chosen | undefined>(undefined);
  const search = useRef<HTMLInputElement>(null);
  const backToTheSearch = useRef(false);
  const asked = useComponentProposals(shown.recipe.id, typed);
  const { proposals } = asked;
  const isAsked = asked.status !== ProposalsStatus.None && asked.askedFor !== "";

  useEffect(() => {
    if (chosen === undefined && backToTheSearch.current) {
      backToTheSearch.current = false;
      search.current?.focus();
    }
  }, [chosen]);

  /**
   * Chooses what the key names. While the proposals of the text now typed are awaited, those shown
   * are of an earlier text: whatever is chosen, it is the creation of the text typed, never a
   * proposal of another.
   */
  function choose(key: string): void {
    const isOfTheTextTyped = asked.askedFor === typed.trim();
    const proposal = isOfTheTextTyped
      ? proposals.find((one) => `${one.kind}-${one.id}` === key)
      : undefined;
    setChosen(
      proposal === undefined ? { kind: "creation", name: typed.trim() } : chosenOf(proposal),
    );
  }

  function backToSearch(emptied: boolean): void {
    backToTheSearch.current = true;
    if (emptied) {
      setTyped("");
    }
    setChosen(undefined);
  }

  if (chosen !== undefined) {
    return (
      <Dosing
        recipeId={shown.recipe.id}
        shown={shown}
        chosen={chosen}
        onChosen={setChosen}
        onAdded={async (component) => {
          backToSearch(true);
          await onAdded(component);
        }}
        onCancel={() => backToSearch(false)}
      />
    );
  }
  const { counted } = asked;
  const countOf = (shown: string | undefined) => (shown === undefined ? {} : { count: shown });
  return (
    <ProposalField
      ref={search}
      label={t("recipes.page.adding.field")}
      listLabel={t("recipes.page.adding.proposals")}
      value={typed}
      onValueChange={setTyped}
      maxLength={LONGEST_SEARCH}
      proposals={isAsked ? proposalsOf(t, shown, { asked, kept, typed }) : []}
      onChoose={choose}
      status={statusOf(t, asked)}
      {...(asked.status === ProposalsStatus.Failed
        ? { notice: t("recipes.page.adding.failed") }
        : {})}
      chips={{
        label: t("recipes.page.adding.kinds"),
        value: kept,
        onValueChange: (value) => isKept(value) && setKept(value),
        chips: [
          { value: Kept.All, label: t("recipes.page.adding.all"), ...countOf(counted?.everyShown) },
          {
            value: Kept.Recipes,
            label: t("recipes.page.adding.recipes"),
            ...countOf(counted?.recipesShown),
            badge: RECIPE_BADGE,
          },
          {
            value: Kept.Ingredients,
            label: t("recipes.page.adding.ingredients"),
            ...countOf(counted?.ingredientsShown),
            badge: TYPE_SHOWN.ingredient,
          },
        ],
      }}
    />
  );
}
