import {
  BadgeColour,
  ColumnAlign,
  FigureCell,
  hueOfIcon,
  iconOfKey,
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
  WheatIcon,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ChangedPriceShown,
  CheaperElsewhereShown,
  ShownSupplierReport,
  SupplierInTheReport,
  Tone,
  Toned,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";

/** The badge of a supplier, the truck of its type. */
const SUPPLIER_BADGE = { colour: BadgeColour.TypeFournisseur, icon: TruckIcon } as const;

/** The badge of an article of the report: its own icon in the hue the catalogue gives it. */
const badgeOf = (icon: string) => ({
  colour: hueOfIcon(icon, BadgeColour.TypeIngredient),
  icon: iconOfKey(icon, WheatIcon),
});

/** The tone of a figure, as the core gives it: a fall in the good tone. */
const RATE_TONE_OF: Readonly<Record<Tone, RateTone>> = {
  plain: RateTone.Plain,
  good: RateTone.Good,
  bad: RateTone.Bad,
  muted: RateTone.Plain,
};

/** A text of the core in its cell, muted when the core says nothing is there. */
const textOf = ({ shown, tone }: Toned): ReactNode => (
  <TextCell text={shown} isMuted={tone === "muted"} />
);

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

/** What is bought from each supplier, a row each, in the core's order. */
function SuppliersBought({
  meta,
  suppliers,
}: {
  readonly meta: string;
  readonly suppliers: readonly SupplierInTheReport[];
}): ReactElement {
  const { t } = useTranslation();
  const end = ColumnAlign.End;
  const title = t("purchasing.report.bought.title");
  return (
    <Section>
      <SectionHeader title={title} meta={meta} />
      <Table
        label={title}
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

/** The articles cheaper at another supplier than at their preferred offer. */
function CheaperElsewhere({
  meta,
  articles,
}: {
  readonly meta: string;
  readonly articles: readonly CheaperElsewhereShown[];
}): ReactElement {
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
          />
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

/** The report as the core answered it: its three sections, those the core answers empty left out. */
function ReportShown({ report }: { readonly report: ShownSupplierReport }): ReactElement {
  return (
    <>
      <SuppliersBought meta={report.suppliersShown} suppliers={report.suppliers} />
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
 * and so does a change of the database. The frame puts it in a `Content`.
 */
export function SupplierReportScreen(): ReactElement {
  const { t } = useTranslation();
  const [since, setSince] = useState<string | null>(null);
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
  return (
    <>
      <ScreenToolbar title={title} subtitle={report.subtitle}>
        <SincePopUp report={report} asked={since ?? report.since} onChoose={setSince} />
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
      <ReportShown report={report} />
    </>
  );
}
