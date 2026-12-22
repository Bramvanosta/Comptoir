import {
  ButtonSize,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  Lines,
  Menu,
  PlusIcon,
  Segmented,
  TriggerLook,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ByMarketShown,
  CalendarMonth,
  MarketForecastKey,
  ProductLineGiven,
  ShownForecastSale,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { EVERY_PART } from "../profitability/station-preferences.tsx";
import {
  type Answered,
  errorOn,
  FigureField,
  MonthsFields,
  SaleLine,
  useSaleChange,
} from "./sale-fields.tsx";
import { marketGiven } from "./sale-writes.ts";
import { InspectorSection } from "./summary-parts.tsx";

/** The two ways of a market, in the order of its segmented control. */
const WAYS: readonly MarketForecastKey[] = ["product_by_product", "one_amount"];

/** The key of a product, whatever its kind: `recipe 6000…`. */
function keyOf(product: ProductLineGiven["product"]): string {
  return `${product.kind} ${product.id}`;
}

/** Whether pieces typed are none: empty, or 0 however written (`0`, `0,0`). */
function isNone(typed: string): boolean {
  return /^0*(?:[,.]0*)?$/u.test(typed.trim());
}

/** A product added from "Ajouter un produit", its pieces still to type. */
type Added = {
  readonly product: ProductLineGiven["product"];
  readonly name: string;
  readonly price: string;
};

/**
 * A row of a product of the market: its name, its pieces in their field, labelled by the product,
 * and the price of a piece on the channel, muted.
 */
function PiecesRow({
  name,
  price,
  value,
  isFocused = false,
  error,
  onLeft,
}: {
  readonly name: string;
  readonly price: string;
  readonly value: string;
  readonly isFocused?: boolean;
  readonly error?: string;
  readonly onLeft: (typed: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [typed, setTyped] = useState(value);
  const input = useRef<HTMLElement>(null);
  // A product just added takes the focus once, its pieces to type: after the menu it was chosen
  // from has given the focus back to its trigger, which it does in a microtask as it closes.
  useEffect(() => {
    if (isFocused) {
      void Promise.resolve().then(() => input.current?.focus());
    }
  }, [isFocused]);
  return (
    <>
      <span className="forecast-market-name">{name}</span>
      <Field
        label={t("forecast.sales.market.pieces", { name })}
        isLabelHidden
        type={FieldType.Decimal}
        isFigure
        value={typed}
        onValueChange={setTyped}
        ref={input}
        onBlur={() => {
          if (typed !== value || error !== undefined || isFocused) {
            onLeft(typed);
          }
        }}
        {...(error === undefined ? {} : { error })}
      />
      <span className="forecast-market-price">{price}</span>
    </>
  );
}

/**
 * The market product by product (`Previsionnel-ventes-volumes`): a row per product with its
 * pieces and its price, "Ajouter un produit" listing the products of the channel not yet listed,
 * then the lines of a market. Pieces set to 0 take their product out.
 */
function ProductByProduct({
  sale,
  way,
  onAnswered,
}: {
  readonly sale: ShownForecastSale;
  readonly way: ByMarketShown;
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = useSaleChange(sale, onAnswered);
  const sold = useAskedListing(
    () => desktopApi.readProductsSoldOnChannel(sale.channelId, EVERY_PART),
    { atOnce: sale.channelId },
  );
  const [pieces, setPieces] = useState<readonly string[]>(way.pieces.map((line) => line.quantity));
  const [added, setAdded] = useState<Added | undefined>(undefined);
  const listed = new Set(way.pieces.map(({ product }) => keyOf(product)));
  if (added !== undefined) {
    listed.add(keyOf(added.product));
  }
  const toAdd = (sold.listed?.products ?? []).filter(
    ({ margin }) => !listed.has(keyOf(margin.product)),
  );

  /** The pieces as typed, a product at 0 left out, the one added last with its own. */
  function send(typed: readonly string[], addedTyped?: string): void {
    const lines: ProductLineGiven[] = way.pieces.flatMap(({ id, product }, at) => {
      const quantity = typed[at] ?? "";
      return isNone(quantity) ? [] : [{ id, product, quantity }];
    });
    if (added !== undefined && addedTyped !== undefined && !isNone(addedTyped)) {
      lines.push({ product: added.product, quantity: addedTyped });
    }
    void change({ way: { ...marketGiven(way), pieces: lines } });
  }

  return (
    <>
      <div className="forecast-market-pieces">
        {way.pieces.map((line, at) => (
          <PiecesRow
            key={line.id}
            name={line.line.label}
            price={line.line.value}
            value={line.quantity}
            onLeft={(typed) => {
              const all = pieces.map((was, which) => (which === at ? typed : was));
              setPieces(all);
              send(all);
            }}
          />
        ))}
        {added === undefined ? null : (
          <PiecesRow
            key={keyOf(added.product)}
            name={added.name}
            price={added.price}
            value=""
            isFocused
            {...errorOn(refusal, "pieces")}
            onLeft={(typed) => {
              if (isNone(typed)) {
                setAdded(undefined);
                return;
              }
              send(pieces, typed);
            }}
          />
        )}
      </div>
      {added === undefined && refusal?.field === "pieces" ? (
        <p className="forecast-sale-refusal" role="alert">
          {refusal.said}
        </p>
      ) : null}
      {toAdd.length === 0 ? null : (
        <div className="forecast-sale-action">
          <Menu
            trigger={{
              look: TriggerLook.Button,
              label: t("forecast.sales.market.add"),
              icon: PlusIcon,
              size: ButtonSize.Small,
            }}
            items={toAdd.map(({ name, margin }) => ({
              value: keyOf(margin.product),
              label: name,
              figure: margin.priceShown,
            }))}
            onChoose={(value) => {
              const chosen = toAdd.find(({ margin }) => keyOf(margin.product) === value);
              if (chosen !== undefined) {
                setAdded({
                  product: chosen.margin.product,
                  name: chosen.name,
                  price: chosen.margin.priceShown,
                });
              }
            }}
            isAlignedOnTheStart
          />
        </div>
      )}
      <div className="forecast-market-lines">
        <Lines>
          {way.lines.map((line) => (
            <SaleLine key={line.label} line={line} />
          ))}
        </Lines>
      </div>
    </>
  );
}

/**
 * The market as one amount (`Previsionnel-ventes-volumes-montant`): "Montant par marché" and its
 * "Coûts variables", those of the channel, then the lines of a market. The core refuses either on
 * the one amount: its refusal is said on the field left last.
 */
function OneAmount({
  sale,
  way,
  onAnswered,
}: {
  readonly sale: ShownForecastSale;
  readonly way: ByMarketShown;
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = useSaleChange(sale, onAnswered);
  const amount = way.oneAmount ?? "";
  // The rate to the unit, as the core shows it: the exact rate it keeps is written again only when
  // the person types another one (`costRate: null` keeps it).
  const rate = way.costRate ?? "";
  const [left, setLeft] = useState<"amount" | "rate">("amount");
  const refused = errorOn(refusal, "oneAmount");
  return (
    <>
      <FieldGrid columns={FieldGridColumns.Two}>
        <FigureField
          label={t("forecast.sales.market.oneAmount")}
          value={amount}
          after="€"
          {...(left === "amount" ? refused : {})}
          onLeft={(typed) => {
            setLeft("amount");
            void change({
              way: { ...marketGiven(way), oneAmount: { amount: typed, costRate: null } },
            });
          }}
        />
        <FigureField
          label={t("forecast.sales.market.costRate")}
          value={rate}
          after="%"
          hint={t("forecast.sales.market.ofTheChannel")}
          {...(left === "rate" ? refused : {})}
          onLeft={(typed) => {
            setLeft("rate");
            void change({
              way: { ...marketGiven(way), oneAmount: { amount, costRate: typed } },
            });
          }}
        />
      </FieldGrid>
      <div className="forecast-market-lines">
        <Lines>
          {way.lines.map((line) => (
            <SaleLine key={line.label} line={line} />
          ))}
        </Lines>
      </div>
    </>
  );
}

/**
 * "Par marché", its segmented control switching between the pieces and one amount, the pieces kept
 * as they were; then "Marchés", the markets of each month.
 */
export function MarketParts({
  sale,
  way,
  months,
  onAnswered,
}: {
  readonly sale: ShownForecastSale;
  readonly way: ByMarketShown;
  readonly months: readonly CalendarMonth[];
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change, write } = useSaleChange(sale, onAnswered);
  const chosen: MarketForecastKey = way.asOneAmount ? "one_amount" : "product_by_product";
  return (
    <>
      <InspectorSection
        title={t("forecast.sales.market.title")}
        meta={
          way.asOneAmount
            ? t("forecast.sales.market.oneAmountMeta")
            : t("forecast.sales.market.meta", { channel: sale.channelName ?? "" })
        }
      >
        <div className="forecast-market-way">
          <Segmented
            label={t("forecast.sales.market.how")}
            options={WAYS.map((value) => ({
              value,
              label: t(`forecast.sales.market.ways.${value}`),
            }))}
            value={chosen}
            onValueChange={(value) => {
              const to = WAYS.find((key) => key === value);
              if (to !== undefined && to !== chosen) {
                void write(() => desktopApi.switchForecastMarket(sale.id, to));
              }
            }}
          />
        </div>
        {way.asOneAmount ? (
          <OneAmount sale={sale} way={way} onAnswered={onAnswered} />
        ) : (
          <ProductByProduct sale={sale} way={way} onAnswered={onAnswered} />
        )}
      </InspectorSection>
      <InspectorSection
        title={t("forecast.sales.market.markets")}
        meta={t("forecast.sales.market.perMonth")}
      >
        <MonthsFields
          months={months}
          values={way.markets}
          onLeft={(markets) => void change({ way: { ...marketGiven(way), markets } })}
        />
        {refusal?.field === "markets" ? (
          <p className="forecast-sale-refusal" role="alert">
            {refusal.said}
          </p>
        ) : null}
      </InspectorSection>
    </>
  );
}
