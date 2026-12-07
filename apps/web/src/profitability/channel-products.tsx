import {
  BadgeColour,
  ChefHatIcon,
  ColumnAlign,
  FigureCell,
  HandIcon,
  hueOfIcon,
  iconOfKey,
  List,
  ListAddRow,
  NameCell,
  PackageIcon,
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
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type {
  Labour,
  MarginStateShown,
  ProductSoldOnChannel,
  ProductsSoldOnChannel,
} from "../api/bindings.ts";

/** The tone of a margin rate, as its state against the target of the channel says it (Q-1009). */
const TONE_OF: Readonly<Record<MarginStateShown, RateTone>> = {
  reached: RateTone.Good,
  under: RateTone.Bad,
  incomplete: RateTone.Warn,
  no_target: RateTone.Plain,
  no_vat_rate: RateTone.Plain,
};

/** The badge of a product without an icon this version draws: a recipe's toque, an article's box. */
const BADGE_OF_A_KIND = {
  recipe: { colour: BadgeColour.Gold, icon: ChefHatIcon },
  article: { colour: BadgeColour.Blue, icon: PackageIcon },
} as const;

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

/** A product as its row shows it, every word and figure the core's, marked when it is to look at. */
function rowOf(sold: ProductSoldOnChannel, subjectToVat: boolean): TableRow {
  const { margin } = sold;
  const fallback = BADGE_OF_A_KIND[margin.product.kind];
  const badge = {
    colour: hueOfIcon(sold.icon, fallback.colour),
    icon: iconOfKey(sold.icon, fallback.icon),
  };
  const vat = subjectToVat ? [<TextCell key="vat" text={margin.vatRateShown ?? ""} isMuted />] : [];
  return {
    id: `${margin.product.kind}-${margin.product.id}`,
    isFlagged: sold.isToLookAt,
    cells: [
      <NameCell key="name" badge={badge} title={sold.name} subtitle={sold.subtitleShown} />,
      margin.priceShown,
      ...vat,
      sold.packagingNamed === null ? (
        <TextCell key="packaging" text={margin.packagingShown} isMuted />
      ) : (
        <TextCell key="packaging" text={sold.packagingNamed} extra={margin.packagingShown} />
      ),
      margin.fullCostShown,
      sold.marginCellShown ?? "",
      <FigureCell key="rate" figure={sold.rateCellShown} tone={TONE_OF[margin.state]} />,
    ],
  };
}

/**
 * "Produits vendus sur ce canal" (`Canaux`, `Rentabilite-canal-vide`): how many and how many to look
 * at, the labour switch, and the table of the products, those the core marks first, or "aucun" and
 * the row to sell alone; the row to sell searches from CPT-13.10. Without VAT, no column of VAT and
 * the price as typed (`Rentabilite-canaux-sans-tva`).
 */
export function ChannelProducts({
  channelName,
  sold,
  labour,
  onLabourChosen,
}: {
  readonly channelName: string;
  readonly sold: ProductsSoldOnChannel;
  readonly labour: Labour;
  readonly onLabourChosen: (labour: Labour) => void;
}): ReactElement {
  const { t } = useTranslation();
  const sell = t("profitability.channels.sell");
  const label = t("profitability.channels.productsOf", { name: channelName });
  const isEmpty = sold.products.length === 0;
  return (
    <Section>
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
          <ListAddRow icon={SearchIcon} onAdd={() => undefined}>
            {sell}
          </ListAddRow>
        </List>
      ) : (
        <Table
          label={label}
          columns={columnsOf(t, sold.subjectToVat)}
          rows={sold.products.map((product) => rowOf(product, sold.subjectToVat))}
          add={{ label: sell, icon: SearchIcon, onAdd: () => undefined }}
        />
      )}
    </Section>
  );
}
