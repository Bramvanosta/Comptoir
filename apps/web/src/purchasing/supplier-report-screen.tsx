import {
  BadgeColour,
  ColumnAlign,
  Menu,
  NameCell,
  Section,
  SectionHeader,
  Table,
  TextCell,
  TriggerLook,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownSupplierReport, SupplierInTheReport, Toned } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";

/** The badge of a supplier, the truck of its type. */
const SUPPLIER_BADGE = { colour: BadgeColour.TypeFournisseur, icon: TruckIcon } as const;

/** A text of the core in its cell, muted when the core says nothing is there. */
const textOf = ({ shown, tone }: Toned): ReactNode => (
  <TextCell text={shown} isMuted={tone === "muted"} />
);

/** The days "Depuis" offers, the one the report is read since checked. */
function SincePopUp({
  report,
  onChoose,
}: {
  readonly report: ShownSupplierReport;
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
        isChecked: day === report.since,
      }))}
      onChoose={(day) => {
        if (day !== report.since) {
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

/** The report as the core answered it: what is bought from each supplier. */
function ReportShown({ report }: { readonly report: ShownSupplierReport }): ReactElement {
  return (
    <>
      <SuppliersBought meta={report.suppliersShown} suppliers={report.suppliers} />
    </>
  );
}

/**
 * Rapport, the third sub-entry of Achats (`Rapport-fournisseur`): what is bought from each
 * supplier since the day "Depuis" chooses. Every figure, day and sentence is the core's, read in one call,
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
        <SincePopUp report={report} onChoose={setSince} />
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
