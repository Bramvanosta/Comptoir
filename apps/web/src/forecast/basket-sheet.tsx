import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  List,
  ListRow,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ForecastSaleWritten,
  ProductLineGiven,
  ProductSoldOnChannel,
  ShownForecastSale,
  VisitorsAndBasketShown,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { badgeOfProduct } from "../profitability/selling-on-a-channel.tsx";
import { EVERY_PART } from "../profitability/station-preferences.tsx";
import { type SaleRefusal, saleRefusalOf, useSaleWrite, visitorsGiven } from "./sale-writes.ts";

/** The key of a product, whatever its kind: `recipe 6000…`. */
function keyOf({ product }: { readonly product: ProductLineGiven["product"] }): string {
  return `${product.kind} ${product.id}`;
}

/**
 * The basket as the fields give it: a line for each product given a quantity, in the order of the
 * channel, a product already in the basket keeping its line.
 */
function basketOf(
  products: readonly ProductSoldOnChannel[],
  quantities: Readonly<Record<string, string>>,
  way: VisitorsAndBasketShown,
): ProductLineGiven[] {
  return products.flatMap(({ margin }) => {
    const key = keyOf(margin);
    const quantity = (quantities[key] ?? "").trim();
    if (quantity === "") {
      return [];
    }
    const line = way.basket.find((held) => keyOf(held) === key);
    return [{ ...(line === undefined ? {} : { id: line.id }), product: margin.product, quantity }];
  });
}

/**
 * The form of the basket, mounted as the sheet opens: a row per product the channel sells with
 * its quantity a visitor, those of the basket filled; sent once with the visitors as they are, the
 * sheet closes on the core's answer, a refusal said under the rows.
 */
function BasketForm({
  sale,
  way,
  onChanged,
  onCancel,
}: {
  readonly sale: ShownForecastSale;
  readonly way: VisitorsAndBasketShown;
  readonly onChanged: (written: ForecastSaleWritten) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const sold = useAskedListing(
    () => desktopApi.readProductsSoldOnChannel(sale.channelId, EVERY_PART),
    { atOnce: sale.channelId },
  );
  const [quantities, setQuantities] = useState<Readonly<Record<string, string>>>(() => {
    const held: Record<string, string> = {};
    for (const line of way.basket) {
      held[keyOf(line)] = line.quantity;
    }
    return held;
  });
  const [refusal, setRefusal] = useState<SaleRefusal | undefined>(undefined);
  const { isSending, send } = useSaleWrite();
  const products = sold.listed?.products ?? [];

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const changed = await send(() =>
      desktopApi.changeForecastSale(sale.id, {
        way: { ...visitorsGiven(way), basket: basketOf(products, quantities, way) },
      }),
    );
    if (changed === undefined) {
      return;
    }
    if ("data" in changed) {
      onChanged(changed.data);
      return;
    }
    setRefusal(saleRefusalOf(t, changed));
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        {sold.hasFailed ? (
          <ListingFailure
            message={t("forecast.sales.basket.loadFailed")}
            onRetry={sold.readAgain}
          />
        ) : (
          <List label={t("forecast.sales.basket.products")}>
            {products.map((product) => {
              const key = keyOf(product.margin);
              return (
                <ListRow
                  key={key}
                  badge={badgeOfProduct(product.icon, product.margin.product.kind)}
                  title={product.name}
                  subtitle={product.margin.priceShown}
                >
                  <span className="forecast-basket-quantity">
                    <Field
                      label={t("forecast.sales.basket.quantity", { name: product.name })}
                      isLabelHidden
                      type={FieldType.Decimal}
                      isFigure
                      value={quantities[key] ?? ""}
                      onValueChange={(typed) => setQuantities({ ...quantities, [key]: typed })}
                    />
                  </span>
                </ListRow>
              );
            })}
          </List>
        )}
      </SheetPart>
      {refusal === undefined ? null : (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {refusal.said}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.sales.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.sales.menu.renaming") : undefined}
        >
          {t("forecast.sales.menu.save")}
        </Button>
      </SheetActions>
    </form>
  );
}

/**
 * "Changer le panier": the products of the sale's channel in a sheet no mockup draws, each with its
 * quantity a visitor (G-27.11-1), as the sheets of a recipe's lines give theirs.
 */
export function BasketSheet({
  sale,
  isOpen,
  onOpenChange,
  onChanged,
}: {
  readonly sale: ShownForecastSale;
  readonly isOpen: boolean;
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onChanged: (written: ForecastSaleWritten) => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const { way } = sale;
  if (way.kind !== "visitors_and_basket") {
    return null;
  }
  return (
    <Sheet
      title={t("forecast.sales.basket.sheetTitle", { name: sale.name })}
      text={t("forecast.sales.basket.sheetText", { channel: sale.channelName ?? "" })}
      width={SheetWidth.Form}
      open={isOpen}
      onOpenChange={onOpenChange}
    >
      {isOpen ? (
        <BasketForm
          sale={sale}
          way={way}
          onChanged={(written) => {
            onOpenChange(false);
            onChanged(written);
          }}
          onCancel={() => onOpenChange(false)}
        />
      ) : null}
    </Sheet>
  );
}
