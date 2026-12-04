import type { SidebarSubEntry } from "@comptoir/ui";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { PurchasingInTheSidebar } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { Area } from "../routes/areas.ts";
import { Path } from "../routes/paths.ts";
import { useSubEntriesInTheSidebar } from "../shell/sidebar-sub-entries.tsx";

/** The sub-entries of Achats, each the screen of a list. */
export const PurchasingSubEntry = { Articles: "articles", Suppliers: "suppliers" } as const;
export type PurchasingSubEntry = (typeof PurchasingSubEntry)[keyof typeof PurchasingSubEntry];

// What the core writes of a list that holds nothing (CPT-25.10): the sidebar then shows no count,
// as the empty screens of the mockup draw it.
const NONE = "0";

const countOf = (countShown: string) => (countShown === NONE ? {} : { count: countShown });

/** Articles and Fournisseurs, each with its count as the core writes it. */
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
  ];
}

/**
 * Gives the sidebar the sub-entries of Achats, Articles and Fournisseurs with their counts, the
 * screen's current, read once the screen shows and again when `readAgain` changes: after a write
 * that may change a count. None until the core answers.
 */
export function usePurchasingInTheSidebar(current: PurchasingSubEntry, readAgain: string): void {
  const { t } = useTranslation();
  const sidebar = useAskedListing(() => desktopApi.readSidebar(), { atOnce: readAgain });
  const purchasing = sidebar.listed?.purchasing;
  const articles = t("purchasing.tabs.articles");
  const suppliers = t("purchasing.tabs.suppliers");
  const given = useMemo(
    () =>
      purchasing === undefined
        ? undefined
        : {
            area: Area.Purchasing,
            subEntries: subEntriesOf(purchasing, { articles, suppliers }),
            current,
          },
    [purchasing, articles, suppliers, current],
  );
  useSubEntriesInTheSidebar(given);
}
