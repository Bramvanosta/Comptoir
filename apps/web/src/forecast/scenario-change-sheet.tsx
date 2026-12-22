import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  CalendarMonth,
  SaleValueGiven,
  ScenarioChangeGiven,
  ScenarioSubject,
  ScenarioValueChoice,
  ShownScenario,
  ShownScenarioChoices,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useChargeWrite } from "./charge-writes.ts";
import { PopUpField } from "./sale-fields.tsx";

/** The fields of the value a change sets, as the core names them on a refusal. */
const VALUE_FIELDS: readonly string[] = ["percentage", "number", "months", "amount"];

/** What the sheet reads: what a change can set, and the months open of the calendar. */
type ChoicesRead = {
  readonly choices: ShownScenarioChoices;
  readonly months: readonly CalendarMonth[];
};

async function readTheChoices(): Promise<ChoicesRead> {
  const [choices, calendar] = await Promise.all([
    desktopApi.listScenarioChoices(),
    desktopApi.readCalendar(null),
  ]);
  return { choices, months: calendar.months };
}

/** What names a subject among the others: what it is about and its identifier. */
function keyOf(subject: ScenarioSubject): string {
  return `${subject.of} ${subject.objectId ?? ""}`;
}

/** A figure typed once for a month, given to each month open and 0 to a month closed. */
function eachOpenMonth(months: readonly CalendarMonth[], typed: string): string[] {
  return months.map(({ season }) => (season === null ? "0" : typed));
}

/** The value of a sale a change sets, as typed. */
function saleValueOf(
  value: ScenarioValueChoice,
  typed: string,
  months: readonly CalendarMonth[],
): SaleValueGiven {
  const line = value.lineId ?? "";
  switch (value.saleValue) {
    case "basket_line":
      return { of: "basket_line", lineId: line, number: typed };
    case "market_pieces":
      return { of: "market_pieces", lineId: line, number: typed };
    case "markets":
      return { of: "markets", months: eachOpenMonth(months, typed) };
    case "dates":
      return { of: "dates", months: eachOpenMonth(months, typed) };
    case "amount":
      return { of: "amount", amount: typed };
    case "visitors_in_winter":
    case "visitors_in_summer":
    case "people_in_winter":
    case "people_in_summer":
      return { of: value.saleValue, number: typed };
    case null:
      return { of: "amount", amount: typed };
    default:
      return value.saleValue satisfies never;
  }
}

/** The change as typed, told apart by what it is about. */
function changeOf(
  subject: ScenarioSubject,
  value: ScenarioValueChoice,
  typed: string,
  months: readonly CalendarMonth[],
): ScenarioChangeGiven {
  const id = subject.objectId ?? "";
  switch (subject.of) {
    case "every_sale":
      return { of: "every_sale", percentage: typed };
    case "sale":
      return { of: "sale", saleId: id, value: saleValueOf(value, typed, months) };
    case "charge":
    case "investment":
    case "loan":
      return { of: subject.of, id, amount: typed };
    case "net_pay_aimed_for":
      return { of: "net_pay_aimed_for", amount: typed };
    default:
      return subject.of satisfies never;
  }
}

/** The unit after the field: a percentage, an amount, or none. */
function unitOf(value: ScenarioValueChoice): { after?: string } {
  switch (value.typed) {
    case "percentage":
      return { after: "%" };
    case "amount":
      return { after: "€" };
    default:
      return {};
  }
}

/**
 * The form of "Ajouter un changement", mounted as the sheet opens: what changes, every sale first
 * and each of the others after a separator by what they are; which of its values, when it has
 * several; its new value beside its value in the base. A figure of the markets or of the dates is
 * typed once for a month, given to each month open. A refusal of the value is said on its field,
 * any other under what changes.
 */
function ChangeForm({
  scenarioId,
  read,
  onAdded,
  onCancel,
}: {
  readonly scenarioId: string;
  readonly read: ChoicesRead;
  readonly onAdded: (scenario: ShownScenario) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { subjects } = read.choices;
  const [subjectKey, setSubjectKey] = useState(subjects[0] === undefined ? "" : keyOf(subjects[0]));
  const [valueAt, setValueAt] = useState(0);
  const [typed, setTyped] = useState("");
  const { isSending, refusal, write, refuse } = useChargeWrite(onAdded);
  const subject = subjects.find((one) => keyOf(one) === subjectKey) ?? subjects[0];
  const value = subject?.values[valueAt] ?? subject?.values[0];

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    if (subject === undefined || value === undefined) {
      return;
    }
    void write(() =>
      desktopApi.addScenarioChange(scenarioId, changeOf(subject, value, typed, read.months)),
    );
  }

  const isOnTheValue = refusal?.field !== undefined && VALUE_FIELDS.includes(refusal.field);
  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <div className="forecast-scenario-fields">
          <PopUpField
            label={t("forecast.scenarios.change.subject")}
            shown={subject?.title ?? ""}
            items={subjects.map((one, at) => ({
              value: keyOf(one),
              label: one.title,
              isSeparated: at > 0 && subjects[at - 1]?.of !== one.of,
            }))}
            value={subject === undefined ? undefined : keyOf(subject)}
            onChoose={(chosen) => {
              setSubjectKey(chosen);
              setValueAt(0);
              setTyped("");
              // A refusal said what was typed for the value left: none for the next.
              refuse(undefined);
            }}
          />
          {subject !== undefined && subject.values.length > 1 ? (
            <PopUpField
              label={t("forecast.scenarios.change.value")}
              shown={value?.label ?? ""}
              items={subject.values.map((one, at) => ({ value: String(at), label: one.label }))}
              value={String(valueAt)}
              onChoose={(chosen) => {
                setValueAt(Number(chosen));
                setTyped("");
                refuse(undefined);
              }}
            />
          ) : null}
          {value === undefined ? null : (
            <Field
              label={
                value.typed === "months"
                  ? t("forecast.scenarios.change.aMonth")
                  : t("forecast.scenarios.change.newValue")
              }
              type={FieldType.Decimal}
              isFigure
              value={typed}
              onValueChange={setTyped}
              hint={
                value.typed === "months"
                  ? t("forecast.scenarios.change.inTheBaseOverTheYear", { value: value.before })
                  : t("forecast.scenarios.change.inTheBase", { value: value.before })
              }
              {...unitOf(value)}
              {...(isOnTheValue && refusal !== undefined ? { error: refusal.said } : {})}
            />
          )}
        </div>
        {refusal === undefined || isOnTheValue ? null : (
          <p className="creation-form-refusal" role="alert">
            {refusal.said}
          </p>
        )}
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.scenarios.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.scenarios.change.adding") : undefined}
        >
          {t("forecast.scenarios.change.add")}
        </Button>
      </SheetActions>
    </form>
  );
}

/** What the sheet shows: the form once what a change can set is read, or why it could not be. */
function ChangeSheetContent({
  scenarioId,
  onAdded,
  onCancel,
}: {
  readonly scenarioId: string;
  readonly onAdded: (scenario: ShownScenario) => void;
  readonly onCancel: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const asked = useAskedListing(readTheChoices, { atOnce: "" });
  if (asked.listed === undefined) {
    return asked.hasFailed ? (
      <SheetPart>
        <ListingFailure
          message={t("forecast.scenarios.change.loadFailed")}
          onRetry={asked.readAgain}
        />
      </SheetPart>
    ) : null;
  }
  return (
    <ChangeForm scenarioId={scenarioId} read={asked.listed} onAdded={onAdded} onCancel={onCancel} />
  );
}

/**
 * "Ajouter un changement", the last row of "Ce qui change", and the sheet it opens, which no
 * mockup draws (gap G-27.14-1): what to change, every sale by a percentage, a sale and one of its
 * values, a charge, an investment, a loan or the pay, and its new value beside its value in the
 * base. Added, the sheet closes and the scenario shows the change.
 */
export function ScenarioChangeSheet({
  scenarioId,
  isOpen,
  onOpenChange,
  onAdded,
}: {
  readonly scenarioId: string;
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onAdded: (scenario: ShownScenario) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Sheet
      title={t("forecast.scenarios.addChange")}
      text={t("forecast.scenarios.change.text")}
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={onOpenChange}
    >
      {isOpen ? (
        <ChangeSheetContent
          scenarioId={scenarioId}
          onAdded={(scenario) => {
            onOpenChange(false);
            onAdded(scenario);
          }}
          onCancel={() => onOpenChange(false)}
        />
      ) : null}
    </Sheet>
  );
}
