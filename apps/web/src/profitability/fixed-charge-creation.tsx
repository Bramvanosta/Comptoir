import { Button, ButtonSize, ButtonType, ButtonVariant, Field } from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownFixedCharges } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { AmountAndPeriod, DateWithTheMonth } from "./charge-amount-fields.tsx";
import {
  type ChargeField,
  type ChargeRefusal,
  firstRefused,
  refusalOf,
  showAndFocus,
  type TypedAmount,
  useChargeWrite,
} from "./fixed-charge-writes.ts";
import { ChargeHeader } from "./venue-inspector-parts.tsx";

/** The refusal of a form as a whole, under its fields, said at once. */
export function ChargeFormRefusal({
  refusal,
}: {
  readonly refusal: string | undefined;
}): ReactElement | null {
  return refusal === undefined ? null : (
    <p className="charge-refusal" role="alert">
      {refusal}
    </p>
  );
}

/**
 * "Nouvelle charge" in the inspector of Établissement (`Rentabilite-charge-nouvelle`): its name, its
 * amount "par mois" or "par an", and the day it counts from, today at the venue as the core writes
 * it, with the amount per month the core writes as it is typed; "Annuler" and "Ajouter la charge".
 * Sent as typed; a value the core refuses is said on its field, which takes the focus, and the
 * form stays; once the core has the charge, the form closes on the charges it answers.
 */
export function FixedChargeCreation({
  today,
  onCreated,
  onCancel,
}: {
  /** Today at the venue, as a field of a day holds it ("1er déc. 2026"). */
  readonly today: string;
  readonly onCreated: (charges: ShownFixedCharges) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const [typed, setTyped] = useState<TypedAmount>({ amount: "", period: "month", date: today });
  const [refusal, setRefusal] = useState<ChargeRefusal>({});
  const { isSending, send } = useChargeWrite();
  const nameField = useRef<HTMLElement>(null);
  const amountField = useRef<HTMLElement>(null);
  const dateField = useRef<HTMLElement>(null);

  const form = useRef<HTMLFormElement>(null);

  useEffect(() => {
    showAndFocus(form.current, nameField.current);
  }, []);

  function focus(field: ChargeField | undefined): void {
    const fields = { name: nameField, amount: amountField, date: dateField };
    if (field !== undefined) {
      fields[field].current?.focus();
    }
  }

  async function create(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const created = await send(() => desktopApi.createFixedCharge({ name, ...typed }));
    if (created === undefined) {
      return;
    }
    if ("data" in created) {
      onCreated(created.data);
      return;
    }
    const refused = refusalOf(t, created);
    setRefusal(refused);
    focus(firstRefused(refused));
  }

  return (
    <div className="venue-inspector">
      <ChargeHeader title={t("profitability.venue.charges.newCharge")} />
      <form
        ref={form}
        className="charge-form venue-inspector-section"
        noValidate
        onSubmit={create}
        aria-label={t("profitability.venue.charges.newCharge")}
      >
        <Field
          label={t("profitability.venue.charges.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          ref={nameField}
          {...(refusal.name === undefined ? {} : { error: refusal.name })}
        />
        <AmountAndPeriod
          amount={typed.amount}
          period={typed.period}
          onAmount={(amount) => setTyped({ ...typed, amount })}
          onPeriod={(period) => setTyped({ ...typed, period })}
          refusal={refusal}
          amountRef={amountField}
        />
        <DateWithTheMonth
          date={typed.date}
          onDate={(date) => setTyped({ ...typed, date })}
          amount={typed.amount}
          period={typed.period}
          refusal={refusal}
          dateRef={dateField}
        />
        <ChargeFormRefusal refusal={refusal.form} />
        <div className="charge-actions">
          <Button size={ButtonSize.Small} onClick={onCancel}>
            {t("profitability.venue.charges.cancel")}
          </Button>
          <Button
            type={ButtonType.Submit}
            size={ButtonSize.Small}
            variant={ButtonVariant.Primary}
            busy={isSending ? t("profitability.venue.charges.creating") : undefined}
          >
            {t("profitability.venue.charges.create")}
          </Button>
        </div>
      </form>
    </div>
  );
}
