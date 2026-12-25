import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Callout,
  CalloutTone,
  Field,
  FieldType,
  iconOfKey,
  Menu,
  PlusIcon,
  Select,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  ToggleChips,
  TriangleAlertIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type ReactNode,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type {
  AllergenChoice,
  ArticleChange,
  ArticleFacts,
  ArticleOnItsPage,
  ErrorDto,
  LabelNameShown,
  TypedValues,
  ValuesInTheirFields,
} from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import type { catalog } from "../texts/catalog.ts";
import { badgeOfArticle } from "./article-types.ts";
import "./article-allergens-sheet.css";

/** The seven values per 100 g, in the order of the declaration, the two "dont" under theirs. */
const VALUES = [
  "energy",
  "fat",
  "saturates",
  "carbohydrate",
  "sugars",
  "protein",
  "salt",
] as const satisfies readonly (keyof ValuesInTheirFields)[];
type ValueKey = (typeof VALUES)[number];

/** The values a line of the declaration details: the saturates of the fat, the sugars of the carbohydrate. */
const DETAILS: ReadonlySet<ValueKey> = new Set(["saturates", "sugars"]);

/** The allergens whose kinds the sheet asks for, as Annex II names them. */
const GLUTEN = "gluten";
const NUTS = "nuts";

/** The words of the sheet in the catalogue, and those of its refusals. */
type SheetTexts = (typeof catalog)["purchasing"]["article"]["factsSheet"];
type SheetText = Exclude<keyof SheetTexts, "refused">;
type RefusalText = keyof SheetTexts["refused"];

/** The fields of the sheet a refusal of the core is said on, and the form. */
type FactsField = "labelName" | "allergens" | "cereals" | "nutKinds" | "traces" | ValueKey | "form";
type FactsRefusal = Partial<Record<FactsField, string>>;

/** The fields of the sheet in their order, the first refused taking the focus. */
const FIELDS: readonly Exclude<FactsField, "form">[] = [
  "labelName",
  "allergens",
  "cereals",
  "nutKinds",
  "traces",
  ...VALUES,
];

/** No kind: those sent while their allergen is off, the same list each time. */
const NONE: readonly string[] = [];

/** What a refusal of the core says, on the field it names, in the words of the sheet. */
function refusalOf(t: TFunction, failure: ErrorDto): FactsRefusal {
  const refused = (key: RefusalText): string => t(`purchasing.article.factsSheet.refused.${key}`);
  const onAValue = (field: string): ValueKey | undefined => VALUES.find((value) => value === field);
  switch (failure.kind) {
    case "invalid_label_name":
      return { labelName: refused("labelName") };
    case "kinds_missing":
    case "kinds_without_allergen":
      return failure.data.field === "cereals"
        ? { cereals: refused("cereals") }
        : { nutKinds: refused("nutKinds") };
    case "invalid_traces":
      return { traces: refused("traces") };
    case "incomplete_values": {
      const value = onAValue(failure.data.field);
      return value === undefined ? { form: refused("source") } : { [value]: refused("incomplete") };
    }
    case "invalid_values": {
      const value = onAValue(failure.data.field);
      if (value === undefined) {
        return { form: refused("source") };
      }
      return {
        [value]: refused(value === "saturates" || value === "sugars" ? value : "belowZero"),
      };
    }
    case "invalid_input": {
      const value = onAValue(refusedArgument(failure.data));
      return value === undefined ? { form: refused("failed") } : { [value]: refused("notANumber") };
    }
    case "not_a_food":
      return { form: refused("notAFood") };
    default:
      return { form: refused("failed") };
  }
}

/** The badge of an allergen in a chip, the amber of the allergens of Prune A. */
const badgeOf = (choice: AllergenChoice) => ({
  colour: BadgeColour.Amber,
  icon: iconOfKey(choice.icon, TriangleAlertIcon),
});

/**
 * A field of chips under its label, with a hint and a refusal under them, both tied to the chips
 * for assistive technology; what follows the chips, the rows of the kinds, before the hint.
 */
function ChipsField({
  label,
  hint,
  error,
  children,
}: {
  readonly label: string;
  readonly hint?: string | undefined;
  readonly error?: string | undefined;
  readonly children: (describedBy: string | undefined) => ReactNode;
}): ReactElement {
  const id = useId();
  const ids = [
    ...(hint === undefined ? [] : [`${id}hint`]),
    ...(error === undefined ? [] : [`${id}error`]),
  ];
  return (
    <div className="ui-field article-facts-chips-field">
      <div className="ui-label" aria-hidden="true">
        {label}
      </div>
      {children(ids.length === 0 ? undefined : ids.join(" "))}
      {hint === undefined ? null : (
        <p id={`${id}hint`} className="ui-hint">
          {hint}
        </p>
      )}
      <div aria-live="polite">
        {error === undefined ? null : (
          <div id={`${id}error`} className="ui-error">
            {error}
          </div>
        )}
      </div>
    </div>
  );
}

/** A row of the kinds of an allergen under its chips: the cereals of the gluten, the nuts. */
function KindsRow({
  label,
  choices,
  values,
  onValuesChange,
  error,
  first,
}: {
  readonly label: string;
  readonly choices: readonly { readonly key: string; readonly name: string }[];
  readonly values: readonly string[];
  readonly onValuesChange: (values: readonly string[]) => void;
  readonly error?: string | undefined;
  /** The first chip, which takes the focus when the row is refused. */
  readonly first: (element: HTMLElement | null) => void;
}): ReactElement {
  const id = useId();
  return (
    <div className="article-facts-kinds" data-invalid={error === undefined ? undefined : ""}>
      <span className="ui-label article-facts-kinds-label" aria-hidden="true">
        {label}
      </span>
      <ToggleChips
        label={label}
        chips={choices.map(({ key, name }) => ({ value: key, label: name }))}
        values={values}
        onValuesChange={onValuesChange}
        ref={first}
        {...(error === undefined ? {} : { describedBy: id })}
      />
      <div aria-live="polite" className="article-facts-kinds-error">
        {error === undefined ? null : (
          <div id={id} className="ui-error">
            {error}
          </div>
        )}
      </div>
    </div>
  );
}

/**
 * The line "Sur l'étiquette", as the core writes the name on the label as it is typed: the words
 * it marks bold, the allergens added in brackets when it marks none, and then what that means.
 */
function OnTheLabel({ shown }: { readonly shown: LabelNameShown }): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      <p className="article-facts-on-the-label">
        <span className="ui-label">{t("purchasing.article.factsSheet.onTheLabel")}</span>
        <span>
          {shown.runs.map((run, at) =>
            run.bold ? (
              // biome-ignore lint/suspicious/noArrayIndexKey: the runs are written again as a whole.
              <b key={at}>{run.text}</b>
            ) : (
              // biome-ignore lint/suspicious/noArrayIndexKey: the runs are written again as a whole.
              <span key={at}>{run.text}</span>
            ),
          )}
        </span>
      </p>
      {shown.note === null ? null : (
        <Callout tone={CalloutTone.Info} isCompact>
          <p className="article-facts-note">{shown.note}</p>
        </Callout>
      )}
    </>
  );
}

/** The values a change gives: the seven as typed, a blank one left out, or none to take them away. */
function valuesOf(
  typed: Record<ValueKey, string>,
  wereTyped: boolean,
  source: string,
): Pick<ArticleChange, "nutrition" | "valuesSource"> {
  const given: TypedValues = {};
  for (const key of VALUES) {
    if (typed[key].trim() !== "") {
      given[key] = typed[key];
    }
  }
  if (Object.keys(given).length === 0) {
    return wereTyped ? { nutrition: {} } : {};
  }
  return { nutrition: given, valuesSource: source };
}

/**
 * The form of the sheet, mounted as it opens on the facts of the article as the core holds them.
 * "Enregistrer" sends one `change_article` with every field of the sheet: the article is typed
 * from then on, no chip on meaning it contains none (AL, choice 2); a kind is sent only while its
 * allergen is on. A refusal of the core is said on the field it names, which takes the focus.
 */
function FactsForm({
  article,
  facts,
  labelNameInput,
  onSaved,
  onCancel,
}: {
  readonly article: ArticleOnItsPage;
  readonly facts: ArticleFacts;
  readonly labelNameInput: RefObject<HTMLElement | null>;
  readonly onSaved: (article: ArticleOnItsPage) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const said = (key: SheetText): string => t(`purchasing.article.factsSheet.${key}`);
  const { form } = facts;
  const [labelName, setLabelName] = useState(form.labelName);
  const [allergens, setAllergens] = useState<readonly string[]>(form.allergens);
  const [cereals, setCereals] = useState<readonly string[]>(form.cereals);
  const [nutKinds, setNutKinds] = useState<readonly string[]>(form.nutKinds);
  const [traces, setTraces] = useState<readonly string[]>(form.traces);
  const [values, setValues] = useState<Record<ValueKey, string>>({ ...form.values });
  const [source, setSource] = useState(form.valuesSource ?? form.sourceChoices[0]?.key ?? "");
  const [shown, setShown] = useState<LabelNameShown | undefined>(undefined);
  const [refusal, setRefusal] = useState<FactsRefusal>({});
  const [isSaving, setIsSaving] = useState(false);
  const isUnderWay = useRef(false);
  const fields = useRef(new Map<FactsField, HTMLElement | null>());
  const keep = (field: FactsField) => (element: HTMLElement | null) => {
    fields.current.set(field, element);
  };
  const hasGluten = allergens.includes(GLUTEN);
  const hasNuts = allergens.includes(NUTS);
  const cerealsSent = hasGluten ? cereals : NONE;
  const nutsSent = hasNuts ? nutKinds : NONE;

  // The line "Sur l'étiquette", written by the core as the name and the allergens change; an
  // answer overtaken by a later one is dropped, a name refused shows none.
  const previews = useRef(0);
  const name = form.labelNamePlaceholder;
  useEffect(() => {
    previews.current += 1;
    const preview = previews.current;
    void sent(() =>
      answerOrError(
        desktopApi.previewLabelName({
          name,
          labelName,
          allergens: [...allergens],
          cereals: [...cerealsSent],
          nutKinds: [...nutsSent],
        }),
      ),
    ).then((answered) => {
      if (preview !== previews.current || "isUnreachable" in answered) {
        return;
      }
      setShown("data" in answered ? answered.data : undefined);
    });
  }, [name, labelName, allergens, cerealsSent, nutsSent]);

  async function save(): Promise<void> {
    isUnderWay.current = true;
    setIsSaving(true);
    const change: ArticleChange = {
      labelName,
      allergens: [...allergens],
      cereals: [...cerealsSent],
      nutKinds: [...nutsSent],
      traces: [...traces],
      ...valuesOf(values, facts.values.state === "typed", source),
    };
    const changed = await sent(() => answerOrError(desktopApi.changeArticle(article.id, change)));
    isUnderWay.current = false;
    setIsSaving(false);
    if ("data" in changed) {
      onSaved(changed.data);
      return;
    }
    const refused: FactsRefusal =
      "isUnreachable" in changed
        ? { form: t("purchasing.article.unreachable") }
        : refusalOf(t, changed.failure);
    setRefusal(refused);
    const first = FIELDS.find((field) => refused[field] !== undefined);
    if (first !== undefined) {
      fields.current.get(first)?.focus();
    }
  }

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    await save();
  }

  const allergensHint = hasGluten
    ? said("cerealsHint")
    : hasNuts
      ? said("nutsHint")
      : facts.allergens.state === "not_typed"
        ? said("notTypedHint")
        : undefined;
  const choicesOfTraces = form.allergenChoices.filter(({ key }) => !traces.includes(key));
  const sourceChosen = form.sourceChoices.find(({ key }) => key === source);

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <div className="article-facts-name">
          <Field
            label={said("labelName")}
            value={labelName}
            placeholder={form.labelNamePlaceholder}
            onValueChange={setLabelName}
            isWrapping
            hint={said(labelName === "" ? "labelNameEmptyHint" : "labelNameHint")}
            ref={(element) => {
              labelNameInput.current = element;
              keep("labelName")(element);
            }}
            {...(refusal.labelName === undefined ? {} : { error: refusal.labelName })}
          />
          {shown === undefined ? null : <OnTheLabel shown={shown} />}
        </div>
      </SheetPart>
      <SheetPart isDivided>
        <div className="article-facts-columns">
          <div className="article-facts-choices">
            <ChipsField label={said("allergens")} hint={allergensHint} error={refusal.allergens}>
              {(describedBy) => (
                <>
                  <ToggleChips
                    label={said("allergens")}
                    chips={form.allergenChoices.map((choice) => ({
                      value: choice.key,
                      label: choice.name,
                      badge: badgeOf(choice),
                    }))}
                    values={allergens}
                    onValuesChange={setAllergens}
                    ref={keep("allergens")}
                    {...(describedBy === undefined ? {} : { describedBy })}
                  />
                  {hasGluten ? (
                    <KindsRow
                      label={said("cereals")}
                      choices={form.cerealChoices}
                      values={cereals}
                      onValuesChange={setCereals}
                      error={refusal.cereals}
                      first={keep("cereals")}
                    />
                  ) : null}
                  {hasNuts ? (
                    <KindsRow
                      label={said("nuts")}
                      choices={form.nutChoices}
                      values={nutKinds}
                      onValuesChange={setNutKinds}
                      error={refusal.nutKinds}
                      first={keep("nutKinds")}
                    />
                  ) : null}
                </>
              )}
            </ChipsField>
            <ChipsField label={said("traces")} error={refusal.traces}>
              {(describedBy) => (
                <div className="article-facts-traces">
                  {traces.length === 0 ? null : (
                    <ToggleChips
                      label={said("traces")}
                      chips={form.allergenChoices
                        .filter(({ key }) => traces.includes(key))
                        .map((choice) => ({
                          value: choice.key,
                          label: choice.name,
                          badge: badgeOf(choice),
                        }))}
                      values={traces}
                      onValuesChange={setTraces}
                      ref={keep("traces")}
                      {...(describedBy === undefined ? {} : { describedBy })}
                    />
                  )}
                  <Menu
                    trigger={{
                      label: said("addTrace"),
                      icon: PlusIcon,
                      size: ButtonSize.Small,
                    }}
                    isAlignedOnTheStart
                    items={choicesOfTraces.map((choice) => ({
                      value: choice.key,
                      label: choice.name,
                      icon: iconOfKey(choice.icon, TriangleAlertIcon),
                    }))}
                    onChoose={(key) =>
                      setTraces(
                        form.allergenChoices
                          .map((choice) => choice.key)
                          .filter((one) => one === key || traces.includes(one)),
                      )
                    }
                  />
                </div>
              )}
            </ChipsField>
            <Select
              label={said("source")}
              options={form.sourceChoices.map(({ key, name }) => ({ value: key, label: name }))}
              value={source}
              onValueChange={setSource}
              isFitted
              {...(sourceChosen?.detail === null || sourceChosen === undefined
                ? {}
                : { hint: sourceChosen.detail })}
            />
          </div>
          <div className="article-facts-values">
            <div className="ui-label" aria-hidden="true">
              {said("values")}
            </div>
            {VALUES.map((key) => (
              <div
                key={key}
                className="article-facts-value"
                data-detail={DETAILS.has(key) ? "" : undefined}
                data-kcal={key === "energy" ? "" : undefined}
              >
                <Field
                  label={said(key)}
                  type={FieldType.Decimal}
                  isFigure
                  after={said(key === "energy" ? "kcal" : "grams")}
                  value={values[key]}
                  onValueChange={(typed) => setValues((before) => ({ ...before, [key]: typed }))}
                  ref={keep(key)}
                  {...(refusal[key] === undefined ? {} : { error: refusal[key] })}
                />
              </div>
            ))}
            {facts.values.state === "not_typed" ? (
              <p className="ui-hint">{said("valuesHint")}</p>
            ) : null}
          </div>
        </div>
      </SheetPart>
      {refusal.form === undefined ? null : (
        <SheetPart>
          <p className="article-facts-refusal" role="alert">
            {refusal.form}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={onCancel}>{said("cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSaving ? said("saving") : undefined}
        >
          {said("save")}
        </Button>
      </SheetActions>
    </form>
  );
}

export type ArticleAllergensSheetProps = {
  /** The article, an ingredient or a product resold, with its facts as its page reads them. */
  readonly article: ArticleOnItsPage;
  readonly facts: ArticleFacts;
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  /** The control the sheet is opened from, which takes the focus back once it closes. */
  readonly opener?: RefObject<HTMLElement | null>;
  /** The article as the core answered it once its facts are saved. */
  readonly onSaved: (article: ArticleOnItsPage) => void;
};

/**
 * The sheet "Modifier" of the facts of an article for its label (CPT-26.4; `AL-article-modifier`,
 * the M2 rows of `SCREENS_AL`): its name on the label and the line it makes, its allergens as the
 * fourteen chips, the cereals of its gluten and the nuts of its fruits à coque under them while
 * each is on, its traces, the source of its values, and its seven values per 100 g. It opens from
 * the inspector of the article, and over a recipe (AL, choice 21). Saved, it closes on the answer;
 * cancelled or with Escape, nothing is sent and the focus goes back to what opened it.
 */
export function ArticleAllergensSheet({
  article,
  facts,
  isOpen,
  onOpenChange,
  opener,
  onSaved,
}: ArticleAllergensSheetProps): ReactElement {
  const { t } = useTranslation();
  const labelNameInput = useRef<HTMLElement | null>(null);
  return (
    <Sheet
      {...(opener === undefined ? {} : { opener })}
      title={article.name}
      text={t("purchasing.article.factsSheet.text")}
      badge={badgeOfArticle(article)}
      width={SheetWidth.Columns}
      open={isOpen}
      onOpenChange={onOpenChange}
      initialFocus={labelNameInput}
    >
      <FactsForm
        article={article}
        facts={facts}
        labelNameInput={labelNameInput}
        onSaved={(saved) => {
          onOpenChange(false);
          onSaved(saved);
        }}
        onCancel={() => onOpenChange(false)}
      />
    </Sheet>
  );
}
