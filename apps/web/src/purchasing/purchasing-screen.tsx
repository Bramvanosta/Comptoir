import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { SuppliersTab } from "./suppliers-tab.tsx";
import "./purchasing.css";

/**
 * The screen of the suppliers (CPT-06.6), the second sub-entry of Achats, which the sidebar leads
 * to beside Articles: its title, how many suppliers there are, and the suppliers.
 */
export function SuppliersScreen(): ReactElement {
  const { t } = useTranslation();
  const [summary, setSummary] = useState("");
  usePurchasingInTheSidebar(PurchasingSubEntry.Suppliers, {
    isAsked: summary !== "",
    counted: summary,
  });
  return (
    <div className="purchasing">
      <ScreenToolbar
        title={t("purchasing.title")}
        {...(summary === "" ? {} : { subtitle: summary })}
      />
      <SuppliersTab onSummary={setSummary} />
    </div>
  );
}
