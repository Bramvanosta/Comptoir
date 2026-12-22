import {
  Badge,
  BadgeSize,
  Button,
  ButtonSize,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  Line,
  Lines,
  Menu,
  RowTone,
  Swatch,
  Text,
  TextSize,
  TextTone,
  TriggerLook,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  AmountOverTheYearShown,
  AssumptionSourceKey,
  CalendarMonth,
  ForecastLine,
  ForecastMissing,
  ForecastSaleChange,
  ForecastSaleWritten,
  ShownForecastSale,
  VisitorsAndBasketShown,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { BADGE_OF_THE_WAY } from "./sale-badge.ts";
import {
  amountGiven,
  type SaleRefusal,
  saleRefusalOf,
  useSaleWrite,
  visitorsGiven,
} from "./sale-writes.ts";
import { InspectorSection } from "./summary-parts.tsx";

/** The six sources of an assumption, in the order the pop-up lists them. */
const SOURCES: readonly AssumptionSourceKey[] = [
  "measured",
  "contract",
  "quote",
  "survey",
  "estimated",
  "to_estimate",
];

/** What the inspector does with what the core answered a write with. */
type Answered = (written: ForecastSaleWritten) => void;

/**
 * Sends a change of the sale and says the refusal of the core on the field it names: `onAnswered`
 * takes what the core answered, the refusal is kept until the next write of the sale.
 */
function useSaleChange(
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
function errorOn(refusal: SaleRefusal | undefined, field: string): { error?: string } {
  return refusal?.field === field ? { error: refusal.said } : {};
}

/**
 * A figure of the sale in its field, as the field holds it: sent once it is left when it differs
 * from what the core holds, the refusal of the core said on it, which keeps what was typed.
 */
function FigureField({
  label,
  value,
  after,
  error,
  isLabelHidden = false,
  onLeft,
}: {
  readonly label: string;
  readonly value: string;
  readonly after?: string;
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
      {...(error === undefined ? {} : { error })}
    />
  );
}

/** Prune A's `InspectorHeader` of a sale: the badge of its way, its name, its way and channel. */
function SaleHeader({
  sale,
  menu,
}: {
  readonly sale: ShownForecastSale;
  readonly menu: ReactNode;
}): ReactElement {
  const badge = BADGE_OF_THE_WAY[sale.way.kind];
  return (
    <header className="forecast-isec forecast-sale-head">
      <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Large} />
      <div className="forecast-sale-names">
        <p className="forecast-sale-title">{sale.name}</p>
        <p className="forecast-sale-subtitle">{sale.subtitle}</p>
      </div>
      {menu}
    </header>
  );
}

/** A line of the sale as the core writes it: its label, its detail, its value. */
function SaleLine({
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

/**
 * "Clients par jour ouvert", the visitors of each season, what they make over the year; then "Le
 * panier type", its lines and "Panier moyen", and "Changer le panier" (`Previsionnel-ventes`).
 */
function VisitorsParts({
  sale,
  way,
  onAnswered,
  onChangeBasket,
}: {
  readonly sale: ShownForecastSale;
  readonly way: VisitorsAndBasketShown;
  readonly onAnswered: Answered;
  readonly onChangeBasket: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = useSaleChange(sale, onAnswered);
  const given = visitorsGiven(way);
  return (
    <>
      <InspectorSection title={t("forecast.sales.visitors.title")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            label={t("forecast.sales.visitors.winter")}
            value={way.visitorsInWinter}
            {...errorOn(refusal, "visitorsInWinter")}
            onLeft={(typed) => void change({ way: { ...given, visitorsInWinter: typed } })}
          />
          <FigureField
            label={t("forecast.sales.visitors.summer")}
            value={way.visitorsInSummer}
            {...errorOn(refusal, "visitorsInSummer")}
            onLeft={(typed) => void change({ way: { ...given, visitorsInSummer: typed } })}
          />
        </FieldGrid>
        <p className="forecast-isec-text">{way.visitorsSaid}</p>
      </InspectorSection>
      <InspectorSection
        title={t("forecast.sales.basket.title")}
        meta={t("forecast.sales.basket.meta")}
      >
        <Lines>
          {way.basket.map(({ id, line }) => (
            <SaleLine key={id} line={line} />
          ))}
          <SaleLine line={way.total} isTotal />
        </Lines>
        <div className="forecast-sale-action">
          <Button size={ButtonSize.Small} onClick={onChangeBasket}>
            {t("forecast.sales.basket.change")}
          </Button>
        </div>
      </InspectorSection>
    </>
  );
}

/** What a cost leaves out, each with "Donner un prix" when it is a price to give. */
function MissingLines({
  missing,
  onGivePrice,
}: {
  readonly missing: readonly ForecastMissing[];
  readonly onGivePrice: (articleId: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <>
      {missing.map((item) => (
        <Line
          key={`${item.label} ${item.detail}`}
          swatch={Swatch.Warn}
          label={item.label}
          detail={item.detail}
        >
          {item.articleId === null ? null : (
            <Button
              size={ButtonSize.Small}
              aria-label={t("forecast.summary.missingNamed", {
                action: t("forecast.sales.cost.givePrice"),
                missing: item.label,
              })}
              onClick={() => {
                if (item.articleId !== null) {
                  onGivePrice(item.articleId);
                }
              }}
            >
              {t("forecast.sales.cost.givePrice")}
            </Button>
          )}
        </Line>
      ))}
    </>
  );
}

/**
 * "Sur l'année", its amount and last year's "pour mémoire"; "Réparti par mois", the share of each
 * month, their total and "Reprendre 2026"; "Son coût", incomplete with what it leaves out
 * (`Previsionnel-ventes-montant`, `Previsionnel-ventes-incomplet`).
 */
function AmountParts({
  sale,
  way,
  months,
  onAnswered,
  onGivePrice,
}: {
  readonly sale: ShownForecastSale;
  readonly way: AmountOverTheYearShown;
  readonly months: readonly CalendarMonth[];
  readonly onAnswered: Answered;
  readonly onGivePrice: (articleId: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change, write } = useSaleChange(sale, onAnswered);
  const given = amountGiven(way);
  // The shares as typed, each sent with the others once one is left.
  const [shares, setShares] = useState<readonly string[]>(way.shares);
  const isIncomplete = sale.missing.length > 0;
  const [costs, ...others] = way.lines;
  return (
    <>
      <InspectorSection title={t("forecast.sales.amount.title")} meta={null}>
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            label={way.yearShown}
            value={way.amount}
            after="€"
            {...errorOn(refusal, "amount")}
            onLeft={(typed) => void change({ way: { ...given, amount: typed } })}
          />
          <FigureField
            label={way.lastYearShown}
            value={sale.lastYear ?? ""}
            after="€"
            {...errorOn(refusal, "lastYear")}
            onLeft={(typed) => void change({ lastYear: typed.trim() === "" ? null : typed })}
          />
        </FieldGrid>
      </InspectorSection>
      <InspectorSection
        title={t("forecast.sales.amount.spread")}
        meta={t("forecast.sales.amount.spreadMeta")}
      >
        <div className="forecast-months">
          {months.map((month, at) => (
            <Field
              key={month.month}
              label={month.label}
              type={FieldType.Decimal}
              isFigure
              value={shares[at] ?? ""}
              onValueChange={(typed) =>
                setShares(shares.map((share, which) => (which === at ? typed : share)))
              }
              onBlur={() => {
                if (shares.some((share, which) => share !== way.shares[which])) {
                  void change({ way: { ...given, shares: [...shares] } });
                }
              }}
            />
          ))}
        </div>
        <div className="forecast-spread-foot">
          {refusal?.field === "shares" ? (
            <p className="forecast-sale-refusal" role="alert">
              {refusal.said}
            </p>
          ) : (
            <Text tone={TextTone.Muted} size={TextSize.Small}>
              {way.sharesTotal}
            </Text>
          )}
          {way.lastYearShares === null ? null : (
            <Button
              size={ButtonSize.Small}
              onClick={() => void write(() => desktopApi.takeLastYearSpread(sale.id))}
            >
              {way.takeLastYear}
            </Button>
          )}
        </div>
      </InspectorSection>
      <InspectorSection
        title={t("forecast.sales.cost.title")}
        meta={isIncomplete ? t("forecast.sales.cost.incomplete") : null}
      >
        <Lines>
          {costs === undefined ? null : (
            <SaleLine line={costs} {...(isIncomplete ? { valueTone: RowTone.Warn } : {})} />
          )}
          {isIncomplete ? <MissingLines missing={sale.missing} onGivePrice={onGivePrice} /> : null}
          {others.map((line) => (
            <SaleLine key={line.label} line={line} />
          ))}
        </Lines>
      </InspectorSection>
    </>
  );
}

/**
 * "D'où ça vient": "Source", the pop-up of the six sources, written once chosen; the note, written
 * once it is left; and what becomes of them.
 */
function SourceAndNote({
  sale,
  onAnswered,
}: {
  readonly sale: ShownForecastSale;
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = useSaleChange(sale, onAnswered);
  const [note, setNote] = useState(sale.note ?? "");
  const source = t("forecast.sales.source.label");
  return (
    <InspectorSection title={t("forecast.sales.source.title")} meta={null}>
      <div className="forecast-source">
        <div className="ui-field">
          <span className="ui-label" aria-hidden="true">
            {source}
          </span>
          <Menu
            trigger={{
              look: TriggerLook.PopUp,
              label: sale.sourceShown,
              name: t("forecast.sales.source.named", { source: sale.sourceShown }),
            }}
            items={SOURCES.map((key) => ({
              value: key,
              label: t(`forecast.sales.source.${key}`),
              isChecked: key === sale.source,
            }))}
            onChoose={(value) => {
              const chosen = SOURCES.find((key) => key === value);
              if (chosen !== undefined && chosen !== sale.source) {
                void change({ source: chosen });
              }
            }}
          />
        </div>
      </div>
      <Field
        label={t("forecast.sales.source.note")}
        isLabelHidden
        isMultiline
        placeholder={t("forecast.sales.source.notePlaceholder")}
        value={note}
        onValueChange={setNote}
        onBlur={() => {
          if (note !== (sale.note ?? "")) {
            void change({ note: note.trim() === "" ? null : note });
          }
        }}
        {...errorOn(refusal, "note")}
      />
      {refusal === undefined || refusal.field !== undefined ? null : (
        <p className="forecast-sale-refusal" role="alert">
          {refusal.said}
        </p>
      )}
      <Text tone={TextTone.Muted} size={TextSize.Small}>
        {t("forecast.sales.source.inTheExport")}
      </Text>
    </InspectorSection>
  );
}

/**
 * The inspector of the sale selected (CPT-27.11): its header and its menu; what it is made of, by
 * its way, the visitors and their basket or an amount over the year (the market and the
 * gatherings come with CPT-27.27); then where it comes from. Every figure and sentence is the
 * core's; a field is written once it is left, its refusal said on it.
 */
export function SaleInspector({
  sale,
  months,
  menu,
  onAnswered,
  onChangeBasket,
  onGivePrice,
}: {
  readonly sale: ShownForecastSale;
  readonly months: readonly CalendarMonth[];
  readonly menu: ReactNode;
  readonly onAnswered: Answered;
  readonly onChangeBasket: () => void;
  readonly onGivePrice: (articleId: string) => void;
}): ReactElement {
  const { way } = sale;
  // What the core holds of the way: its fields start again from it once it changes.
  const held = JSON.stringify(way);
  return (
    <>
      <SaleHeader sale={sale} menu={menu} />
      {way.kind === "visitors_and_basket" ? (
        <VisitorsParts
          key={held}
          sale={sale}
          way={way}
          onAnswered={onAnswered}
          onChangeBasket={onChangeBasket}
        />
      ) : null}
      {way.kind === "amount_over_the_year" ? (
        <AmountParts
          key={`${held} ${sale.lastYear ?? ""}`}
          sale={sale}
          way={way}
          months={months}
          onAnswered={onAnswered}
          onGivePrice={onGivePrice}
        />
      ) : null}
      <SourceAndNote
        key={`${sale.source} ${sale.note ?? ""}`}
        sale={sale}
        onAnswered={onAnswered}
      />
    </>
  );
}
