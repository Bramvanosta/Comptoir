import {
  ColumnAlign,
  FigureCell,
  HandIcon,
  List,
  ListAddRow,
  NameCell,
  RateTone,
  SearchIcon,
  Section,
  SectionHeader,
  Segmented,
  SegmentedSize,
  Table,
  type TableColumn,
  type TableRow,
  TextCell,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type {
  Labour,
  MarginStateShown,
  ProductSoldOnChannel,
  ProductsSoldOnChannel,
  ShownChannel,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import {
  PackagingChoiceOf,
  PriceInPlace,
  type ProductOnChannel,
  VatChoice,
} from "./channel-product-cells.tsx";
import { badgeOfProduct, ProductSearch } from "./selling-on-a-channel.tsx";
import "./channels.css";

/** The tone of a margin rate, as its state against the target of the channel says it (Q-1009). */
const TONE_OF: Readonly<Record<MarginStateShown, RateTone>> = {
  reached: RateTone.Good,
  under: RateTone.Bad,
  incomplete: RateTone.Warn,
  no_target: RateTone.Plain,
  no_vat_rate: RateTone.Plain,
};

/** The two positions of the labour switch, as the core takes them. */
const LABOUR_POSITIONS: readonly Labour[] = ["included", "left_out"];

function labourOf(value: string): Labour {
  return LABOUR_POSITIONS.find((position) => position === value) ?? "included";
}

/** The columns of the table: without VAT, the price is the price typed and no rate is said. */
function columnsOf(t: TFunction, subjectToVat: boolean): readonly TableColumn[] {
  const end = ColumnAlign.End;
  return [
    { label: t("profitability.channels.product") },
    subjectToVat
      ? { label: t("profitability.channels.priceIncludingTax"), align: end }
      : { label: t("profitability.channels.price"), align: end },
    ...(subjectToVat ? [{ label: t("profitability.channels.vat"), align: end }] : []),
    { label: t("profitability.channels.packaging") },
    { label: t("profitability.channels.fullCost"), align: end },
    { label: t("profitability.channels.margin"), align: end },
    { label: t("profitability.channels.marginRate"), align: end },
  ];
}

/** What a row does with what is changed in it. */
type RowActions = {
  readonly onChanged: () => void;
  readonly onFailed: (said: string) => void;
  readonly onEmptied: (sold: ProductSoldOnChannel) => void;
};

/**
 * A product as its row shows it, every word and figure the core's, marked when it is to look at:
 * its price edited in place, its VAT and its packaging the texts that open their pop-ups.
 */
function rowOf(
  channelId: string,
  sold: ProductSoldOnChannel,
  subjectToVat: boolean,
  actions: RowActions,
): TableRow {
  const { margin } = sold;
  const on: ProductOnChannel = { channelId, product: margin.product, name: sold.name };
  const vat = subjectToVat
    ? [
        <TextCell
          key="vat"
          text={
            <VatChoice
              on={on}
              vatRateShown={margin.vatRateShown ?? ""}
              onChanged={actions.onChanged}
              onFailed={actions.onFailed}
            />
          }
          isMuted
        />,
      ]
    : [];
  const packaging = (
    <PackagingChoiceOf
      on={on}
      packagingNamed={sold.packagingNamed ?? margin.packagingShown}
      onChanged={actions.onChanged}
      onFailed={actions.onFailed}
    />
  );
  return {
    id: sold.saleId,
    isFlagged: sold.isToLookAt,
    cells: [
      <NameCell
        key="name"
        badge={badgeOfProduct(sold.icon, margin.product.kind)}
        title={sold.name}
        subtitle={sold.subtitleShown}
      />,
      <PriceInPlace
        key="price"
        on={on}
        priceShown={margin.priceShown}
        onChanged={actions.onChanged}
        onEmptied={() => actions.onEmptied(sold)}
      />,
      ...vat,
      sold.packagingNamed === null ? (
        <TextCell key="packaging" text={packaging} isMuted />
      ) : (
        <TextCell key="packaging" text={packaging} extra={margin.packagingShown} />
      ),
      margin.fullCostShown,
      sold.marginCellShown ?? "",
      <FigureCell key="rate" figure={sold.rateCellShown} tone={TONE_OF[margin.state]} />,
    ],
  };
}

/**
 * The taking off of a product emptied of its price (Q-1105): its row hidden at once and the banner
 * "Retiré de Marché : Flan vanille." (an example), which brings it back with "Annuler" and sends
 * it once closed, as a removal waiting for its banner is (CPT-07.12, CPT-25.17).
 */
function useTakingOff(
  channel: ShownChannel,
  focusTheSearch: () => void,
  focusThePrice: (label: string) => void,
) {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { removeLater } = usePendingRemovals();
  return (sold: ProductSoldOnChannel): void => {
    const { product } = sold.margin;
    removeLater({
      id: sold.saleId,
      message: t("profitability.channels.removed", { channel: channel.name, name: sold.name }),
      page: pathname,
      send: async () => {
        const stopped = await sent(() =>
          answerOrError(desktopApi.stopSelling(channel.id, product)),
        );
        if ("data" in stopped) {
          return undefined;
        }
        if ("failure" in stopped && stopped.failure.kind === "product_not_sold") {
          return undefined;
        }
        return t("profitability.channels.notRemoved", {
          name: sold.name,
          channel: channel.name,
          why: t(
            "isUnreachable" in stopped
              ? "profitability.channels.unreachable"
              : "profitability.channels.changeFailed",
          ),
        });
      },
      focusWhenBack: () => focusThePrice(t("profitability.channels.priceOf", { name: sold.name })),
      focusWhenSent: focusTheSearch,
    });
  };
}

/**
 * "Produits vendus sur ce canal" (`Canaux`, `Rentabilite-canal-vide`, `Rentabilite-canal-article`):
 * how many and how many to look at, the labour switch, and the table of the products, those the
 * core marks first, each changed in its row (CPT-13.10), or "aucun"; then the row that sells,
 * which searches what the channel may still sell and sells it from its popover. A product whose
 * price is emptied is hidden behind its banner. Without VAT, no column of VAT and the price as
 * typed (`Rentabilite-canaux-sans-tva`). Every change is the core's to answer: the products are
 * read again after it.
 */
export function ChannelProducts({
  channel,
  sold,
  labour,
  onLabourChosen,
  onChanged,
}: {
  readonly channel: ShownChannel;
  readonly sold: ProductsSoldOnChannel;
  readonly labour: Labour;
  readonly onLabourChosen: (labour: Labour) => void;
  /** Something sold on the channel changed: its products are read again. */
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { isHidden } = usePendingRemovals();
  const [isSearching, setIsSearching] = useState(false);
  const [failure, setFailure] = useState<string | undefined>(undefined);
  const section = useRef<HTMLElement>(null);
  // Whether the row at rest takes the focus once drawn again: after a sale, or the search left.
  const isRowFocused = useRef(false);
  const focusTheSearch = (): void => {
    section.current?.querySelector<HTMLElement>(".ui-row-add")?.focus();
  };
  const focusThePrice = (label: string): void => {
    section.current
      ?.querySelector<HTMLElement>(`input[aria-label="${CSS.escape(label)}"]`)
      ?.focus();
  };
  const takeOff = useTakingOff(channel, focusTheSearch, focusThePrice);

  useEffect(() => {
    if (isRowFocused.current && !isSearching) {
      isRowFocused.current = false;
      focusTheSearch();
    }
  });

  const backAtRest = (): void => {
    isRowFocused.current = true;
    setIsSearching(false);
  };
  const actions: RowActions = {
    onChanged: () => {
      setFailure(undefined);
      onChanged();
    },
    onFailed: setFailure,
    onEmptied: takeOff,
  };
  const sell = t("profitability.channels.sell");
  const label = t("profitability.channels.productsOf", { name: channel.name });
  const shown = sold.products.filter(({ saleId }) => !isHidden(saleId));
  const search = isSearching ? (
    <ProductSearch
      channelId={channel.id}
      channelName={channel.name}
      labour={labour}
      subjectToVat={sold.subjectToVat}
      onSold={() => {
        backAtRest();
        onChanged();
      }}
      onLeft={backAtRest}
    />
  ) : undefined;
  const isEmpty = sold.products.length === 0;
  return (
    <Section ref={section}>
      <SectionHeader
        title={t("profitability.channels.products")}
        meta={sold.productsShown}
        {...(isEmpty
          ? {}
          : {
              actions: (
                <Segmented
                  label={t("profitability.labour.name")}
                  size={SegmentedSize.Small}
                  options={[
                    {
                      value: "included",
                      label: t("profitability.channels.withLabour"),
                      icon: HandIcon,
                    },
                    { value: "left_out", label: t("profitability.channels.withoutLabour") },
                  ]}
                  value={labour}
                  onValueChange={(chosen) => onLabourChosen(labourOf(chosen))}
                />
              ),
            })}
      />
      {isEmpty ? (
        <List label={label}>
          <ListAddRow
            icon={SearchIcon}
            onAdd={() => setIsSearching(true)}
            {...(search === undefined ? {} : { search })}
          >
            {sell}
          </ListAddRow>
        </List>
      ) : (
        <Table
          label={label}
          columns={columnsOf(t, sold.subjectToVat)}
          rows={shown.map((product) => rowOf(channel.id, product, sold.subjectToVat, actions))}
          add={{
            label: sell,
            icon: SearchIcon,
            onAdd: () => setIsSearching(true),
            ...(search === undefined ? {} : { search }),
          }}
        />
      )}
      {failure === undefined ? null : (
        <p className="channel-products-failure" role="alert">
          {failure}
        </p>
      )}
    </Section>
  );
}
