import {
  Button,
  ButtonSize,
  ButtonType,
  ButtonVariant,
  Field,
  IconButton,
  Line,
  Lines,
  PencilIcon,
  Trash2Icon,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ChargePeriod,
  ShownFixedCharge,
  ShownFixedChargeAmount,
  ShownFixedCharges,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { AmountAndPeriod, DateWithTheMonth } from "./charge-amount-fields.tsx";
import { ChargeFormRefusal } from "./fixed-charge-creation.tsx";
import { chargeHeld } from "./fixed-charge-shown.ts";
import {
  type ChargeField,
  type ChargeRefusal,
  firstRefused,
  refusalOf,
  type TypedAmount,
  useChargeWrite,
} from "./fixed-charge-writes.ts";
import { ChargeHeader, InspectorSection } from "./venue-inspector-parts.tsx";

/** What a part of the charge selected does with the charges the core answered a write with. */
type Answered = (charges: ShownFixedCharges) => void;

/**
 * The name of the charge in its field, sent as typed once it is left or Return is pressed, when it
 * differs from the name the core holds. A name the core refuses is said on the field, which keeps
 * what was typed.
 */
function ChargeName({
  charge,
  onAnswered,
}: {
  readonly charge: ShownFixedCharge;
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState(charge.name);
  const [error, setError] = useState<string | undefined>(undefined);
  const { send } = useChargeWrite();

  async function rename(): Promise<void> {
    if (name === charge.name) {
      setError(undefined);
      return;
    }
    const renamed = await send(() => desktopApi.renameFixedCharge(charge.id, { name }));
    if (renamed === undefined) {
      return;
    }
    if ("data" in renamed) {
      setError(undefined);
      onAnswered(renamed.data);
      return;
    }
    const refused = refusalOf(t, renamed);
    setError(refused.name ?? refused.form);
  }

  return (
    <form
      noValidate
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        void rename();
      }}
    >
      <Field
        label={t("profitability.venue.charges.name")}
        value={name}
        maxLength={LONGEST_NAME}
        onValueChange={setName}
        onBlur={() => void rename()}
        {...(error === undefined ? {} : { error })}
      />
    </form>
  );
}

/**
 * An amount corrected in place: its amount and its period, as typed, its day kept; "Corriger" sends
 * it, "Annuler" gives the line back. A value the core refuses is said on its field.
 */
function AmountCorrection({
  charge,
  amount,
  onAnswered,
  onClosed,
}: {
  readonly charge: ShownFixedCharge;
  readonly amount: ShownFixedChargeAmount;
  readonly onAnswered: Answered;
  readonly onClosed: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState<{ amount: string; period: ChargePeriod }>({
    amount: amount.amount,
    period: amount.period,
  });
  const [refusal, setRefusal] = useState<ChargeRefusal>({});
  const { isSending, send } = useChargeWrite();
  const amountField = useRef<HTMLElement>(null);

  useEffect(() => {
    amountField.current?.focus();
  }, []);

  async function correct(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const corrected = await send(() =>
      desktopApi.correctFixedChargeAmount(charge.id, amount.id, typed),
    );
    if (corrected === undefined) {
      return;
    }
    if ("data" in corrected) {
      onAnswered(corrected.data);
      onClosed();
      return;
    }
    const refused = refusalOf(t, corrected);
    setRefusal(refused);
    if (refused.amount !== undefined) {
      amountField.current?.focus();
    }
  }

  return (
    <form
      className="charge-correction"
      aria-label={t("profitability.venue.charges.correction", { line: amount.label })}
      noValidate
      onSubmit={correct}
    >
      <AmountAndPeriod
        amount={typed.amount}
        period={typed.period}
        onAmount={(value) => setTyped({ ...typed, amount: value })}
        onPeriod={(period) => setTyped({ ...typed, period })}
        refusal={refusal}
        amountRef={amountField}
        isLabelHidden
      />
      <ChargeFormRefusal refusal={refusal.form} />
      <div className="charge-actions">
        <Button size={ButtonSize.Small} onClick={onClosed}>
          {t("profitability.venue.charges.cancel")}
        </Button>
        <Button
          type={ButtonType.Submit}
          size={ButtonSize.Small}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("profitability.venue.charges.correcting") : undefined}
        >
          {t("profitability.venue.charges.saveCorrection")}
        </Button>
      </div>
    </form>
  );
}

/** A line of the amounts, with its buttons: "Corriger" and "Retirer", named with the line. */
function AmountLine({
  amount,
  onCorrect,
  onRemove,
}: {
  readonly amount: ShownFixedChargeAmount;
  readonly onCorrect: () => void;
  readonly onRemove: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Line label={amount.label} detail={amount.held}>
      <span className="charge-line-actions">
        <IconButton
          icon={PencilIcon}
          label={t("profitability.venue.charges.correct", { line: amount.label })}
          size={ButtonSize.Small}
          onClick={onCorrect}
        />
        <IconButton
          icon={Trash2Icon}
          label={t("profitability.venue.charges.remove", { line: amount.label })}
          size={ButtonSize.Small}
          onClick={onRemove}
        />
      </span>
    </Line>
  );
}

/**
 * "Montants": the amounts of the charge, from the latest, each with its period and the days it
 * holds: "Corriger" opens it in place, "Retirer" removes it at once, the charge following what the
 * core answers; the only amount of a charge is kept, the core saying why.
 */
function ChargeAmounts({
  charge,
  onAnswered,
}: {
  readonly charge: ShownFixedCharge;
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const [correcting, setCorrecting] = useState<string | undefined>(undefined);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const { send } = useChargeWrite();

  async function remove(amount: ShownFixedChargeAmount): Promise<void> {
    const removed = await send(() => desktopApi.removeFixedChargeAmount(charge.id, amount.id));
    if (removed === undefined) {
      return;
    }
    if ("data" in removed) {
      setRefusal(undefined);
      onAnswered(removed.data);
      return;
    }
    const refused = refusalOf(t, removed);
    setRefusal(refused.form ?? refused.amount ?? refused.date);
  }

  return (
    <InspectorSection
      title={t("profitability.venue.charges.amounts")}
      meta={String(charge.amounts.length)}
    >
      <Lines>
        {charge.amounts.map((amount) =>
          amount.id === correcting ? (
            <AmountCorrection
              key={amount.id}
              charge={charge}
              amount={amount}
              onAnswered={onAnswered}
              onClosed={() => setCorrecting(undefined)}
            />
          ) : (
            <AmountLine
              key={amount.id}
              amount={amount}
              onCorrect={() => setCorrecting(amount.id)}
              onRemove={() => void remove(amount)}
            />
          ),
        )}
      </Lines>
      <ChargeFormRefusal refusal={refusal} />
    </InspectorSection>
  );
}

/**
 * "Changer à partir d'une date": a new amount of the charge from a day, its amount, "par mois" or
 * "par an", and the day, today at the venue at first, with what the days before keep said under
 * it until the core writes the amount per month as it is typed. Added, the fields are emptied for
 * the next; a value the core refuses is said on its field, which takes the focus.
 */
function NewAmount({
  charge,
  today,
  onAnswered,
}: {
  readonly charge: ShownFixedCharge;
  readonly today: string;
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const empty: TypedAmount = { amount: "", period: "month", date: today };
  const [typed, setTyped] = useState<TypedAmount>(empty);
  const [refusal, setRefusal] = useState<ChargeRefusal>({});
  const { isSending, send } = useChargeWrite();
  const amountField = useRef<HTMLElement>(null);
  const dateField = useRef<HTMLElement>(null);

  function focus(field: ChargeField | undefined): void {
    if (field === "date") {
      dateField.current?.focus();
    } else if (field !== undefined) {
      amountField.current?.focus();
    }
  }

  async function add(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const added = await send(() => desktopApi.addFixedChargeAmount(charge.id, typed));
    if (added === undefined) {
      return;
    }
    if ("data" in added) {
      setRefusal({});
      setTyped(empty);
      onAnswered(added.data);
      return;
    }
    const refused = refusalOf(t, added);
    setRefusal(refused);
    focus(firstRefused(refused));
  }

  return (
    <InspectorSection title={t("profitability.venue.charges.newAmount")}>
      <form
        className="charge-part"
        noValidate
        onSubmit={add}
        aria-label={t("profitability.venue.charges.newAmount")}
      >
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
          said={t("profitability.venue.charges.fromSaid")}
        />
        <ChargeFormRefusal refusal={refusal.form} />
        <div className="charge-actions">
          <Button
            type={ButtonType.Submit}
            size={ButtonSize.Small}
            busy={isSending ? t("profitability.venue.charges.addingAmount") : undefined}
          >
            {t("profitability.venue.charges.addAmount")}
          </Button>
        </div>
      </form>
    </InspectorSection>
  );
}

/**
 * The charge selected in the inspector of Établissement (`Etablissement-charges`): its head, its
 * name, saved once left; its amounts, each corrected or removed; an amount from a day; and
 * "Supprimer la charge", which hides it behind the banner. Every figure and sentence is the core's.
 */
export function FixedChargeInspector({
  charge,
  today,
  onAnswered,
  onDelete,
}: {
  readonly charge: ShownFixedCharge;
  /** Today at the venue, as a field of a day holds it ("1er déc. 2026"). */
  readonly today: string;
  readonly onAnswered: Answered;
  readonly onDelete: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="venue-inspector">
      <ChargeHeader title={charge.name} subtitle={chargeHeld(t, charge)} />
      <InspectorSection title={t("profitability.venue.charges.theCharge")}>
        <ChargeName charge={charge} onAnswered={onAnswered} />
      </InspectorSection>
      <ChargeAmounts charge={charge} onAnswered={onAnswered} />
      <NewAmount charge={charge} today={today} onAnswered={onAnswered} />
      <div className="venue-inspector-section">
        <div>
          <Button size={ButtonSize.Small} onClick={onDelete}>
            <Trash2Icon aria-hidden />
            {t("profitability.venue.charges.delete")}
          </Button>
        </div>
      </div>
    </div>
  );
}
