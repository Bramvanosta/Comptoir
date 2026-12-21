import {
  type BadgeColour,
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  type Icon,
  IconButton,
  Line,
  Lines,
  PencilIcon,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  Trash2Icon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import {
  type ReactElement,
  type RefObject,
  type SubmitEvent,
  useEffect,
  useId,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, TypedRefusal } from "../api/bindings.ts";
import { answerOrError, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import {
  type SettingValue,
  type TypedValue,
  VALUE_FIELDS,
  type ValueField,
  type WorkSettingOf,
} from "./work-settings.ts";
import "./venue-pane.css";

/** Why the core refused a value, said on the field it names, or under the form. */
type Refusal = Partial<Record<"date" | ValueField | "form", string>>;

type NotDone = Exclude<Sent<unknown, ErrorDto>, { data: unknown }>;

/** The texts said beside hours the core refused, by their field: left empty, or not taken. */
const HOURS_REFUSALS = {
  hoursPerWeek: {
    missing: "settings.venue.sheet.hoursPerWeekMissing",
    refused: "settings.venue.sheet.hoursPerWeekRefused",
  },
  weeksPerYear: {
    missing: "settings.venue.sheet.weeksPerYearMissing",
    refused: "settings.venue.sheet.weeksPerYearRefused",
  },
} as const;

/**
 * What is said beside a value refused: left empty, written with an ambiguous point, or not taken;
 * an amount in the words of its setting, a rate or a price.
 */
function valueRefusal<Read>(
  t: TFunction,
  setting: WorkSettingOf<Read>,
  field: ValueField,
  reason: TypedRefusal | undefined,
): string {
  if (field === "amount") {
    const texts = setting.amountRefusals;
    if (reason === "empty") {
      return t(texts.missing);
    }
    return t(reason === "ambiguous" ? texts.ambiguous : texts.refused);
  }
  return t(reason === "empty" ? HOURS_REFUSALS[field].missing : HOURS_REFUSALS[field].refused);
}

const isValueField = (field: string): field is ValueField =>
  VALUE_FIELDS.some((one) => one === field);

/** Why the core refused a value of a setting, on its field, or for the form. */
function refusalOf<Read>(t: TFunction, setting: WorkSettingOf<Read>, failed: NotDone): Refusal {
  if ("isUnreachable" in failed) {
    return { form: t("settings.venue.unreachable") };
  }
  const { failure } = failed;
  if (failure.kind === "date_already_has_a_value") {
    return { date: t("settings.venue.sheet.dateTaken", { day: failure.data.day }) };
  }
  if (failure.kind === "unknown_dated_value") {
    return { form: t("settings.venue.sheet.gone") };
  }
  if (failure.kind === "invalid_input") {
    const field = refusedArgument(failure.data);
    if (field === "date") {
      return {
        date: t(
          failure.data.reason === "empty"
            ? "settings.venue.sheet.dateMissing"
            : "settings.venue.sheet.dateUnread",
        ),
      };
    }
    if (isValueField(field)) {
      return { [field]: valueRefusal(t, setting, field, failure.data.reason) };
    }
  }
  return { form: t("settings.venue.changeFailed") };
}

/** The first field a refusal names, in the order of the form, for the focus. */
function firstRefused(refusal: Refusal, fields: readonly ValueField[]): "date" | ValueField | null {
  if (refusal.date !== undefined) {
    return "date";
  }
  return fields.find((field) => refusal[field] !== undefined) ?? null;
}

/** The refusal of the form, under its fields, said at once. */
function FormRefusal({ refusal }: { readonly refusal: string | undefined }): ReactElement | null {
  return refusal === undefined ? null : (
    <p className="work-setting-refusal" role="alert">
      {refusal}
    </p>
  );
}

/**
 * The fields of a value, one per field of the setting, each refused on its own: the rate, or the
 * hours per week and the weeks per year. A figure is typed at the end of its field, as Prune A
 * aligns it.
 */
function ValueFields<Read>({
  setting,
  typed,
  onTyped,
  refusal,
  refs,
  first,
  isLabelHidden = false,
}: {
  readonly setting: WorkSettingOf<Read>;
  readonly typed: TypedValue;
  readonly onTyped: (typed: TypedValue) => void;
  readonly refusal: Refusal;
  readonly refs: RefObject<Map<ValueField, HTMLElement>>;
  /** Where the first field is held, for the sheet that focuses it as it opens. */
  readonly first?: RefObject<HTMLElement | null>;
  readonly isLabelHidden?: boolean;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      {setting.fields.map((field, index) => {
        const error = refusal[field];
        return (
          <div key={field} className="work-setting-figure">
            <Field
              label={t(setting.labelOf(field))}
              isLabelHidden={isLabelHidden}
              type={FieldType.Decimal}
              value={typed[field] ?? ""}
              onValueChange={(value) => onTyped({ ...typed, [field]: value })}
              ref={(element) => {
                if (index === 0 && first !== undefined) {
                  first.current = element;
                }
                if (element === null) {
                  refs.current.delete(field);
                } else {
                  refs.current.set(field, element);
                }
              }}
              {...(error === undefined ? {} : { error })}
            />
          </div>
        );
      })}
    </>
  );
}

/**
 * A line of the history corrected in place: its value in its fields, as typed, its date kept;
 * "Corriger" sends it, "Annuler" gives the line back. A value the core refuses is said on its
 * field, which takes the focus.
 */
function CorrectionForm<Read>({
  setting,
  value,
  onAnswered,
  onClosed,
}: {
  readonly setting: WorkSettingOf<Read>;
  readonly value: SettingValue;
  readonly onAnswered: (read: Read) => void;
  readonly onClosed: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<TypedValue>(value.typed);
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isSending, setIsSending] = useState(false);
  const isUnderWay = useRef(false);
  const fields = useRef(new Map<ValueField, HTMLElement>());

  useEffect(() => {
    const [first] = setting.fields;
    if (first !== undefined) {
      fields.current.get(first)?.focus();
    }
  }, [setting]);

  async function correct(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsSending(true);
    const corrected = await sent(() => answerOrError(setting.correct(value.id, typed)));
    isUnderWay.current = false;
    setIsSending(false);
    if ("data" in corrected) {
      onAnswered(corrected.data);
      onClosed();
      return;
    }
    const refused = refusalOf(t, setting, corrected);
    setRefusal(refused);
    const toFocus = firstRefused(refused, setting.fields);
    if (toFocus !== null && toFocus !== "date") {
      fields.current.get(toFocus)?.focus();
    }
  }

  return (
    <form
      className="work-setting-correction"
      aria-label={t("settings.venue.sheet.correction", { line: value.label })}
      noValidate
      onSubmit={correct}
    >
      <div className="work-setting-correction-fields" data-fields={setting.fields.length}>
        <ValueFields
          setting={setting}
          typed={typed}
          onTyped={setTyped}
          refusal={refusal}
          refs={fields}
          isLabelHidden
        />
      </div>
      <div className="work-setting-correction-actions">
        <Button size={ButtonSize.Small} onClick={onClosed}>
          {t("settings.venue.sheet.cancel")}
        </Button>
        <Button
          size={ButtonSize.Small}
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("settings.venue.sheet.correcting") : undefined}
        >
          {t("settings.venue.sheet.saveCorrection")}
        </Button>
      </div>
      <FormRefusal refusal={refusal.form} />
    </form>
  );
}

/**
 * The history of the setting, from the latest, each value with the days it holds and its buttons:
 * "Corriger" opens its value in place, "Retirer" removes it at once, the figure and the history
 * following what the core answers.
 */
function History<Read>({
  setting,
  read,
  onAnswered,
  onFocusLost,
}: {
  readonly setting: WorkSettingOf<Read>;
  readonly read: Read;
  readonly onAnswered: (read: Read) => void;
  readonly onFocusLost: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const [correcting, setCorrecting] = useState<string | undefined>(undefined);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const values = setting.valuesOf(read, t);
  if (values.length === 0) {
    return null;
  }

  async function remove(value: SettingValue): Promise<void> {
    const removed = await sent(() => answerOrError(setting.remove(value.id)));
    if ("data" in removed) {
      setRefusal(undefined);
      onAnswered(removed.data);
      onFocusLost();
      return;
    }
    setRefusal(refusalOf(t, setting, removed).form ?? t("settings.venue.changeFailed"));
  }

  return (
    <SheetPart label={t("settings.venue.sheet.history")} isDivided>
      <Lines>
        {values.map((value) =>
          value.id === correcting ? (
            <CorrectionForm
              key={value.id}
              setting={setting}
              value={value}
              onAnswered={onAnswered}
              onClosed={() => {
                setCorrecting(undefined);
                onFocusLost();
              }}
            />
          ) : (
            <Line key={value.id} label={value.label} detail={value.held}>
              <span className="work-setting-line-actions">
                <IconButton
                  icon={PencilIcon}
                  label={t("settings.venue.sheet.correct", { line: value.label })}
                  size={ButtonSize.Small}
                  onClick={() => setCorrecting(value.id)}
                />
                <IconButton
                  icon={Trash2Icon}
                  label={t("settings.venue.sheet.remove", { line: value.label })}
                  size={ButtonSize.Small}
                  onClick={() => void remove(value)}
                />
              </span>
            </Line>
          ),
        )}
      </Lines>
      <FormRefusal refusal={refusal} />
    </SheetPart>
  );
}

/**
 * The form of the sheet, mounted as the sheet opens: the day from which the value counts, today at
 * the venue as the core writes it, and the value, today's as the core writes it, both sent as
 * typed. Saved, the sheet closes on what the core answers; a value refused is said on its field,
 * which takes the focus, and the sheet stays open.
 */
function SettingForm<Read>({
  setting,
  read,
  today,
  firstField,
  onAnswered,
  onSaved,
  onCancel,
}: {
  readonly setting: WorkSettingOf<Read>;
  readonly read: Read;
  /** Today at the venue, as a field of a day holds it (`1er déc. 2026`). */
  readonly today: string;
  readonly firstField: RefObject<HTMLElement | null>;
  readonly onAnswered: (read: Read) => void;
  readonly onSaved: (read: Read) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const formId = useId();
  const [date, setDate] = useState(today);
  const [typed, setTyped] = useState<TypedValue>(() => setting.todayOf(read, t));
  const [refusal, setRefusal] = useState<Refusal>({});
  const [isSaving, setIsSaving] = useState(false);
  const isUnderWay = useRef(false);
  const dateField = useRef<HTMLElement>(null);
  const fields = useRef(new Map<ValueField, HTMLElement>());

  async function save(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (isUnderWay.current) {
      return;
    }
    isUnderWay.current = true;
    setIsSaving(true);
    const saved = await sent(() => answerOrError(setting.set(date, typed)));
    isUnderWay.current = false;
    setIsSaving(false);
    if ("data" in saved) {
      onSaved(saved.data);
      return;
    }
    const refused = refusalOf(t, setting, saved);
    setRefusal(refused);
    const toFocus = firstRefused(refused, setting.fields);
    if (toFocus === "date") {
      dateField.current?.focus();
    } else if (toFocus !== null) {
      fields.current.get(toFocus)?.focus();
    }
  }

  return (
    <>
      <form id={formId} noValidate onSubmit={save}>
        <SheetPart>
          <FieldGrid
            columns={setting.fields.length > 1 ? FieldGridColumns.Three : FieldGridColumns.Two}
          >
            <Field
              label={t("settings.venue.sheet.from")}
              value={date}
              onValueChange={setDate}
              ref={dateField}
              {...(refusal.date === undefined ? {} : { error: refusal.date })}
            />
            <ValueFields
              setting={setting}
              typed={typed}
              onTyped={setTyped}
              refusal={refusal}
              refs={fields}
              first={firstField}
            />
          </FieldGrid>
          <FormRefusal refusal={refusal.form} />
        </SheetPart>
      </form>
      <History
        setting={setting}
        read={read}
        onAnswered={onAnswered}
        onFocusLost={() => firstField.current?.focus()}
      />
      <SheetActions>
        <Button onClick={onCancel}>{t("settings.venue.sheet.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          form={formId}
          variant={ButtonVariant.Primary}
          busy={isSaving ? t("settings.venue.sheet.saving") : undefined}
        >
          {t("settings.venue.sheet.save")}
        </Button>
      </SheetActions>
    </>
  );
}

export type WorkSettingSheetProps<Read> = {
  readonly setting: WorkSettingOf<Read>;
  readonly badge: { readonly colour: BadgeColour; readonly icon: Icon };
  /** The setting as the core read it, with its history. */
  readonly read: Read;
  /** Today at the venue, as a field of a day holds it (`1er déc. 2026`). */
  readonly today: string;
  /** The setting as the core answered a write, which the pane shows from then on. */
  readonly onAnswered: (read: Read) => void;
};

/**
 * "Changer à partir d'une date", and the sheet it opens (`Rentabilite-taux-date`,
 * `Reglages-etablissement`): the setting from a day, its value focused, its history whose lines are
 * corrected or removed in place, "Annuler" and "Enregistrer". The days before keep their value.
 */
export function WorkSettingSheet<Read>({
  setting,
  badge,
  read,
  today,
  onAnswered,
}: WorkSettingSheetProps<Read>): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  const valueField = useRef<HTMLElement>(null);
  return (
    <Sheet
      trigger={{ label: t("settings.venue.changeFromADate"), size: ButtonSize.Small }}
      title={t(setting.title)}
      text={t(setting.text)}
      badge={badge}
      width={SheetWidth.Setting}
      open={isOpen}
      onOpenChange={setIsOpen}
      initialFocus={valueField}
    >
      <SettingForm
        setting={setting}
        read={read}
        today={today}
        firstField={valueField}
        onAnswered={onAnswered}
        onSaved={(saved) => {
          onAnswered(saved);
          setIsOpen(false);
        }}
        onCancel={() => setIsOpen(false)}
      />
    </Sheet>
  );
}
