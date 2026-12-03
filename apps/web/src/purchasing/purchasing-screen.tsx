import { TabList, TabPanel, Tabs } from "@comptoir/ui";
import { type ReactElement, useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { useMatch, useNavigate } from "react-router";
import { Path } from "../routes/paths.ts";
import { ArticlesTab } from "./articles-tab.tsx";
import { SuppliersTab } from "./suppliers-tab.tsx";
import "./purchasing.css";

/** The tabs of Purchasing, each at a path of its own. */
const PurchasingTab = { Articles: "articles", Suppliers: "suppliers" } as const;
type PurchasingTab = (typeof PurchasingTab)[keyof typeof PurchasingTab];

const PATH_OF: Readonly<Record<PurchasingTab, Path>> = {
  [PurchasingTab.Articles]: Path.Purchasing,
  [PurchasingTab.Suppliers]: Path.Suppliers,
};

const isTab = (value: string): value is PurchasingTab =>
  Object.values(PurchasingTab).some((tab) => tab === value);

/** What the head says under the title: how many objects the tab shown lists, once it knows. */
type Summary = { readonly tab: PurchasingTab; readonly text: string };

/**
 * The screen of Purchasing (CPT-06.5, CPT-06.6): its title, what its tab lists, and its tabs,
 * Articles and Fournisseurs, then the panel of the tab chosen. Each tab is a path, so a tab opens
 * by its address and the back button comes back to the other; the screen is the same element at
 * both paths, so choosing a tab keeps the focus on it.
 */
export function PurchasingScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const tab = useMatch(Path.Suppliers) === null ? PurchasingTab.Articles : PurchasingTab.Suppliers;
  const [summary, setSummary] = useState<Summary | undefined>(undefined);
  const onArticlesSummary = useCallback(
    (text: string) => setSummary({ tab: PurchasingTab.Articles, text }),
    [],
  );
  const onSuppliersSummary = useCallback(
    (text: string) => setSummary({ tab: PurchasingTab.Suppliers, text }),
    [],
  );

  return (
    <Tabs
      value={tab}
      onValueChange={(chosen) => {
        if (isTab(chosen) && chosen !== tab) {
          navigate(PATH_OF[chosen]);
        }
      }}
    >
      <div className="purchasing">
        <div className="purchasing-head">
          <div>
            <h1>{t("purchasing.title")}</h1>
            {summary?.tab === tab && summary.text !== "" ? (
              <p className="purchasing-summary">{summary.text}</p>
            ) : null}
          </div>
          <TabList
            label={t("purchasing.title")}
            tabs={[
              { value: PurchasingTab.Articles, label: t("purchasing.tabs.articles") },
              { value: PurchasingTab.Suppliers, label: t("purchasing.tabs.suppliers") },
            ]}
          />
        </div>
        <TabPanel value={PurchasingTab.Articles}>
          <ArticlesTab onSummary={onArticlesSummary} />
        </TabPanel>
        <TabPanel value={PurchasingTab.Suppliers}>
          <SuppliersTab onSummary={onSuppliersSummary} />
        </TabPanel>
      </div>
    </Tabs>
  );
}
