import {
  Content,
  Inspector,
  List,
  ListAddRow,
  ListRow,
  Section,
  SectionHeader,
  Split,
  Tag,
  TagTone,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  ForecastSaleWritten,
  ListedForecastSale,
  SaleTagTone,
  ScenarioTab,
  ShownCalendar,
  ShownForecastSale,
  ShownForecastSales,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { Path } from "../routes/paths.ts";
import { BasketSheet } from "./basket-sheet.tsx";
import { ForecastEntry, useForecastInTheSidebar } from "./forecast-entries.tsx";
import { ForecastToolbar } from "./forecast-toolbar.tsx";
import { BADGE_OF_THE_WAY } from "./sale-badge.ts";
import { SaleCreationSheet } from "./sale-creation-sheet.tsx";
import { SaleInspector } from "./sale-inspector.tsx";
import { SaleMenu } from "./sale-menu.tsx";
import { scenarioToRead, useScenarioChosen } from "./scenario-chosen.tsx";
import "./forecast.css";

/** The tone of a sale's tag as the core gives it. */
const TAG_TONE: Readonly<Record<SaleTagTone, TagTone>> = {
  outline: TagTone.Outline,
  warn: TagTone.Warn,
};

/** What Ventes reads: the scenarios, the sales of the one chosen, and the months of its year. */
type SalesRead = {
  readonly scenarios: readonly ScenarioTab[];
  readonly scenario: string | null;
  readonly sales: ShownForecastSales;
  readonly calendar: ShownCalendar;
};

/** The scenarios, then the sales and the calendar of the one chosen, or of the base. */
async function readTheSales(chosen: string | null): Promise<SalesRead> {
  const { scenarios } = await desktopApi.listScenarios();
  const scenario = scenarioToRead(chosen, scenarios);
  const [sales, calendar] = await Promise.all([
    desktopApi.listForecastSales(scenario),
    desktopApi.readCalendar(scenario),
  ]);
  return { scenarios, scenario, sales, calendar };
}

/**
 * What a write answered, shown until the core is read again: the list and the sale it answered
 * replace those read, the base being what a write answers.
 */
function useWritten<Read>(read: Read | undefined): {
  readonly shown: Read | undefined;
  readonly keep: (written: Read) => void;
} {
  const [written, setWritten] = useState<{ readonly over: Read | undefined; readonly by: Read }>();
  const shown = written !== undefined && written.over === read ? written.by : read;
  return { shown, keep: (by) => setWritten({ over: read, by }) };
}

/** "Ce que tu penses vendre": a row per sale, the one selected open in the inspector. */
function SalesList({
  sales,
  selected,
  onSelect,
  onAdd,
}: {
  readonly sales: readonly ListedForecastSale[];
  readonly selected: string | undefined;
  readonly onSelect: (id: string) => void;
  readonly onAdd: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("forecast.sales.list.title");
  return (
    <Section>
      <SectionHeader title={title} meta={t("forecast.sales.list.meta")} />
      <List label={title}>
        {sales.map((sale) => (
          <ListRow
            key={sale.id}
            badge={BADGE_OF_THE_WAY[sale.way]}
            title={sale.name}
            subtitle={sale.subtitle}
            isSelected={sale.id === selected}
            onSelect={() => onSelect(sale.id)}
          >
            <Tag tone={TAG_TONE[sale.tagTone]}>{sale.tag}</Tag>
            {/* Its turnover after its tag, in the weight of a total, as `Previsionnel-ventes`. */}
            <span className="forecast-sale-turnover">{sale.turnover}</span>
          </ListRow>
        ))}
        <ListAddRow onAdd={onAdd}>{t("forecast.sales.list.add")}</ListAddRow>
      </List>
    </Section>
  );
}

/**
 * Ventes, the second entry of Prévisionnel (CPT-27.11, `Previsionnel-ventes`): the toolbar and the
 * turnover forecast over the year, a row per sale with its way or "Coût incomplet" and its
 * turnover, the first selected; the inspector of the sale selected. Every figure, tone and
 * sentence is the core's, of the scenario chosen; a write is the base's, and answers the list and
 * the sale again.
 */
export function ForecastSalesScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { scenario: chosen } = useScenarioChosen();
  useForecastInTheSidebar(ForecastEntry.Sales);
  const asked = useAskedListing(() => readTheSales(chosen), { atOnce: chosen ?? "" });
  const list = useWritten(asked.listed?.sales);
  const sales = list.shown?.sales;
  const [selectedId, setSelectedId] = useState<string | undefined>(undefined);
  const [isAdding, setIsAdding] = useState(false);
  const [isChangingTheBasket, setIsChangingTheBasket] = useState(false);
  // Why a deletion did not go through, said over the list.
  const [said, setSaid] = useState<string | undefined>(undefined);
  const selected =
    sales === undefined ? undefined : (sales.find(({ id }) => id === selectedId) ?? sales[0])?.id;
  const scenario = asked.listed?.scenario ?? null;
  const sale = useAskedListing(
    () =>
      selected === undefined
        ? Promise.resolve(undefined)
        : desktopApi.readForecastSale(selected, scenario),
    { atOnce: `${selected ?? ""} ${scenario ?? ""}`, skip: selected === undefined },
  );
  const inspected = useWritten<ShownForecastSale>(sale.listed);
  const shownSale = inspected.shown?.id === selected ? inspected.shown : undefined;

  // A sale brought back from its banner, or its deletion closed, reads the sales again.
  useReadAfterARemoval(asked.readAgain);

  // A sale selected that the list no longer has leaves the first one selected.
  useEffect(() => {
    if (
      sales !== undefined &&
      selectedId !== undefined &&
      !sales.some(({ id }) => id === selectedId)
    ) {
      setSelectedId(undefined);
    }
  }, [sales, selectedId]);

  /** What a write answered: the list and the sale of the base, read again in a scenario. */
  function onAnswered(written: ForecastSaleWritten): void {
    if (scenario !== null) {
      asked.readAgain();
      sale.readAgain();
      return;
    }
    list.keep(written.sales);
    inspected.keep(written.sale);
  }

  /** A sale added: listed and selected, as the core answered it. */
  function onAdded(written: ForecastSaleWritten): void {
    setSelectedId(written.sale.id);
    onAnswered(written);
  }

  /** A sale deleted: the sales left, the first selected. */
  function onDeleted(left: ShownForecastSales | undefined): void {
    setSelectedId(undefined);
    if (left === undefined || scenario !== null) {
      asked.readAgain();
      return;
    }
    list.keep(left);
  }

  const read = asked.listed;
  const toolbar = (
    <ForecastToolbar
      title={t("forecast.entries.sales")}
      {...(list.shown === undefined ? {} : { subtitle: list.shown.toolbarSubtitle })}
      {...(read === undefined ? {} : { scenarios: read.scenarios })}
    />
  );
  if (read === undefined || sales === undefined) {
    return (
      <>
        {toolbar}
        <Content>
          {asked.hasFailed ? (
            <ListingFailure message={t("forecast.sales.loadFailed")} onRetry={asked.readAgain} />
          ) : null}
        </Content>
      </>
    );
  }
  return (
    <>
      {toolbar}
      <Split>
        <Content>
          {said === undefined ? null : (
            <p className="forecast-sale-refusal" role="alert">
              {said}
            </p>
          )}
          <SalesList
            sales={sales}
            selected={selected}
            onSelect={setSelectedId}
            onAdd={() => setIsAdding(true)}
          />
          <SaleCreationSheet
            isOpen={isAdding}
            months={read.calendar.months}
            onOpenChange={setIsAdding}
            onAdded={onAdded}
          />
        </Content>
        <Inspector label={shownSale?.name ?? t("forecast.sales.inspector")}>
          {shownSale === undefined ? null : (
            <SaleInspector
              key={shownSale.id}
              sale={shownSale}
              months={read.calendar.months}
              menu={
                <SaleMenu
                  sale={shownSale}
                  onRenamed={onAnswered}
                  onDeleted={onDeleted}
                  onSaid={setSaid}
                />
              }
              onAnswered={onAnswered}
              onChangeBasket={() => setIsChangingTheBasket(true)}
              onGivePrice={(id) => void navigate(generatePath(Path.Article, { id }))}
            />
          )}
          {shownSale === undefined ? null : (
            <BasketSheet
              sale={shownSale}
              isOpen={isChangingTheBasket}
              onOpenChange={setIsChangingTheBasket}
              onChanged={onAnswered}
            />
          )}
        </Inspector>
      </Split>
    </>
  );
}
