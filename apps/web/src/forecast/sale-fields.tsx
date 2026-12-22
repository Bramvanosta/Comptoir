import { Field, FieldType, type Icon, Line, Menu, type RowTone, TriggerLook } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  CalendarMonth,
  ForecastLine,
  ForecastSaleChange,
  ForecastSaleWritten,
  ShownForecastSale,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { type SaleRefusal, saleRefusalOf, useSaleWrite } from "./sale-writes.ts";

/** What the inspector does with what the core answered a write with. */
export type Answered = (written: ForecastSaleWritten) => void;

/**
 * Sends a change of the sale and says the refusal of the core on the field it names: `onAnswered`
 * takes what the core answered, the refusal is kept until the next write of the sale.
 */
export function useSaleChange(
  sale: ShownForecastSale,
  onAnswered: Answered,
): {
  readonly refusal: SaleRefusal | undefined;
  readonly change: (change: ForecastSaleChange) => Promise<void>;
  readonly write: (write: () => Promise<ForecastSaleWritten>) => Promise<void>;
} {
  const { t } = useTranslation();
  const [refusal, setRefusal] = useState<SaleRefusal | undefined>(undefined);
  const { send } = useSaleWrite();
  async function write(asked: () => Promise<ForecastSaleWritten>): Promise<void> {
    const written = await send(asked);
    if (written === undefined) {
      return;
    }
    if ("data" in written) {
      setRefusal(undefined);
      onAnswered(written.data);
      return;
    }
    setRefusal(saleRefusalOf(t, written));
  }
  return {
    refusal,
    change: (change) => write(() => desktopApi.changeForecastSale(sale.id, change)),
    write,
  };
}

/** The refusal said on a field, when it names that field. */
export function errorOn(refusal: SaleRefusal | undefined, field: string): { error?: string } {
  return refusal?.field === field ? { error: refusal.said } : {};
}

/**
 * A figure of the sale in its field, as the field holds it: sent once it is left when it differs
 * from what the core holds, the refusal of the core said on it, which keeps what was typed.
 */
export function FigureField({
  label,
  value,
  after,
  hint,
  error,
  isLabelHidden = false,
  onLeft,
}: {
  readonly label: string;
  readonly value: string;
  readonly after?: string;
  readonly hint?: string;
  readonly error?: string;
  readonly isLabelHidden?: boolean;
  readonly onLeft: (typed: string) => void;
}): ReactElement {
  const [typed, setTyped] = useState(value);
  return (
    <Field
      label={label}
      isLabelHidden={isLabelHidden}
      type={FieldType.Decimal}
      isFigure
      value={typed}
      onValueChange={setTyped}
      onBlur={() => {
        if (typed !== value || error !== undefined) {
          onLeft(typed);
        }
      }}
      {...(after === undefined ? {} : { after })}
      {...(hint === undefined ? {} : { hint })}
      {...(error === undefined ? {} : { error })}
    />
  );
}

/**
 * The twelve months of a figure, six a line, each labelled by its month: as typed, all of them
 * sent once one is left that differs from what the core holds.
 */
export function MonthsFields({
  months,
  values,
  onLeft,
}: {
  readonly months: readonly CalendarMonth[];
  readonly values: readonly string[];
  readonly onLeft: (typed: string[]) => void;
}): ReactElement {
  const [typed, setTyped] = useState<readonly string[]>(values);
  return (
    <div className="forecast-months">
      {months.map((month, at) => (
        <Field
          key={month.month}
          label={month.label}
          type={FieldType.Decimal}
          isFigure
          value={typed[at] ?? ""}
          onValueChange={(value) =>
            setTyped(typed.map((was, which) => (which === at ? value : was)))
          }
          onBlur={() => {
            if (typed.some((value, which) => value !== values[which])) {
              onLeft([...typed]);
            }
          }}
        />
      ))}
    </div>
  );
}

/** A line of the sale as the core writes it: its label, its detail, its value. */
export function SaleLine({
  line,
  isTotal = false,
  valueTone,
}: {
  readonly line: ForecastLine;
  readonly isTotal?: boolean;
  readonly valueTone?: RowTone;
}): ReactElement {
  return (
    <Line
      label={line.label}
      {...(line.detail === null ? {} : { detail: line.detail })}
      value={line.value}
      isTotal={isTotal}
      {...(valueTone === undefined ? {} : { valueTone })}
    />
  );
}

/** A pop-up under its label, as Prune A's `PopUpButton` in a field, what it says under it. */
export function PopUpField({
  label,
  shown,
  icon,
  isWarned = false,
  items,
  value,
  hint,
  onChoose,
}: {
  readonly label: string;
  readonly shown: string;
  readonly icon?: Icon;
  readonly isWarned?: boolean;
  readonly items: readonly {
    readonly value: string;
    readonly label: string;
    readonly icon?: Icon;
    readonly isSeparated?: boolean;
  }[];
  readonly value: string | undefined;
  readonly hint?: ReactNode;
  readonly onChoose: (value: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="ui-field">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Menu
        trigger={{
          look: TriggerLook.PopUp,
          label: shown,
          name: t("forecast.sales.creation.chosen", { label, value: shown }),
          ...(icon === undefined ? {} : { icon }),
          isWarned,
        }}
        items={items.map((item) => ({ ...item, isChecked: item.value === value }))}
        onChoose={onChoose}
      />
      {hint === undefined ? null : <p className="forecast-isec-text">{hint}</p>}
    </div>
  );
}
