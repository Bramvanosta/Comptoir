import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ChargeKindGiven,
  ForecastChargeWritten,
  StaffMemberWritten,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { ChargesPart } from "./charge-badge.ts";
import { useChargeWrite } from "./charge-writes.ts";

/** The sections "Ajouter" adds to: every section but "Toi", whose settings are given. */
export type AddedTo = Exclude<ChargesPart, typeof ChargesPart.You>;

/** What an addition answers: a charge with its inspector, or a person with theirs. */
export type Added =
  | { readonly charge: ForecastChargeWritten }
  | { readonly member: StaffMemberWritten };

/**
 * What a charge added to a section starts with, to estimate, at nothing: a range and an amount
 * kept of 0 €, paid in the first month of the year for one of each year, a rate of 0 % of every sale
 * for a share, in cash only for the start.
 */
function kindOf(part: Exclude<AddedTo, typeof ChargesPart.Staff>, month: number): ChargeKindGiven {
  switch (part) {
    case ChargesPart.EachMonth:
      return { kind: "each_month", low: "0", kept: "0", high: "0" };
    case ChargesPart.EachYear:
      return { kind: "each_year", low: "0", kept: "0", high: "0", month, isATax: false };
    case ChargesPart.SharesOfSales:
      return { kind: "share_of_sales", rate: "0", sales: { kind: "every" } };
    case ChargesPart.Start:
      return { kind: "start", amount: "0", isACharge: false };
    default:
      return part satisfies never;
  }
}

/**
 * The form of "Ajouter", mounted as the sheet opens: its name, and a person's description; sent
 * once as typed, the charge or the person then filled in from the inspector (gap G-27.28-3).
 */
function AdditionForm({
  part,
  month,
  onAdded,
  onCancel,
}: {
  readonly part: AddedTo;
  readonly month: number;
  readonly onAdded: (added: Added) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const { isSending, refusal, write } = useChargeWrite(onAdded);

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    if (part === ChargesPart.Staff) {
      void write(async () => ({
        member: await desktopApi.addStaffMember({
          name,
          description: description.trim() === "" ? null : description,
          hourlyCost: "0",
          hours: Array.from({ length: 12 }, () => "0"),
          source: "to_estimate",
          note: null,
        }),
      }));
      return;
    }
    void write(async () => ({
      charge: await desktopApi.addForecastCharge({
        name,
        kind: kindOf(part, month),
        source: "to_estimate",
        note: null,
        vatRate: null,
      }),
    }));
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("forecast.charges.menu.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          {...(refusal === undefined || refusal.field === "description"
            ? {}
            : { error: refusal.said })}
        />
        {part === ChargesPart.Staff ? (
          <Field
            label={t("forecast.charges.menu.description")}
            value={description}
            maxLength={LONGEST_NAME}
            onValueChange={setDescription}
            {...(refusal?.field === "description" ? { error: refusal.said } : {})}
          />
        ) : null}
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.sales.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.sales.creation.adding") : undefined}
        >
          {t("forecast.sales.creation.add")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * The sheet "Ajouter une charge" or "Ajouter une personne" of a section of Charges, which no
 * mockup draws (gap G-27.28-3): what it adds to, its name, and a person's description.
 */
export function ChargeAdditionSheet({
  part,
  month,
  onOpenChange,
  onAdded,
}: {
  /** The section added to, the sheet open; `undefined` while it is closed. */
  readonly part: AddedTo | undefined;
  /** The month of the year a charge of each year is first paid in: that of the first month. */
  readonly month: number;
  readonly onOpenChange: (open: boolean) => void;
  readonly onAdded: (added: Added) => void;
}): ReactElement {
  const { t } = useTranslation();
  const isOpen = part !== undefined;
  return (
    <Sheet
      title={
        part === ChargesPart.Staff
          ? t("forecast.charges.add.member")
          : t("forecast.charges.add.charge")
      }
      {...(part === undefined ? {} : { text: t(`forecast.charges.add.text.${part}`) })}
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={onOpenChange}
    >
      {part === undefined ? null : (
        <AdditionForm
          part={part}
          month={month}
          onAdded={onAdded}
          onCancel={() => onOpenChange(false)}
        />
      )}
    </Sheet>
  );
}
