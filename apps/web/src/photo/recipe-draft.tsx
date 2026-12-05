import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Callout,
  CalloutTone,
  ChefHatIcon,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  hueOfIcon,
  IconButton,
  InlineField,
  iconOfKey,
  Line,
  Lines,
  List,
  ListFormRow,
  ListRow,
  type Proposal,
  ProposalField,
  RowTone,
  Select,
  SheetActions,
  SheetPart,
  SparklesIcon,
  Tag,
  TagTone,
  TriangleAlertIcon,
  XIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type ReactNode,
  type SubmitEvent,
  useEffect,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type { Category, DraftStep, ErrorDto, RecipeDraft } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { TYPE_SHOWN } from "../purchasing/article-types.ts";
import { CATEGORY_COLOUR } from "../recipes/category-shown.ts";
import { chosenOf } from "../recipes/component-adding.ts";
import { CREATION_BADGE, RECIPE_BADGE, saidOf } from "../recipes/component-adder.tsx";
import type { BadgeShown } from "../recipes/component-line.tsx";
import { LONGEST_SEARCH, useDraftProposals } from "../recipes/component-proposals.ts";
import { CREATED_FROM_A_PHOTO } from "../recipes/created-from-a-photo.ts";
import { isUnit, PIECE, UNITS } from "../recipes/typed-yield.ts";
import { Path } from "../routes/paths.ts";
import { LONGEST_NAME, LONGEST_NOUN } from "../typed-lengths.ts";
import {
  categoryProposed,
  creationOf,
  isToReview,
  type KeptDraft,
  type KeptLine,
  keptOf,
  lineChosen,
  NEW_CATEGORY,
  placeOf,
  toReviewLeft,
} from "./draft-kept.ts";
import "./recipe-draft.css";

/** Why the creation was refused: on a field of the recipe, on a field of a line, or for the form. */
type Refusal = {
  readonly name?: string;
  readonly quantity?: string;
  readonly noun?: string;
  readonly lines?: ReadonlyMap<number, { readonly quantity?: string; readonly line?: string }>;
  readonly form?: string;
};

const CREATION_KEY = "creation";

/** What is said of a refusal of the creation, on the field it names. */
function refusalOf(t: TFunction, error: ErrorDto, sentLines: readonly number[]): Refusal {
  if (error.kind === "recipe_name_already_used") {
    return {
      name:
        error.data.recipe === undefined
          ? t("recipes.creation.nameUsedByAnother")
          : t("recipes.creation.nameUsed", { name: error.data.recipe.name }),
    };
  }
  if (error.kind !== "invalid_input") {
    return { form: t("recipes.creation.unexpected") };
  }
  const { field, reason } = error.data;
  const isEmpty = reason === "empty";
  const place = placeOf(field, sentLines);
  switch (place.on) {
    case "name":
      return {
        name: t(isEmpty ? "recipes.creation.nameMissing" : "recipes.creation.nameRefused"),
      };
    case "quantity":
      return {
        quantity: t(isEmpty ? "recipes.yield.quantityMissing" : "recipes.yield.quantityRefused"),
      };
    case "noun":
      return { noun: t(isEmpty ? "recipes.yield.nounMissing" : "recipes.yield.nounRefused") };
    case "line": {
      const said =
        place.field === "quantity"
          ? {
              quantity: t(
                isEmpty
                  ? "recipes.photo.draft.quantityMissing"
                  : "recipes.photo.draft.quantityRefused",
              ),
            }
          : {
              line: t(
                place.field === "note"
                  ? "recipes.photo.draft.noteRefused"
                  : "recipes.photo.draft.contentRefused",
              ),
            };
      return { lines: new Map([[place.line, said]]) };
    }
    default:
      return {
        form: t(
          field.startsWith("steps.")
            ? "recipes.photo.draft.stepRefused"
            : "recipes.creation.unexpected",
        ),
      };
  }
}

/**
 * The mark of what the reading proposed in the place of what the sheet writes: the sparkles,
 * named "Interprété par l'IA" for assistive technology. A value taken as written has none.
 */
function InterpretedMark(): ReactElement {
  const { t } = useTranslation();
  return (
    <span
      className="draft-interpreted"
      role="img"
      aria-label={t("recipes.photo.draft.interpreted")}
    >
      <SparklesIcon />
    </span>
  );
}

/** What is said under a field whose value the reading proposed: the mark, then what was read. */
function readUnder(readShown: string | null): ReactNode {
  return readShown === null ? undefined : (
    <>
      <InterpretedMark /> {readShown}
    </>
  );
}

/** The name of the line: what it is a quantity of, or that it could not be read. */
function nameOf(t: TFunction, line: KeptLine): string {
  return line.content.kind === "unknown" ? t("recipes.photo.draft.illegible") : line.content.name;
}

/** The proposals of the search of a line, then the creation of the name typed. */
function proposalsOf(
  t: TFunction,
  proposals: ReturnType<typeof useDraftProposals>,
  typed: string,
): readonly Proposal[] {
  const kept = proposals.proposals.map((proposal) => ({
    key: `${proposal.kind}-${proposal.id}`,
    label: proposal.name,
    detail: saidOf(t, proposal),
    badge: proposal.kind === "ingredient" ? TYPE_SHOWN[proposal.type] : RECIPE_BADGE,
  }));
  return [
    ...kept,
    {
      key: CREATION_KEY,
      label: t("recipes.page.adding.create", { name: typed.trim() }),
      detail: t("recipes.page.adding.newIngredient"),
      badge: CREATION_BADGE,
    },
  ];
}

/**
 * The field that changes what a line is a quantity of, as the adder of a component proposes it:
 * a few letters ask the core, an article or a recipe is chosen, or the name typed is created.
 */
function LineSearch({
  line,
  onChosen,
  onCancel,
}: {
  readonly line: KeptLine;
  readonly onChosen: (line: KeptLine) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState("");
  const asked = useDraftProposals(typed);
  const search = useRef<HTMLInputElement>(null);

  useEffect(() => {
    search.current?.focus();
  }, []);

  function choose(key: string): void {
    const isOfTheTextTyped = asked.askedFor === typed.trim();
    const proposal = isOfTheTextTyped
      ? asked.proposals.find((one) => `${one.kind}-${one.id}` === key)
      : undefined;
    onChosen(
      lineChosen(
        line,
        proposal === undefined ? { kind: "creation", name: typed.trim() } : chosenOf(proposal),
      ),
    );
  }

  const isAsked = asked.askedFor !== "";
  return (
    <div className="draft-line-search">
      <ProposalField
        ref={search}
        label={t("recipes.photo.draft.search")}
        listLabel={t("recipes.page.adding.proposals")}
        value={typed}
        onValueChange={setTyped}
        maxLength={LONGEST_SEARCH}
        proposals={isAsked ? proposalsOf(t, asked, typed) : []}
        onChoose={choose}
        status={
          asked.counted === undefined
            ? ""
            : t("recipes.page.adding.count", { proposals: asked.counted.proposalsShown })
        }
      />
      <Button variant={ButtonVariant.Quiet} size={ButtonSize.Small} onClick={onCancel}>
        {t("recipes.page.adding.cancel")}
      </Button>
    </div>
  );
}

/**
 * The badge of a line, as the adder draws what it proposes: a warning while it is to review; an
 * article's own icon in the hue the catalogue gives it; a recipe's own icon in the hue of its
 * category, grey in none; a new ingredient the icon it will have once created, or the badge of
 * its type for a name typed.
 */
function badgeOf(line: KeptLine, categories: readonly Category[]): BadgeShown {
  const { content } = line;
  if (isToReview(line) || content.kind === "unknown") {
    return { colour: BadgeColour.Incomplete, icon: TriangleAlertIcon };
  }
  const ingredient = TYPE_SHOWN.ingredient;
  if (content.kind === "recipe") {
    const category = categories.find((one) => one.id === content.categoryId);
    return {
      colour: category === undefined ? BadgeColour.Grey : CATEGORY_COLOUR[category.colour],
      icon: iconOfKey(content.icon, ChefHatIcon),
    };
  }
  if (content.icon === undefined) {
    return ingredient;
  }
  return {
    colour: hueOfIcon(content.icon, ingredient.colour),
    icon: iconOfKey(content.icon, ingredient.icon),
  };
}

type DraftLineProps = {
  readonly line: KeptLine;
  readonly categories: readonly Category[];
  readonly refused: { readonly quantity?: string; readonly line?: string } | undefined;
  readonly onChange: (line: KeptLine) => void;
};

/**
 * A line of the draft, as Prune A draws the components read from a photo: the icon of its article,
 * what it is a quantity of, which a click changes, its note, what was read quoted under it, and
 * why it is to review in orange while it is; "à créer" for an ingredient to create; its quantity
 * and its unit, edited in place; and the action that leaves it, or takes it back once left.
 */
function DraftLineRow({ line, categories, refused, onChange }: DraftLineProps): ReactElement {
  const { t } = useTranslation();
  const [isSearching, setIsSearching] = useState(false);
  const name = nameOf(t, line);
  const toReview = isToReview(line);
  const badge = badgeOf(line, categories);
  // The mark while the line is what the reading proposed, until the person chooses another.
  const read = line.read.content;
  const isInterpreted =
    line.read.isInterpreted &&
    read.kind !== "unknown" &&
    line.content.kind !== "unknown" &&
    line.content.name === read.name;
  if (isSearching) {
    return (
      <ListFormRow>
        <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Line} />
        <LineSearch
          line={line}
          onChosen={(chosen) => {
            setIsSearching(false);
            onChange(chosen);
          }}
          onCancel={() => setIsSearching(false)}
        />
      </ListFormRow>
    );
  }
  const unit = t(`recipes.photo.draft.unit.${line.unit}`);
  const title = (
    <span className="draft-line-name" data-left={line.isLeft ? "" : undefined}>
      {isInterpreted ? (
        <>
          <InterpretedMark />{" "}
        </>
      ) : null}
      <button
        type="button"
        className="draft-line-change"
        aria-label={t("recipes.photo.draft.change", { name })}
        disabled={line.isLeft}
        onClick={() => setIsSearching(true)}
      >
        {name}
      </button>
      {line.read.note === null ? null : (
        <span className="draft-line-note">
          {t("recipes.photo.draft.note", { note: line.read.note })}
        </span>
      )}
    </span>
  );
  const subtitle = (
    <>
      {line.isLeft ? (
        t("recipes.photo.draft.left")
      ) : (
        <>
          <em>{line.read.readShown}</em>
          {toReview ? ` ${line.read.toReviewShown ?? ""}` : null}
        </>
      )}
      {refused?.line === undefined ? null : (
        <span className="draft-line-refusal" role="alert">
          {refused.line}
        </span>
      )}
    </>
  );
  return (
    <ListRow
      badge={{ ...badge, size: BadgeSize.Line }}
      title={title}
      subtitle={subtitle}
      {...(toReview ? { subtitleTone: RowTone.Warn } : {})}
    >
      {line.content.kind === "new_ingredient" && !line.isLeft ? (
        <Tag tone={TagTone.Warn}>{t("recipes.photo.draft.newArticle")}</Tag>
      ) : null}
      {line.isLeft ? (
        <s className="draft-line-quantity">
          {line.quantity === "" ? unit : `${line.quantity} ${unit}`}
        </s>
      ) : (
        <span className="draft-line-quantity">
          <InlineField
            label={t("recipes.photo.draft.quantity", { name })}
            type={FieldType.Decimal}
            value={line.quantity}
            placeholder="?"
            after={unit}
            onCommit={(quantity) => {
              onChange({ ...line, quantity });
              return Promise.resolve(true);
            }}
            {...(refused?.quantity === undefined ? {} : { error: refused.quantity })}
          />
        </span>
      )}
      {line.isLeft ? (
        <Button
          size={ButtonSize.Small}
          aria-label={t("recipes.photo.draft.takeBackLine", { name })}
          onClick={() => onChange({ ...line, isLeft: false })}
        >
          {t("recipes.photo.draft.takeBack")}
        </Button>
      ) : (
        <IconButton
          icon={XIcon}
          size={ButtonSize.Small}
          label={t("recipes.photo.draft.leaveLine", { name })}
          onClick={() => onChange({ ...line, isLeft: true })}
        />
      )}
    </ListRow>
  );
}

/**
 * A step of the draft, its text and its times as the core wrote them, or that it has none: the
 * mark before a text the reading proposed, and what was read under it.
 */
function DraftStepLine({ step }: { readonly step: DraftStep }): ReactElement {
  const { t } = useTranslation();
  const times = [
    step.workingShown === null ? null : t("recipes.steps.working", { time: step.workingShown }),
    step.restingShown === null ? null : t("recipes.steps.resting", { time: step.restingShown }),
    step.appliance === null
      ? null
      : t("recipes.steps.appliance", {
          name: step.appliance.name,
          time: step.appliance.timeShown,
        }),
  ].filter((time) => time !== null);
  const label =
    step.textReadShown === null ? (
      step.text
    ) : (
      <>
        <InterpretedMark /> {step.text}
      </>
    );
  return (
    <Line
      label={label}
      {...(step.textReadShown === null ? {} : { detail: step.textReadShown })}
      value={
        times.length === 0
          ? t("recipes.photo.draft.noTime")
          : times.join(t("recipes.photo.draft.timesSeparator"))
      }
    />
  );
}

/**
 * The options of the category: none, the categories of the station, and the one the reading
 * proposed when it is not among them yet: a new one, or one of the station before they are read.
 */
function categoryOptions(
  t: TFunction,
  categories: readonly Category[],
  proposed: RecipeDraft["category"],
): readonly { readonly value: string; readonly label: string }[] {
  const listed = categories.map((category) => ({ value: category.id, label: category.name }));
  const isMissing =
    proposed !== null &&
    (proposed.kind === "new" || !categories.some((category) => category.id === proposed.id));
  const added =
    proposed === null || !isMissing
      ? []
      : [{ value: proposed.kind === "new" ? NEW_CATEGORY : proposed.id, label: proposed.name }];
  return [{ value: "", label: t("recipes.photo.draft.noCategory") }, ...listed, ...added];
}

/** The categories a recipe may be put in, read once; none while they are not read. */
function useCategories(): readonly Category[] {
  const [categories, setCategories] = useState<readonly Category[]>([]);
  useEffect(() => {
    let isShown = true;
    desktopApi.listCategories().then(
      (read) => {
        if (isShown) {
          setCategories(read.categories);
        }
      },
      () => undefined,
    );
    return () => {
      isShown = false;
    };
  }, []);
  return categories;
}

/**
 * The draft of the recipe read from the photo (CPT-24.9), which the person checks before it is
 * created, as Prune A draws it in its sheet: the photo at the start; beside it, the lines to review
 * counted, the name, the category and the yield; its lines, each with what was read and its
 * quantity, those to review in orange with why; its steps with their times. A line may be left,
 * and taken back; a line to review that is not settled is left out. "Créer la recette" sends what
 * is kept, says a refusal on its field and, once created, opens the page of the recipe with the
 * banner of the articles created.
 */
export function RecipeDraftForm({
  draft,
  photo,
  above,
  onCancel,
}: {
  readonly draft: RecipeDraft;
  /** The photo of the sheet, at the start. */
  readonly photo: ReactNode;
  /** What is said above the draft: that the core did not answer. */
  readonly above?: ReactNode;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const categories = useCategories();
  const [kept, setKept] = useState<KeptDraft>(() => keptOf(draft, t("recipes.yield.firstNoun")));
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isCreating, setIsCreating] = useState(false);
  const isUnderWay = useRef(false);
  const left = toReviewLeft(kept);
  const leftShown = draft.toReviewLeftShown[left] ?? null;

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsCreating(true);
    const { creation, sentLines } = creationOf(kept, draft);
    const created = await sent(() => answerOrError(desktopApi.createRecipeFromDraft(creation)));
    isUnderWay.current = false;
    setIsCreating(false);
    if ("data" in created) {
      void navigate(generatePath(Path.Recipe, { id: created.data.id }), {
        state: CREATED_FROM_A_PHOTO(created.data.createdShown),
      });
      return;
    }
    setRefusal(
      "isUnreachable" in created
        ? { form: t("recipes.creation.unreachable") }
        : refusalOf(t, created.failure, sentLines),
    );
  }

  function lineChanged(index: number, line: KeptLine): void {
    setKept((before) => ({
      ...before,
      lines: before.lines.map((one, at) => (at === index ? line : one)),
    }));
  }

  const errorOf = (said: string | undefined) => (said === undefined ? {} : { error: said });
  const nameRead = readUnder(draft.nameReadShown);
  // The mark of the category while it is the one the reading proposed, "à créer" for a new one.
  const isCategoryProposed =
    kept.categoryId !== null && kept.categoryId === categoryProposed(draft);
  const categoryHint = isCategoryProposed ? (
    <>
      <InterpretedMark />
      {draft.category?.kind === "new" ? (
        <>
          {" "}
          <Tag tone={TagTone.Warn}>{t("recipes.photo.draft.newCategory")}</Tag>
        </>
      ) : null}
    </>
  ) : undefined;
  return (
    <form className="draft" noValidate onSubmit={submit} aria-label={t("recipes.photo.title")}>
      <SheetPart>
        <div className="draft-columns">
          {photo}
          <div className="draft-read">
            {above}
            {leftShown === null ? null : (
              <Callout
                tone={CalloutTone.Warn}
                title={t("recipes.photo.draft.toReviewLeft", { left: leftShown })}
                isCompact
              >
                {t("recipes.photo.draft.toReviewHint")}
              </Callout>
            )}
            <div className="draft-fields">
              <Field
                label={t("recipes.photo.draft.name")}
                value={kept.name}
                onValueChange={(name) => setKept({ ...kept, name })}
                maxLength={LONGEST_NAME}
                required
                {...(nameRead === undefined ? {} : { hint: nameRead })}
                {...errorOf(refusal.name)}
              />
              <Select
                label={t("recipes.photo.draft.category")}
                options={categoryOptions(t, categories, draft.category)}
                {...(categoryHint === undefined ? {} : { hint: categoryHint })}
                value={kept.categoryId ?? ""}
                onValueChange={(id) => setKept({ ...kept, categoryId: id === "" ? null : id })}
                required
              />
            </div>
            <FieldGrid columns={FieldGridColumns.Three}>
              <Field
                label={t("recipes.yield.quantity")}
                type={FieldType.Decimal}
                value={kept.quantity}
                onValueChange={(quantity) => setKept({ ...kept, quantity })}
                required
                {...errorOf(refusal.quantity)}
              />
              <Select
                label={t("recipes.yield.unit")}
                options={UNITS.map((unit) => ({ value: unit, label: t(`unit.${unit}`) }))}
                value={kept.unit}
                onValueChange={(unit) => isUnit(unit) && setKept({ ...kept, unit })}
                required
              />
              {kept.unit === PIECE ? (
                <Field
                  label={t("recipes.yield.noun")}
                  value={kept.noun}
                  onValueChange={(noun) => setKept({ ...kept, noun })}
                  maxLength={LONGEST_NOUN}
                  required
                  {...errorOf(refusal.noun)}
                />
              ) : null}
            </FieldGrid>
            <section aria-labelledby="draft-components">
              <h3 id="draft-components" className="ui-label draft-part">
                {t("recipes.photo.draft.components", { count: kept.lines.length })}
              </h3>
              <List>
                {kept.lines.map((line, index) => (
                  <DraftLineRow
                    // The lines of a draft never move: their place is who they are.
                    // biome-ignore lint/suspicious/noArrayIndexKey: see above
                    key={index}
                    line={line}
                    categories={categories}
                    refused={refusal.lines?.get(index)}
                    onChange={(changed) => lineChanged(index, changed)}
                  />
                ))}
              </List>
            </section>
            {draft.steps.length === 0 ? null : (
              <section aria-labelledby="draft-steps">
                <h3 id="draft-steps" className="ui-label draft-part">
                  {t("recipes.photo.draft.steps", { count: draft.steps.length })}
                </h3>
                <Lines>
                  {draft.steps.map((step, index) => (
                    // biome-ignore lint/suspicious/noArrayIndexKey: the steps of a draft never move
                    <DraftStepLine key={index} step={step} />
                  ))}
                </Lines>
              </section>
            )}
            {refusal.form === undefined ? null : (
              <p className="draft-refusal" role="alert">
                {refusal.form}
              </p>
            )}
          </div>
        </div>
      </SheetPart>
      <SheetActions>
        {leftShown === null ? null : <span className="draft-foot-count">{leftShown}</span>}
        <Button onClick={onCancel}>{t("recipes.photo.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isCreating ? t("recipes.photo.draft.creating") : undefined}
        >
          {t("recipes.photo.draft.create")}
        </Button>
      </SheetActions>
    </form>
  );
}
