import { FieldGrid, FieldGridColumns, Lines, type RowBadge } from "@comptoir/ui";
import type { ReactElement, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type {
  ChangeMonthShown,
  FinancingRow,
  LoanChangeGiven,
  LoanWritten,
  ShownAid,
  ShownFinancing,
  ShownLoan,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { ChargesHeader, NoteSection, RefusalSaid } from "./charge-inspector.tsx";
import { refusedOn, useChargeWrite } from "./charge-writes.ts";
import { wholeNumberOf } from "./investment-inspector.tsx";
import { FigureField, PopUpField, SaleLine } from "./sale-fields.tsx";
import { InspectorSection } from "./summary-parts.tsx";

/**
 * The inspector of a loan (CPT-27.13, `Previsionnel-financement`): its header and its menu, "Le
 * prêt", its amount, its rate, its months and its deferral; "Ce qu'il coûte", its payment from its
 * first month and its interest over its life, as the core computes them; its note. A field is
 * written once it is left, its refusal said on it.
 */
export function LoanInspector({
  loan,
  badge,
  menu,
  onAnswered,
}: {
  readonly loan: ShownLoan;
  readonly badge: RowBadge;
  readonly menu: ReactNode;
  readonly onAnswered: (written: LoanWritten) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write, refuse } = useChargeWrite(onAnswered);
  const change = (given: LoanChangeGiven): void =>
    void write(() => desktopApi.changeLoan(loan.id, given));
  const months = (field: "months" | "deferral", label: string): ReactElement => (
    <FigureField
      label={label}
      value={String(loan[field])}
      after={t("forecast.financing.loan.monthsAfter")}
      {...refusedOn(refusal, field)}
      onLeft={(typed) => {
        const whole = wholeNumberOf(typed);
        if (whole === undefined) {
          refuse({ field, said: t("forecast.charges.refused.wholeNumber") });
          return;
        }
        change(field === "months" ? { months: whole } : { deferral: whole });
      }}
    />
  );
  // What the core holds of the loan: its fields start again from it once it changes.
  const held = JSON.stringify(loan);
  return (
    <>
      <ChargesHeader badge={badge} title={loan.name} subtitle={loan.subtitle} menu={menu} />
      <InspectorSection title={t("forecast.financing.loan.title")} meta={null}>
        <div key={held}>
          <FieldGrid columns={FieldGridColumns.Two}>
            <FigureField
              label={t("forecast.financing.amount")}
              value={loan.amount}
              after="€"
              {...refusedOn(refusal, "amount")}
              onLeft={(typed) => change({ amount: typed })}
            />
            <div className="forecast-rate-field">
              <FigureField
                label={t("forecast.financing.loan.rate")}
                value={loan.yearlyRate}
                after="%"
                {...refusedOn(refusal, "yearlyRate")}
                onLeft={(typed) => change({ yearlyRate: typed })}
              />
            </div>
          </FieldGrid>
          <div className="forecast-charge-grid forecast-duration-field" data-unit="mois">
            <FieldGrid columns={FieldGridColumns.Two}>
              {months("months", t("forecast.financing.loan.months"))}
              {months("deferral", t("forecast.financing.loan.deferral"))}
            </FieldGrid>
          </div>
        </div>
        <RefusalSaid
          refusal={refusal}
          fields={["amount", "yearlyRate", "months", "deferral", "note", "name"]}
        />
      </InspectorSection>
      <InspectorSection title={t("forecast.financing.loan.cost")} meta={null}>
        <Lines>
          <SaleLine line={loan.payment} />
          <SaleLine line={loan.interest} />
        </Lines>
        <p className="forecast-isec-text">{t("forecast.financing.loan.costText")}</p>
      </InspectorSection>
      <NoteSection
        key={loan.note ?? ""}
        note={loan.note}
        {...refusedOn(refusal, "note")}
        onLeft={(note) => change({ note })}
      />
    </>
  );
}

/**
 * The inspector of an aid, which no mockup draws (gap G-27.32-1), built as a loan's: its header
 * and its menu, "L'aide", its amount and the month it is paid in, a pop-up of the months of the
 * three years; its note.
 */
export function AidInspector({
  aid,
  months,
  badge,
  menu,
  onAnswered,
}: {
  readonly aid: ShownAid;
  readonly months: readonly ChangeMonthShown[];
  readonly badge: RowBadge;
  readonly menu: ReactNode;
  readonly onAnswered: (financing: ShownFinancing) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write } = useChargeWrite(onAnswered);
  const change = (given: Parameters<typeof desktopApi.changeAid>[1]): void =>
    void write(() => desktopApi.changeAid(aid.id, given));
  return (
    <>
      <ChargesHeader badge={badge} title={aid.name} subtitle={aid.subtitle} menu={menu} />
      <InspectorSection title={t("forecast.financing.aid.title")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            key={aid.amount}
            label={t("forecast.financing.amount")}
            value={aid.amount}
            after="€"
            {...refusedOn(refusal, "amount")}
            onLeft={(typed) => change({ amount: typed })}
          />
          <PopUpField
            label={t("forecast.financing.aid.month")}
            shown={aid.monthShown}
            items={months.map(({ month, shown }) => ({ value: month, label: shown }))}
            value={aid.month}
            onChoose={(month) => {
              if (month !== aid.month) {
                change({ month });
              }
            }}
          />
        </FieldGrid>
        <RefusalSaid refusal={refusal} fields={["amount", "note", "name"]} />
      </InspectorSection>
      <NoteSection
        key={aid.note ?? ""}
        note={aid.note}
        {...refusedOn(refusal, "note")}
        onLeft={(note) => change({ note })}
      />
    </>
  );
}

/**
 * The inspector of the own contribution, which no mockup draws (gap G-27.13-4): its header and
 * its amount, without source and note, as the settings of the forecast carry none.
 */
export function OwnContributionInspector({
  row,
  amount,
  badge,
  onAnswered,
}: {
  readonly row: FinancingRow;
  readonly amount: string;
  readonly badge: RowBadge;
  readonly onAnswered: (financing: ShownFinancing) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write } = useChargeWrite(onAnswered);
  return (
    <>
      <ChargesHeader badge={badge} title={row.title} subtitle={t("forecast.financing.own.kind")} />
      <InspectorSection title={t("forecast.financing.own.title")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            key={amount}
            label={t("forecast.financing.amount")}
            value={amount}
            after="€"
            {...refusedOn(refusal, "ownContribution")}
            onLeft={(typed) => void write(() => desktopApi.changeOwnContribution(typed))}
          />
        </FieldGrid>
        <p className="forecast-isec-text">{t("forecast.financing.own.text")}</p>
        <RefusalSaid refusal={refusal} fields={["ownContribution"]} />
      </InspectorSection>
    </>
  );
}
