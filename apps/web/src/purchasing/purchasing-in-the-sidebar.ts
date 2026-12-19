import type { SidebarSubEntry } from "@comptoir/ui";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { PurchasingInTheSidebar } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";

/** The sub-entries of Achats: its four screens. */
export const PurchasingSubEntry = {
  Articles: "articles",
  Suppliers: "suppliers",
  Invoices: "invoices",
  Report: "report",
} as const;
export type PurchasingSubEntry = (typeof PurchasingSubEntry)[keyof typeof PurchasingSubEntry];

// What the core writes of a count of nothing: the sidebar then shows none, as Prune A draws a
// station without data.
const NONE = "0";

/** A count as the sidebar shows it: none for nothing. */
const countOf = (shown: string) => (shown === NONE ? {} : { count: shown });

/**
 * The sub-entries of Achats, Articles, Fournisseurs and Factures, with their counts as the core
 * writes them, Factures counting the invoices to read or to review (G-29.6-1), then Rapport,
 * without a count.
 */
function subEntriesOf(
  purchasing: PurchasingInTheSidebar,
  labels: Readonly<Record<PurchasingSubEntry, string>>,
): readonly SidebarSubEntry[] {
  return [
    {
      id: PurchasingSubEntry.Articles,
      label: labels.articles,
      href: Path.Purchasing,
      ...countOf(purchasing.articlesShown),
    },
    {
      id: PurchasingSubEntry.Suppliers,
      label: labels.suppliers,
      href: Path.Suppliers,
      ...countOf(purchasing.suppliersShown),
    },
    {
      id: PurchasingSubEntry.Invoices,
      label: labels.invoices,
      href: Path.Invoices,
      ...countOf(purchasing.invoicesShown),
    },
    { id: PurchasingSubEntry.Report, label: labels.report, href: Path.SupplierReport },
  ];
}

/**
 * Gives the sidebar the sub-entries of Achats as the core counts them, the screen shown current:
 * read once `isAsked`, once its screen answered, and again when `counted` changes, what the
 * screen knows of the counts.
 */
export function usePurchasingInTheSidebar(
  current: PurchasingSubEntry,
  { isAsked, counted }: { readonly isAsked: boolean; readonly counted: string },
): void {
  const { t } = useTranslation();
  const articles = t("purchasing.tabs.articles");
  const suppliers = t("purchasing.tabs.suppliers");
  const invoices = t("purchasing.tabs.invoices");
  const report = t("purchasing.tabs.report");
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), {
    skip: !isAsked,
    atOnce: counted,
  });
  const purchasing = sidebar.listed?.purchasing;
  const given = useMemo(
    () =>
      purchasing === undefined
        ? undefined
        : {
            area: Area.Purchasing,
            subEntries: subEntriesOf(purchasing, { articles, suppliers, invoices, report }),
            current,
          },
    [purchasing, articles, suppliers, invoices, report, current],
  );
  useSubEntriesInTheSidebar(given);
}
