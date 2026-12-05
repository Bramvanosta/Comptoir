import {
  Badge,
  BadgeColour,
  Button,
  ButtonType,
  ButtonVariant,
  ChefHatIcon,
  Field,
  FieldType,
  hueOfIcon,
  iconOfKey,
  LayersIcon,
  ListAddRow,
  ListFormRow,
  PlusIcon,
  type Proposal,
  ProposalField,
  SearchIcon,
  Select,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type FocusEvent,
  type KeyboardEvent,
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { TYPE_SHOWN } from "../purchasing/article-types.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { CATEGORY_COLOUR } from "./category-shown.ts";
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

/**
 * The badge of what is chosen, as its line will show it: an article's own icon in the hue the
 * catalogue gives it, or else its type's; a recipe's own icon in the hue of its category, grey in
 * none; a new ingredient the badge of its type, its icon not known before the core creates it.
 */
function badgeOfChosen(chosen: Chosen, { categories }: RecipeShown): BadgeShown {
  if (chosen.kind === "creation") {
    return TYPE_SHOWN.ingredient;
  }
  if (chosen.kind === "ingredient") {
    const { colour, icon } = TYPE_SHOWN[chosen.type];
    return { colour: hueOfIcon(chosen.icon, colour), icon: iconOfKey(chosen.icon, icon) };
  }
  const category = chosen.categoryId === null ? undefined : categories.get(chosen.categoryId);
  return {
    colour: category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour],
    icon: iconOfKey(chosen.icon, ChefHatIcon),
  };
}

/**
 * What a proposal of the adder says under its name: its kind, and whether the recipe has it
 * already; its price or its cost is its value, at its end.
 */
function kindOf(t: TFunction, proposal: ComponentProposal): string {
  const kind =
    proposal.kind === "ingredient"
      ? t(TYPE_SHOWN[proposal.type].label)
      : t("recipes.page.nestedRecipe");
  return proposal.isInTheRecipe
    ? [kind, t("recipes.page.adding.inTheRecipe")].join(t("recipes.page.adding.separator"))
    : kind;
}

/** What a proposal is worth, at its end: the price of an article, or the cost of a recipe. */
function worthOf(t: TFunction, proposal: ComponentProposal): string {
  return proposal.kind === "ingredient"
    ? (proposal.unitPriceShown ?? t("recipes.page.adding.withoutPrice"))
    : proposal.costPerUnitShown;
}

/**
 * What a proposal is, said under its name in one text: its kind, its price or its cost, whether it
 * is in, as the draft of a recipe read from a photo proposes it.
 */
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

/** What is chosen is said to be under its name while it is dosed: a new ingredient, or nothing. */
function saidOfChosen(t: TFunction, chosen: Chosen): string | undefined {
  return chosen.kind === "creation" ? t("recipes.page.adding.newIngredient") : undefined;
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
  const said = saidOfChosen(t, chosen);
  return (
    <form
      className="component-adder-dosing"
      noValidate
      onSubmit={submit}
      onKeyDown={leaveOnEscape}
      aria-label={t("recipes.page.adding.dosing", { name })}
    >
      <Badge colour={badge.colour} icon={badge.icon} />
      <span className="component-adder-what">
        <strong>{name}</strong>
        {said === undefined ? null : <span className="component-adder-said">{said}</span>}
      </span>
      <span className="component-adder-quantity">
        <Field
          label={t("recipes.page.adding.quantity", { name })}
          isLabelHidden
          type={FieldType.Decimal}
          value={typed}
          onValueChange={setTyped}
          ref={quantityInput}
          required
          {...(refusal.quantity === undefined ? {} : { error: refusal.quantity })}
        />
      </span>
      <span className="component-adder-unit">
        <Select
          label={t("recipes.page.adding.unit", { name })}
          isLabelHidden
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
      </span>
      <Button onClick={onCancel}>{t("recipes.page.adding.cancel")}</Button>
      <Button
        type={ButtonType.Submit}
        variant={ButtonVariant.Primary}
        busy={isAdding ? t("recipes.page.adding.adding") : undefined}
      >
        {t("recipes.page.adding.add")}
      </Button>
      {refusal.form === undefined ? null : (
        <p className="component-adder-refusal" role="alert">
          {refusal.form}
        </p>
      )}
    </form>
  );
}

/**
 * What the field proposes: the proposals of the chip chosen, each with its icon, its kind and its
 * value, then the creation of the name, with the key that chooses it when it is alone.
 */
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
      detail: kindOf(t, proposal),
      value: worthOf(t, proposal),
      badge: badgeOfChosen(chosenOf(proposal), shown),
    }));
  const creation = {
    key: CREATION_KEY,
    label: t("recipes.page.adding.create", { name: given.typed.trim() }),
    detail: t("recipes.page.adding.newIngredientInGrams"),
    icon: PlusIcon,
    ...(kept.length === 0 ? { keys: t("recipes.page.adding.chooseKeys") } : {}),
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

/** Where the adder is: its row at rest, its field searching, or the dosing of what is chosen. */
const Stage = { Rest: "rest", Searching: "searching" } as const;
type Stage = (typeof Stage)[keyof typeof Stage];

/**
 * The field that searches what to add, in its row: its glass, then the `ProposalField` of the
 * components: a few letters ask the core what the recipe may take, the articles with their price
 * and the recipes with their cost, filtered by kind with chips; the arrows walk the list and Enter
 * chooses, a name that matches nothing being created as an ingredient. Escape on the field left
 * empty, or the focus leaving it empty, puts the row back at rest.
 */
function Search({
  shown,
  typed,
  onTyped,
  onChosen,
  onLeft,
  search,
}: {
  readonly shown: RecipeShown;
  readonly typed: string;
  readonly onTyped: (typed: string) => void;
  readonly onChosen: (chosen: Chosen) => void;
  /** Back at rest; the list it is in, when the focus goes back to its row. */
  readonly onLeft: (focusIn: Element | null) => void;
  readonly search: RefObject<HTMLInputElement | null>;
}): ReactElement {
  const { t } = useTranslation();
  const [kept, setKept] = useState<Kept>(Kept.All);
  const asked = useComponentProposals(shown.recipe.id, typed);
  const { proposals, counted } = asked;
  const isAsked = asked.status !== ProposalsStatus.None && asked.askedFor !== "";
  const isAnswered = isAsked && asked.status !== ProposalsStatus.Failed;
  const isNoneProposed = isAnswered && proposals.length === 0;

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
    onChosen(
      proposal === undefined ? { kind: "creation", name: typed.trim() } : chosenOf(proposal),
    );
  }

  function leaveOnEscape(event: KeyboardEvent<HTMLDivElement>): void {
    if (event.key === "Escape" && !event.defaultPrevented && typed === "") {
      event.preventDefault();
      onLeft(event.currentTarget.closest("ul"));
    }
  }

  function leaveOnBlur(event: FocusEvent<HTMLDivElement>): void {
    const goneTo = event.relatedTarget;
    const isStillIn = goneTo instanceof Node && event.currentTarget.contains(goneTo);
    if (!isStillIn && typed === "") {
      onLeft(null);
    }
  }

  const countOf = (shown: string | undefined) => (shown === undefined ? {} : { count: shown });
  const isListed = isAnswered && proposals.length > 0;
  return (
    <ListFormRow>
      {/* Its keys and its focus are those of the field it holds. */}
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the field it holds takes the keys. */}
      <div className="component-adder-search" onKeyDown={leaveOnEscape} onBlur={leaveOnBlur}>
        <SearchIcon aria-hidden className="component-adder-glass" />
        <ProposalField
          ref={search}
          label={t("recipes.page.adding.field")}
          listLabel={t("recipes.page.adding.proposals")}
          value={typed}
          onValueChange={onTyped}
          maxLength={LONGEST_SEARCH}
          proposals={isAsked ? proposalsOf(t, shown, { asked, kept, typed }) : []}
          onChoose={choose}
          status={statusOf(t, asked)}
          {...(asked.status === ProposalsStatus.Failed
            ? { notice: t("recipes.page.adding.failed") }
            : {})}
          {...(isNoneProposed ? { heading: t("recipes.page.adding.none") } : {})}
          {...(isListed
            ? {
                chips: {
                  label: t("recipes.page.adding.kinds"),
                  value: kept,
                  onValueChange: (value: string) => isKept(value) && setKept(value),
                  chips: [
                    {
                      value: Kept.All,
                      label: t("recipes.page.adding.all"),
                      ...countOf(counted?.everyShown),
                    },
                    {
                      value: Kept.Ingredients,
                      label: t("recipes.page.adding.ingredients"),
                      ...countOf(counted?.ingredientsShown),
                    },
                    {
                      value: Kept.Recipes,
                      label: t("recipes.page.adding.recipes"),
                      ...countOf(counted?.recipesShown),
                    },
                  ],
                },
                hints: [
                  t("recipes.page.adding.hintWalk"),
                  t("recipes.page.adding.hintDose"),
                  t("recipes.page.adding.hintKinds"),
                ],
              }
            : {})}
        />
      </div>
    </ListFormRow>
  );
}

/**
 * The last row of the components, which adds one (CPT-07.11, CPT-25.18): at rest a `ListAddRow`,
 * its keys shown, which opens the search in its place, a `ListFormRow`; what is chosen there is
 * then dosed in the same row, its quantity and its unit, and Enter or "Ajouter" adds the line last;
 * the field is then empty and keeps the focus, for the next.
 */
export function ComponentAdder({ shown, onAdded }: ComponentAdderProps): ReactElement {
  const { t } = useTranslation();
  const [stage, setStage] = useState<Stage>(Stage.Rest);
  const [typed, setTyped] = useState("");
  const [chosen, setChosen] = useState<Chosen | undefined>(undefined);
  const search = useRef<HTMLInputElement>(null);
  // Where the focus goes once the adder is drawn again: its field, or the row at rest of the list.
  const focusTo = useRef<"search" | Element | undefined>(undefined);

  useEffect(() => {
    const to = focusTo.current;
    if (to === "search" && chosen === undefined && stage === Stage.Searching) {
      focusTo.current = undefined;
      search.current?.focus();
    } else if (to instanceof Element && stage === Stage.Rest) {
      focusTo.current = undefined;
      to.querySelector<HTMLElement>(".ui-row-add")?.focus();
    }
  }, [chosen, stage]);

  // "Ajouter un composant" (⇧⌘A) in the menu Recette opens the search as the row at rest does, or
  // brings the focus back to it; a component being dosed is left as it is.
  useMenuItem(MenuItem.AddComponent, () => {
    if (chosen !== undefined) {
      return;
    }
    focusTo.current = "search";
    if (stage === Stage.Searching) {
      search.current?.focus();
    } else {
      setStage(Stage.Searching);
    }
  });

  function backToSearch(emptied: boolean): void {
    focusTo.current = "search";
    if (emptied) {
      setTyped("");
    }
    setChosen(undefined);
  }

  if (chosen !== undefined) {
    return (
      <ListFormRow>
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
      </ListFormRow>
    );
  }
  if (stage === Stage.Rest) {
    return (
      <ListAddRow
        icon={SearchIcon}
        shortcut={t("recipes.page.adding.keys")}
        onAdd={() => {
          focusTo.current = "search";
          setStage(Stage.Searching);
        }}
      >
        {t("recipes.page.adding.field")}
      </ListAddRow>
    );
  }
  return (
    <Search
      shown={shown}
      typed={typed}
      onTyped={setTyped}
      onChosen={setChosen}
      onLeft={(focusIn) => {
        focusTo.current = focusIn ?? undefined;
        setStage(Stage.Rest);
      }}
      search={search}
    />
  );
}
