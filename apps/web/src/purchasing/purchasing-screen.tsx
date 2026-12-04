import { TabList, TabPanel, Tabs } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { useNavigate } from "react-router";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ArticlesTab } from "./articles-tab.tsx";
import "./purchasing.css";

/** The tabs of Purchasing, each at a path of its own. */
const PurchasingTab = { Articles: "articles", Suppliers: "suppliers" } as const;

/**
 * The screen of Purchasing on its articles (CPT-06.5): its title, how many articles it lists, and
 * its tabs, Articles and Fournisseurs, then the articles. Fournisseurs is a screen of its own on
 * Prune A (CPT-25.22), which its tab leads to; the tabs leave for the sub-entries of the sidebar
 * with the articles' own screen (CPT-25.20).
 */
export function PurchasingScreen(): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const [summary, setSummary] = useState("");

  return (
    <Tabs
      value={PurchasingTab.Articles}
      onValueChange={(chosen) => {
        if (chosen === PurchasingTab.Suppliers) {
          navigate(Path.Suppliers);
        }
      }}
    >
      <div className="purchasing">
        <ScreenToolbar
          title={t("purchasing.title")}
          subtitle={summary === "" ? undefined : summary}
        >
          <TabList
            label={t("purchasing.title")}
            tabs={[
              { value: PurchasingTab.Articles, label: t("purchasing.tabs.articles") },
              { value: PurchasingTab.Suppliers, label: t("purchasing.tabs.suppliers") },
            ]}
          />
        </ScreenToolbar>
        <TabPanel value={PurchasingTab.Articles}>
          <ArticlesTab onSummary={setSummary} />
        </TabPanel>
      </div>
    </Tabs>
  );
}
