import {
  Badge,
  BadgeColour,
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  FlameIcon,
  HandIcon,
  type Proposal,
  ProposalField,
  Select,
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
import { chosenOf } from "../recipes/component-adding.ts";
import { CREATION_BADGE, RECIPE_BADGE, saidOf } from "../recipes/component-adder.tsx";
import { LONGEST_SEARCH, useDraftProposals } from "../recipes/component-proposals.ts";
import { CREATED_FROM_A_PHOTO } from "../recipes/created-from-a-photo.ts";
import { isUnit, PIECE, UNITS } from "../recipes/typed-yield.ts";
import { Path } from "../routes/paths.ts";
import { LONGEST_NAME, LONGEST_NOUN } from "../typed-lengths.ts";
import {
  creationOf,
  isToReview,
  type KeptDraft,
  type KeptLine,
  keptOf,
  lineChosen,
  placeOf,
  toReviewLeft,
} from "./draft-kept.ts";
import "../recipes/recipe-steps.css";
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

/** The badge of a line: a warning while it is to review, otherwise what it is a quantity of. */
function LineBadge({ line }: { readonly line: KeptLine }): ReactElement {
  if (isToReview(line)) {
    return <Badge colour={BadgeColour.Incomplete} icon={TriangleAlertIcon} />;
  }
  const shown = line.content.kind === "recipe" ? RECIPE_BADGE : TYPE_SHOWN.ingredient;
  return <Badge colour={shown.colour} icon={shown.icon} />;
}

type DraftLineProps = {
  readonly line: KeptLine;
  readonly refused: { readonly quantity?: string; readonly line?: string } | undefined;
  readonly onChange: (line: KeptLine) => void;
};

/**
 * A line of the draft: what it is a quantity of, which a click changes, "Nouvel article" for an
 * ingredient to create, what was read quoted, and why it is to review while it is; its quantity
 * and its unit; and the action that leaves it, or takes it back once left.
 */
function DraftLineRow({ line, refused, onChange }: DraftLineProps): ReactElement {
  const { t } = useTranslation();
  const [isSearching, setIsSearching] = useState(false);
  const name = nameOf(t, line);
  const toReview = isToReview(line);
  const said: ReactNode = toReview ? (
    <>
      <em>{line.read.readShown}</em> {line.read.toReviewShown}
    </>
  ) : (
    <em>{line.read.readShown}</em>
  );
  return (
    <li
      className="draft-line"
      data-review={toReview ? "" : undefined}
      data-left={line.isLeft ? "" : undefined}
    >
      <LineBadge line={line} />
      <div className="draft-line-what">
        {isSearching ? (
          <LineSearch
            line={line}
            onChosen={(chosen) => {
              setIsSearching(false);
              onChange(chosen);
            }}
            onCancel={() => setIsSearching(false)}
          />
        ) : (
          <p className="draft-line-name">
            <button
              type="button"
              className="draft-line-change"
              aria-label={t("recipes.photo.draft.change", { name })}
              disabled={line.isLeft}
              onClick={() => setIsSearching(true)}
            >
              <strong>{name}</strong>
            </button>
            {line.read.note === null ? null : (
              <span>{t("recipes.photo.draft.note", { note: line.read.note })}</span>
            )}
            {line.content.kind === "new_ingredient" ? (
              <Tag tone={TagTone.Warn}>{t("recipes.photo.draft.newArticle")}</Tag>
            ) : null}
          </p>
        )}
        <p className="draft-line-read">{line.isLeft ? t("recipes.photo.draft.left") : said}</p>
        {refused?.line === undefined ? null : (
          <p className="draft-line-refusal" role="alert">
            {refused.line}
          </p>
        )}
      </div>
      <div className="draft-line-quantity">
        <Field
          label={t("recipes.photo.draft.quantity", { name })}
          isLabelHidden
          type={FieldType.Decimal}
          value={line.quantity}
          placeholder="?"
          disabled={line.isLeft}
          onValueChange={(quantity) => onChange({ ...line, quantity })}
          {...(refused?.quantity === undefined ? {} : { error: refused.quantity })}
        />
        <span className="draft-line-unit">{t(`recipes.photo.draft.unit.${line.unit}`)}</span>
      </div>
      <div className="draft-line-action">
        {line.isLeft ? (
          <Button
            size={ButtonSize.Small}
            aria-label={t("recipes.photo.draft.takeBackLine", { name })}
            onClick={() => onChange({ ...line, isLeft: false })}
          >
            {t("recipes.photo.draft.takeBack")}
          </Button>
        ) : toReview ? (
          <Button
            size={ButtonSize.Small}
            aria-label={t("recipes.photo.draft.leaveLine", { name })}
            onClick={() => onChange({ ...line, isLeft: true })}
          >
            {t("recipes.photo.draft.leave")}
          </Button>
        ) : (
          <Button
            variant={ButtonVariant.Quiet}
            size={ButtonSize.Small}
            isSquare
            aria-label={t("recipes.photo.draft.leaveLine", { name })}
            onClick={() => onChange({ ...line, isLeft: true })}
          >
            <XIcon />
          </Button>
        )}
      </div>
    </li>
  );
}

/** A step of the draft, numbered, with the pills of its times as the core wrote them. */
function DraftStepRow({
  step,
  number,
}: {
  readonly step: DraftStep;
  readonly number: number;
}): ReactElement {
  const { t } = useTranslation();
  const hasNoTime = step.workingShown === null && step.appliance === null;
  return (
    <li className="draft-step">
      <span className="draft-step-number">{number}</span>
      <div>
        <p>{step.text}</p>
        <p className="draft-step-pills">
          {step.workingShown === null ? null : (
            <span className="recipe-step-pill">
              <HandIcon aria-hidden />
              {t("recipes.steps.working", { time: step.workingShown })}
            </span>
          )}
          {step.appliance === null ? null : (
            <span className="recipe-step-pill">
              <FlameIcon aria-hidden />
              {t("recipes.steps.appliance", {
                name: step.appliance.name,
                time: step.appliance.timeShown,
              })}
            </span>
          )}
          {hasNoTime ? (
            <span className="recipe-step-pill recipe-step-pill-none">
              {t("recipes.photo.draft.noTime")}
            </span>
          ) : null}
        </p>
      </div>
    </li>
  );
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
 * created: its name, its yield and its category, its lines, each with what was read and its
 * quantity, those to review in orange with why, counted above and beside the button; its steps
 * with their times. A line may be left, and taken back; a line to review that is not settled is
 * left out. "Créer la recette" sends what is kept, says a refusal on its field and, once created,
 * opens the page of the recipe with the banner of the articles created.
 */
export function RecipeDraftForm({
  id,
  draft,
  onCancel,
}: {
  /** The identifier of the form, which the button of the head of the screen submits. */
  readonly id: string;
  readonly draft: RecipeDraft;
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
    const { creation, sentLines } = creationOf(kept, draft.steps);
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
    setKept({ ...kept, lines: kept.lines.map((one, at) => (at === index ? line : one)) });
  }

  const actions = (
    <>
      <Button onClick={onCancel}>{t("recipes.photo.cancel")}</Button>
      <Button
        type={ButtonType.Submit}
        variant={ButtonVariant.Primary}
        busy={isCreating ? t("recipes.photo.draft.creating") : undefined}
      >
        {t("recipes.photo.draft.create")}
      </Button>
    </>
  );
  const errorOf = (said: string | undefined) => (said === undefined ? {} : { error: said });
  return (
    <form
      id={id}
      className="draft"
      noValidate
      onSubmit={submit}
      aria-label={t("recipes.photo.title")}
    >
      {leftShown === null ? null : (
        <p className="draft-to-review" role="status">
          <TriangleAlertIcon aria-hidden />
          <span>
            <strong>{t("recipes.photo.draft.toReviewLeft", { left: leftShown })}</strong>{" "}
            {t("recipes.photo.draft.toReviewHint")}
          </span>
        </p>
      )}
      <div className="draft-fields">
        <div className="draft-name">
          <Field
            label={t("recipes.photo.draft.name")}
            value={kept.name}
            onValueChange={(name) => setKept({ ...kept, name })}
            maxLength={LONGEST_NAME}
            required
            {...errorOf(refusal.name)}
          />
        </div>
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
      </div>
      <div className="draft-category">
        <Select
          label={t("recipes.photo.draft.category")}
          options={[
            { value: "", label: t("recipes.photo.draft.noCategory") },
            ...categories.map((category) => ({ value: category.id, label: category.name })),
          ]}
          value={kept.categoryId ?? ""}
          onValueChange={(id) => setKept({ ...kept, categoryId: id === "" ? null : id })}
          required
        />
      </div>
      <section aria-labelledby="draft-components">
        <h2 id="draft-components">{t("recipes.photo.draft.components")}</h2>
        <ul className="draft-lines">
          {kept.lines.map((line, index) => (
            <DraftLineRow
              // The lines of a draft never move: their place is who they are.
              // biome-ignore lint/suspicious/noArrayIndexKey: see above
              key={index}
              line={line}
              refused={refusal.lines?.get(index)}
              onChange={(changed) => lineChanged(index, changed)}
            />
          ))}
        </ul>
        <p className="draft-hint">{t("recipes.photo.draft.componentsHint")}</p>
      </section>
      {draft.steps.length === 0 ? null : (
        <section aria-labelledby="draft-steps">
          <h2 id="draft-steps">{t("recipes.photo.draft.steps")}</h2>
          <ol className="draft-steps">
            {draft.steps.map((step, index) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: the steps of a draft never move
              <DraftStepRow key={index} step={step} number={index + 1} />
            ))}
          </ol>
          <p className="draft-hint">{t("recipes.photo.draft.stepsHint")}</p>
        </section>
      )}
      {refusal.form === undefined ? null : (
        <p className="draft-refusal" role="alert">
          {refusal.form}
        </p>
      )}
      <div className="draft-foot">
        {leftShown === null ? null : <span className="draft-foot-count">{leftShown}</span>}
        {actions}
      </div>
    </form>
  );
}
