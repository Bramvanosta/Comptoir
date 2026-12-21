import {
  Button,
  ButtonSize,
  ColumnAlign,
  FigureCell,
  List,
  ListRow,
  Menu,
  NameCell,
  OfferCell,
  PriceCell,
  Rate,
  RateTone,
  Section,
  SectionHeader,
  Table,
  TextCell,
  TriggerLook,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate, useSearchParams } from "react-router";
import type {
  ChangedPriceShown,
  CheaperElsewhereShown,
  ShownSupplierReport,
  SupplierInTheReport,
  Toned,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { EmptyList } from "../listing/empty-list.tsx";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ComparisonParameter, Path, ReportParameter } from "../routes/paths.ts";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { badgeOf, RATE_TONE_OF, SUPPLIER_BADGE, textOf } from "./supplier-report-cells.tsx";

/**
 * The recipes an article reaches, in a cell: the count alone, or with those under their target in
 * the bad tone, as a rate is said.
 */
const recipesOf = (recipes: Toned): ReactNode =>
  recipes.tone === "bad" ? <Rate tone={RateTone.Bad}>{recipes.shown}</Rate> : textOf(recipes);

/**
 * The days "Depuis" offers, the one asked checked: the day chosen last, or else the one the core
 * read the report since. A day is chosen against the day asked, not the last answer, which may be
 * that of an earlier day while the core reads the one chosen.
 */
function SincePopUp({
  report,
  asked,
  onChoose,
}: {
  readonly report: ShownSupplierReport;
  /** The day the report is asked since, as the wire writes it. */
  readonly asked: string;
  readonly onChoose: (day: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Menu
      trigger={{
        look: TriggerLook.PopUp,
        prefix: t("purchasing.report.since"),
        label: report.sinceShown,
        name: t("purchasing.report.sinceNamed", { day: report.sinceShown }),
      }}
      isAlignedOnTheStart
      items={report.choices.map(({ day, shown }) => ({
        value: day,
        label: shown,
        isChecked: day === asked,
      }))}
      onChoose={(day) => {
        if (day !== asked) {
          onChoose(day);
        }
      }}
    />
  );
}

/**
 * What is bought from each supplier, a row each, in the core's order: a row opens its supplier's
 * page, and the one opened last stays selected.
 */
function SuppliersBought({
  meta,
  suppliers,
  opened,
  onOpen,
}: {
  readonly meta: string;
  readonly suppliers: readonly SupplierInTheReport[];
  readonly opened: string | undefined;
  readonly onOpen: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  const title = t("purchasing.report.bought.title");
  return (
    <Section>
      <SectionHeader title={title} meta={meta} />
      <Table
        label={title}
        {...(opened === undefined ? {} : { selected: opened })}
        onOpen={onOpen}
        columns={[
          { label: t("purchasing.report.bought.supplier") },
          { label: t("purchasing.report.bought.preferredOffers"), align: end },
          { label: t("purchasing.report.bought.otherOffers"), align: end },
          { label: t("purchasing.report.bought.changedPrices"), align: end },
          { label: t("purchasing.report.bought.latestPrice"), align: end },
        ]}
        rows={suppliers.map((supplier) => ({
          id: supplier.id,
          cells: [
            <NameCell
              key="name"
              badge={SUPPLIER_BADGE}
              title={supplier.name}
              subtitle={supplier.noteShown}
            />,
            <TextCell key="preferred" text={supplier.preferredOffersShown} />,
            textOf(supplier.otherOffers),
            textOf(supplier.changedPrices),
            textOf(supplier.latestPrice),
          ],
        }))}
      />
    </Section>
  );
}

/**
 * The articles cheaper at another supplier than at their preferred offer, each with "Comparer les
 * offres", which opens the comparison of its offers, its cheapest offer selected (CPT-15.1).
 */
function CheaperElsewhere({
  meta,
  articles,
}: {
  readonly meta: string;
  readonly articles: readonly CheaperElsewhereShown[];
}): ReactElement {
  const navigate = useNavigate();
  const { t } = useTranslation();
  const title = t("purchasing.report.cheaperElsewhere");
  return (
    <Section>
      <SectionHeader title={title} meta={meta} />
      <List label={title}>
        {articles.map((article) => (
          <ListRow
            key={article.articleId}
            badge={badgeOf(article.icon)}
            title={article.name}
            subtitle={article.said}
          >
            <Button
              size={ButtonSize.Small}
              aria-label={t("purchasing.report.compareNamed", { name: article.name })}
              onClick={() => {
                const offer = new URLSearchParams({
                  [ComparisonParameter.Offer]: article.offerId,
                });
                void navigate(
                  `${generatePath(Path.OfferComparison, { id: article.articleId })}?${offer}`,
                );
              }}
            >
              {t("purchasing.report.compare")}
            </Button>
          </ListRow>
        ))}
      </List>
    </Section>
  );
}

/** The prices that changed since the day, the largest rise first, as the core orders them. */
function ChangedPrices({
  meta,
  prices,
}: {
  readonly meta: string;
  readonly prices: readonly ChangedPriceShown[];
}): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  const title = t("purchasing.report.changed.title");
  return (
    <Section>
      <SectionHeader title={title} meta={meta} />
      <Table
        label={title}
        columns={[
          { label: t("purchasing.report.changed.article") },
          { label: t("purchasing.report.changed.supplier") },
          { label: t("purchasing.report.changed.price"), align: end },
          { label: t("purchasing.report.changed.change"), align: end },
          { label: t("purchasing.report.changed.recipes"), align: end },
        ]}
        rows={prices.map((price) => ({
          id: price.offerId,
          cells: [
            <NameCell
              key="name"
              badge={badgeOf(price.icon)}
              title={price.name}
              subtitle={price.pack}
            />,
            <OfferCell key="supplier" offer={price.supplierName} />,
            <PriceCell
              key="price"
              price={price.price}
              {...(price.per === null ? {} : { per: price.per })}
              since={price.before}
            />,
            <FigureCell
              key="change"
              figure={price.change.shown}
              tone={RATE_TONE_OF[price.change.tone]}
            />,
            recipesOf(price.recipes),
          ],
        }))}
      />
    </Section>
  );
}

/**
 * The report as the core answered it: its three sections, those the core answers empty left out;
 * at a station without a supplier, whatever the search, which keeps articles and not suppliers, the
 * empty state, whose "Voir les fournisseurs" opens Fournisseurs (acceptance of 0.3.0-rc.2, CPT-29).
 */
function ReportShown({
  report,
  opened,
  onOpen,
}: {
  readonly report: ShownSupplierReport;
  readonly opened: string | undefined;
  readonly onOpen: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  if (report.suppliers.length === 0) {
    return (
      <EmptyList
        marks={[SUPPLIER_BADGE]}
        title={t("purchasing.report.empty.title")}
        text={t("purchasing.report.empty.text")}
        action={{
          label: t("purchasing.report.empty.suppliers"),
          icon: TruckIcon,
          onAct: () => void navigate(Path.Suppliers),
        }}
      />
    );
  }
  return (
    <>
      <SuppliersBought
        meta={report.suppliersShown}
        suppliers={report.suppliers}
        opened={opened}
        onOpen={onOpen}
      />
      {report.cheaperElsewhere.length === 0 ? null : (
        <CheaperElsewhere meta={report.cheaperElsewhereShown} articles={report.cheaperElsewhere} />
      )}
      {report.changedPrices.length === 0 ? null : (
        <ChangedPrices meta={report.changedPricesShown} prices={report.changedPrices} />
      )}
    </>
  );
}

/**
 * Rapport, the third sub-entry of Achats (`Rapport-fournisseur`): what is bought from each
 * supplier, the articles cheaper elsewhere and the prices changed since the day "Depuis" chooses,
 * the articles kept by the search. Every figure, day and sentence is the core's, read in one call,
 * `read_supplier_report`; the day chosen reads it again at once, the search once the typing rests,
 * and so does a change of the database. A row of the suppliers opens its supplier's page on the
 * day the report is read (CPT-15.12); the address keeps the day chosen and the supplier opened, so
 * back finds the report on the same day, that supplier's row selected. The frame puts it in a
 * `Content`.
 */
export function SupplierReportScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [parameters, setParameters] = useSearchParams();
  const since = parameters.get(ReportParameter.Since);
  const opened = parameters.get(ReportParameter.Supplier) ?? undefined;
  const [search, setSearch] = useState("");
  const asked = useAskedListing(() => desktopApi.readSupplierReport(since, search), {
    atOnce: since ?? "",
    resting: search.trim(),
  });
  const report = asked.listed;
  usePurchasingInTheSidebar(PurchasingSubEntry.Report, {
    isAsked: report !== undefined || asked.hasFailed,
    counted: "",
  });
  const title = t("purchasing.report.title");
  if (report === undefined) {
    return (
      <>
        <ScreenToolbar title={title} />
        {asked.hasFailed ? (
          <ListingFailure message={t("purchasing.report.loadFailed")} onRetry={asked.readAgain} />
        ) : null}
      </>
    );
  }
  /** Keeps a parameter of the report in its address, in place of the entry of the history. */
  const keep = (parameter: ReportParameter, value: string): void =>
    setParameters(
      (before) => {
        before.set(parameter, value);
        return before;
      },
      { replace: true },
    );
  return (
    <>
      <ScreenToolbar title={title} subtitle={report.subtitle}>
        <SincePopUp
          report={report}
          asked={since ?? report.since}
          onChoose={(day) => keep(ReportParameter.Since, day)}
        />
        <ScreenSearchField
          label={t("purchasing.report.search")}
          value={search}
          onValueChange={setSearch}
          shortcut="⌘F"
        />
      </ScreenToolbar>
      {asked.hasFailed ? (
        <ListingFailure message={t("purchasing.report.loadFailed")} onRetry={asked.readAgain} />
      ) : null}
      <ReportShown
        report={report}
        opened={opened}
        onOpen={(id) => {
          keep(ReportParameter.Supplier, id);
          const day = new URLSearchParams({ [ReportParameter.Since]: report.since });
          void navigate(`${generatePath(Path.SupplierReportOfASupplier, { id })}?${day}`);
        }}
      />
    </>
  );
}
