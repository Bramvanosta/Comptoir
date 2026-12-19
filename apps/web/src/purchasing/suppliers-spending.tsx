import {
  Badge,
  BadgeColour,
  BadgeSize,
  Content,
  Figure,
  Inspector,
  Line,
  Lines,
  List,
  ListRow,
  MarginBar,
  MarginBarTone,
  RowTone,
  Section,
  SectionHeader,
  Segmented,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, type Ref, useId } from "react";
import { useTranslation } from "react-i18next";
import type {
  ShownSpending,
  ShownSpendingLine,
  ShownSpendingOfSupplier,
  ShownSupplier,
  ShownSupplierSpending,
  SpendingPeriodGiven,
} from "../api/bindings.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { type SpendingChoice, useSpendingOfSupplier } from "./spending.ts";
import type { SupplierChanged } from "./supplier-inspector.tsx";
import { SupplierMenu } from "./supplier-menu.tsx";
import "./suppliers-spending.css";

/** The badge of a supplier, in a row. */
const SUPPLIER_BADGE = { colour: BadgeColour.TypeFournisseur, icon: TruckIcon } as const;

/** The periods "Période" offers, as the core names them. */
const PERIODS: readonly string[] = ["month", "three_months", "twelve_months"];

const isAPeriod = (value: string): value is SpendingPeriodGiven => PERIODS.includes(value);

/**
 * "Période" in the toolbar (`M5-depenses`): the month chosen, then "3 mois" and "12 mois", as the
 * core names them. The first way opens the months that have invoices, the one the period ends
 * with checked, to choose another: choosing one shows that month. "3 mois" and "12 mois" end with
 * the month chosen.
 */
export function SpendingPeriod({
  spending,
  choice,
  onChoose,
}: {
  readonly spending: ShownSpending;
  readonly choice: SpendingChoice;
  readonly onChoose: (choice: SpendingChoice) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Segmented
      label={t("purchasing.suppliers.spending.period")}
      value={choice.period}
      onValueChange={(period) => {
        if (isAPeriod(period)) {
          onChoose({ month: choice.month, period });
        }
      }}
      options={spending.periods.map(({ period, shown }) =>
        period === "month"
          ? {
              value: period,
              label: shown,
              menu: {
                name: t("purchasing.suppliers.spending.month", { month: shown }),
                items: spending.months.map((month) => ({
                  value: month.month,
                  label: month.shown,
                  isChecked: month.isChosen,
                })),
                onChoose: (month) => onChoose({ month, period: "month" }),
              },
            }
          : { value: period, label: shown },
      )}
    />
  );
}

/**
 * A supplier in the list of the spending: its invoices, the bar of its share on a bar of 100, its
 * share and its amount, as the core writes them; one without an invoice in the period muted, with
 * "aucune facture" alone.
 */
function SupplierRow({
  supplier,
  isSelected,
  onSelect,
  selectRef,
}: {
  readonly supplier: ShownSupplierSpending;
  readonly isSelected: boolean;
  readonly onSelect: () => void;
  readonly selectRef: Ref<HTMLButtonElement>;
}): ReactElement {
  const { t } = useTranslation();
  const { shareDrawn, shareShown, amountShown } = supplier;
  return (
    <ListRow
      badge={SUPPLIER_BADGE}
      title={
        supplier.hasNoInvoice ? (
          <span className="spending-muted">{supplier.name}</span>
        ) : (
          supplier.name
        )
      }
      subtitle={supplier.invoicesShown}
      subtitleTone={supplier.hasNoInvoice ? RowTone.Muted : RowTone.Plain}
      isSelected={isSelected}
      onSelect={onSelect}
      selectRef={selectRef}
    >
      {shareDrawn === null || shareShown === null || amountShown === null ? undefined : (
        <>
          <span className="spending-bar">
            <MarginBar
              drawn={shareDrawn}
              tone={MarginBarTone.Signal}
              label={t("purchasing.suppliers.spending.share", { share: shareShown })}
            />
          </span>
          <span className="spending-share">{shareShown}</span>
          <span className="spending-amount">{amountShown}</span>
        </>
      )}
    </ListRow>
  );
}

/**
 * The purchases of the period (`M5-depenses`): the title and the meta of the core, every supplier
 * in the order of the core, those bought from first, the one selected marked, and the total.
 */
export function SpendingList({
  spending,
  shownIds,
  selectedId,
  onSelect,
  rowRef,
}: {
  readonly spending: ShownSpending;
  /** The suppliers shown: one deleted behind its banner is left out. */
  readonly shownIds: ReadonlySet<string>;
  readonly selectedId: string | undefined;
  readonly onSelect: (supplierId: string) => void;
  /** Holds the button of each row, for the screen that gives it the focus. */
  readonly rowRef: (supplierId: string) => Ref<HTMLButtonElement>;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Content>
      <Section>
        <SectionHeader title={spending.title} meta={spending.meta} />
        <div className="spending-list">
          <List label={t("purchasing.suppliers.title")}>
            {spending.suppliers
              .filter(({ supplierId }) => shownIds.has(supplierId))
              .map((supplier) => (
                <SupplierRow
                  key={supplier.supplierId}
                  supplier={supplier}
                  isSelected={supplier.supplierId === selectedId}
                  onSelect={() => onSelect(supplier.supplierId)}
                  selectRef={rowRef(supplier.supplierId)}
                />
              ))}
          </List>
        </div>
        <div className="spending-total">
          <Lines>
            <Line label={spending.totalHeading} value={spending.totalShown} isTotal />
          </Lines>
        </div>
      </Section>
    </Content>
  );
}

/** A part of the inspector: its title, a meta after it if any, then what it holds. */
function InspectorPart({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string;
  readonly children: ReactElement | readonly ReactElement[];
}): ReactElement {
  const headingId = useId();
  return (
    <section className="spending-inspector-part" aria-labelledby={headingId}>
      <h3 id={headingId} className="spending-inspector-heading">
        {title}
        {meta === undefined || meta === "" ? null : (
          <>
            {" "}
            <small>{meta}</small>
          </>
        )}
      </h3>
      {children}
    </section>
  );
}

const lineOf = (line: ShownSpendingLine, isTotal = false): ReactElement => (
  <Line
    key={line.label}
    label={line.label}
    {...(line.detail === null ? {} : { detail: line.detail })}
    value={line.amountShown}
    isTotal={isTotal}
  />
);

/** What the inspector shows of the supplier's spending: its figure, its months, what is bought most. */
function SpendingParts({ of }: { readonly of: ShownSpendingOfSupplier }): ReactElement {
  return (
    <>
      <InspectorPart title={of.figureTitle}>
        <Figure value={of.amountShown} {...(of.unitShown === null ? {} : { unit: of.unitShown })} />
        <p className="spending-inspector-text">{of.sentence}</p>
      </InspectorPart>
      <InspectorPart title={of.monthsTitle}>
        <Lines>
          {of.months.map((month) => lineOf(month))}
          {lineOf(of.monthsTotal, true)}
        </Lines>
      </InspectorPart>
      <InspectorPart title={of.boughtMostTitle} meta={of.boughtMostMeta}>
        {of.nothingBoughtShown === null ? (
          <Lines>{of.boughtMost.map((line) => lineOf(line))}</Lines>
        ) : (
          <p className="spending-inspector-text">{of.nothingBoughtShown}</p>
        )}
      </InspectorPart>
    </>
  );
}

/**
 * The inspector of the supplier selected once the spending shows (`M5-depenses`): its header, its
 * name and its note, with its menu "…"; then "Achats de" the period with its figure and its
 * sentence, its months and their total, and what is bought there most, as the core writes them.
 * Read again once the period or the database changed; what was shown stays meanwhile.
 */
export function SupplierSpendingInspector({
  supplier,
  choice,
  onChanged,
  onRemoved,
}: {
  readonly supplier: ShownSupplier;
  readonly choice: SpendingChoice;
  readonly onChanged: (id: string, changed: SupplierChanged) => void;
  readonly onRemoved: (supplier: ShownSupplier) => void;
}): ReactElement {
  const { t } = useTranslation();
  const read = useSpendingOfSupplier(supplier.id, choice);
  const of = read.listed?.spending ?? undefined;
  return (
    <Inspector label={t("purchasing.suppliers.inspector")}>
      <div className="supplier-inspector-head">
        <Badge colour={BadgeColour.TypeFournisseur} icon={TruckIcon} size={BadgeSize.Large} />
        <div>
          <h2 className="supplier-inspector-name">{supplier.name}</h2>
          <p className="supplier-inspector-note">
            {supplier.note ?? t("purchasing.suppliers.withoutNote")}
          </p>
        </div>
        <div className="spending-inspector-menu">
          <SupplierMenu supplier={supplier} onChanged={onChanged} onRemoved={onRemoved} />
        </div>
      </div>
      {of === undefined ? null : <SpendingParts of={of} />}
      {read.hasFailed && of === undefined ? (
        <ListingFailure
          message={t("purchasing.suppliers.spending.loadFailed")}
          onRetry={read.readAgain}
        />
      ) : null}
    </Inspector>
  );
}
