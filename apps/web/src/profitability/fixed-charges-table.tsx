import {
  BadgeColour,
  BadgeSize,
  Button,
  ButtonVariant,
  ColumnAlign,
  EmptyState,
  FigureCell,
  HouseIcon,
  NameCell,
  Panel,
  PlusIcon,
  ReceiptIcon,
  Section,
  SectionHeader,
  Table,
  type TableRow,
  TextCell,
  ZapIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type { ShownFixedCharge, ShownFixedCharges } from "../api/bindings.ts";
import { chargeSaid, currentAmountOf } from "./fixed-charge-shown.ts";

/** The badge of every charge: a charge has no icon of its own. */
const CHARGE_BADGE = { colour: BadgeColour.Slate, icon: HouseIcon, size: BadgeSize.Line } as const;

/** The marks of the empty state: a rent, the energy, a bill. */
const EMPTY_MARKS = [
  { colour: BadgeColour.Slate, icon: HouseIcon },
  { colour: BadgeColour.Slate, icon: ZapIcon },
  { colour: BadgeColour.Slate, icon: ReceiptIcon },
] as const;

/** A charge as its row writes it: its name, its amount with its period, its share, its day. */
function rowOf(t: TFunction, charge: ShownFixedCharge): TableRow {
  const current = currentAmountOf(charge);
  const said = chargeSaid(t, charge);
  const period =
    current?.period === "year"
      ? t("profitability.venue.charges.perYear")
      : t("profitability.venue.charges.perMonth");
  return {
    id: charge.id,
    cells: [
      <NameCell
        key="name"
        badge={CHARGE_BADGE}
        title={charge.name}
        {...(said === undefined ? {} : { subtitle: said })}
      />,
      <TextCell key="amount" text={current?.amount ?? ""} extra={period} />,
      <FigureCell key="share" figure={charge.perMonth} />,
      <TextCell key="since" text={current?.day ?? ""} isMuted />,
    ],
  };
}

/**
 * "Charges fixes" on Établissement (`Etablissement-charges`): their total per month, then the table
 * of the charges, each its name and what is said under it, its amount with its period, its share
 * per month and the day of its amount; the charge selected is the one of the inspector, the arrows
 * moving the selection, and "Ajouter une charge" under them, drawn as selected while the new charge
 * is written. Without a charge, the empty state and
 * its "Ajouter une charge" (`Etablissement-vide`). Every figure and sentence is the core's.
 */
export function FixedChargesTable({
  charges,
  shown,
  selected,
  isAdding,
  onSelect,
  onAdd,
}: {
  readonly charges: ShownFixedCharges;
  /** The charges shown: those of the core but those hidden behind the banner of a deletion. */
  readonly shown: readonly ShownFixedCharge[];
  readonly selected: string | undefined;
  /** A charge is created in the inspector: "Ajouter une charge" is drawn as selected. */
  readonly isAdding: boolean;
  readonly onSelect: (id: string) => void;
  readonly onAdd: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("profitability.venue.charges.title");
  if (shown.length === 0) {
    return (
      <Section>
        <SectionHeader title={title} />
        <Panel>
          <EmptyState
            marks={EMPTY_MARKS}
            title={t("profitability.venue.charges.empty")}
            text={t("profitability.venue.charges.emptyText")}
          >
            <div className="venue-empty-actions">
              <Button variant={ButtonVariant.Primary} onClick={onAdd}>
                <PlusIcon />
                {t("profitability.venue.charges.add")}
              </Button>
            </div>
          </EmptyState>
        </Panel>
      </Section>
    );
  }
  return (
    <Section>
      <SectionHeader title={title} meta={charges.totalSaid} />
      <Table
        label={title}
        columns={[
          { label: t("profitability.venue.charges.charge") },
          { label: t("profitability.venue.charges.amountColumn"), align: ColumnAlign.End },
          { label: t("profitability.venue.charges.perMonthColumn"), align: ColumnAlign.End },
          { label: t("profitability.venue.charges.since") },
        ]}
        rows={shown.map((charge) => rowOf(t, charge))}
        {...(selected === undefined ? {} : { selected })}
        onSelect={onSelect}
        add={{ label: t("profitability.venue.charges.add"), onAdd, isActive: isAdding }}
      />
    </Section>
  );
}
