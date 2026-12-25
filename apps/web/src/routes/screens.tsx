import type { ReactElement } from "react";
import { ActivityScreen } from "../activity/activity-screen.tsx";
import { ForecastCashScreen } from "../forecast/cash-screen.tsx";
import { ForecastChargesScreen } from "../forecast/charges-screen.tsx";
import { ForecastFinancingScreen } from "../forecast/financing-screen.tsx";
import { ForecastInvestmentsScreen } from "../forecast/investments-screen.tsx";
import { ForecastSalesScreen } from "../forecast/sales-screen.tsx";
import { ForecastScenariosScreen } from "../forecast/scenarios-screen.tsx";
import { ForecastSummaryScreen } from "../forecast/summary-screen.tsx";
import { ForecastThreeYearsScreen } from "../forecast/three-years-screen.tsx";
import { ForecastYearScreen } from "../forecast/year-screen.tsx";
import { AppliancesScreen } from "../profitability/appliances-screen.tsx";
import { ChannelsScreen } from "../profitability/channels-screen.tsx";
import { VenueScreen } from "../profitability/venue-screen.tsx";
import { ArticlesScreen } from "../purchasing/articles-screen.tsx";
import { InvoiceScreen } from "../purchasing/invoice-screen.tsx";
import { InvoicesScreen } from "../purchasing/invoices-screen.tsx";
import { OfferComparisonScreen } from "../purchasing/offer-comparison-screen.tsx";
import { SupplierReportOfASupplierScreen } from "../purchasing/supplier-report-of-a-supplier-screen.tsx";
import { SupplierReportScreen } from "../purchasing/supplier-report-screen.tsx";
import { SuppliersScreen } from "../purchasing/suppliers-screen.tsx";
import { RecipePageScreen } from "../recipes/recipe-page-screen.tsx";
import { RecipesListScreen } from "../recipes/recipes-list-screen.tsx";
import { SettingsWindow } from "../settings/settings-window.tsx";
import { UpdateWindow } from "../updates/update-window.tsx";
import { Area } from "./areas.ts";
import { Path } from "./paths.ts";

/**
 * A screen of the application: its path, the area it belongs to if any, what it shows, and
 * whether it is bare: shown without the frame of the application, as a printed page, it then
 * renders its own single `main`. A screen that lays out its own content, a `Split` of its content
 * and its inspector, says so (`isSplit`): the frame then does not put it in a `Content`.
 */
export type ApplicationScreen = {
  readonly path: string;
  readonly area?: Area;
  readonly isBare?: boolean;
  readonly isSplit?: boolean;
  readonly element: ReactElement;
};

/**
 * The screens of the application, each shown in the frame of the application unless it is bare. A
 * screen is added here with its area, and the navigation shows the entry of that area from then
 * on: nothing else changes in the navigation.
 */
export const APPLICATION_SCREENS: readonly ApplicationScreen[] = [
  // The list, and the list under the sheet of a recipe from a photo: the same element.
  { path: Path.Home, area: Area.Recipes, element: <RecipesListScreen /> },
  { path: Path.RecipeFromAPhoto, area: Area.Recipes, element: <RecipesListScreen /> },
  // One screen at the path of each mode of a recipe: the same element, so that the switch keeps it.
  { path: Path.Recipe, area: Area.Recipes, isSplit: true, element: <RecipePageScreen /> },
  { path: Path.RecipeSheet, area: Area.Recipes, isSplit: true, element: <RecipePageScreen /> },
  { path: Path.RecipeLabel, area: Area.Recipes, isSplit: true, element: <RecipePageScreen /> },
  // One screen at the path of Articles and at that of an article, whose row it selects: the same
  // element, so that choosing a row keeps it.
  { path: Path.Purchasing, area: Area.Purchasing, isSplit: true, element: <ArticlesScreen /> },
  { path: Path.Article, area: Area.Purchasing, isSplit: true, element: <ArticlesScreen /> },
  // The offers of one article compared, its content and the inspector of the offer selected.
  {
    path: Path.OfferComparison,
    area: Area.Purchasing,
    isSplit: true,
    element: <OfferComparisonScreen />,
  },
  // Fournisseurs, and Fournisseurs with the supplier its address names selected.
  { path: Path.Suppliers, area: Area.Purchasing, isSplit: true, element: <SuppliersScreen /> },
  { path: Path.Supplier, area: Area.Purchasing, isSplit: true, element: <SuppliersScreen /> },
  // Factures, its content alone; the screen of one invoice is CPT-29.7's.
  { path: Path.Invoices, area: Area.Purchasing, element: <InvoicesScreen /> },
  // One invoice, its content and the inspector of its file or of the line selected (CPT-29.7).
  { path: Path.Invoice, area: Area.Purchasing, isSplit: true, element: <InvoiceScreen /> },
  // The supplier report and the page of one of its suppliers, each its content alone.
  { path: Path.SupplierReport, area: Area.Purchasing, element: <SupplierReportScreen /> },
  {
    path: Path.SupplierReportOfASupplier,
    area: Area.Purchasing,
    element: <SupplierReportOfASupplierScreen />,
  },
  // The entries of Rentabilité: Canaux, its content alone; Établissement and Appareils, each its
  // content and its inspector.
  { path: Path.Channels, area: Area.Profitability, element: <ChannelsScreen /> },
  { path: Path.Venue, area: Area.Profitability, isSplit: true, element: <VenueScreen /> },
  {
    path: Path.Appliances,
    area: Area.Profitability,
    isSplit: true,
    element: <AppliancesScreen />,
  },
  // The entries of Prévisionnel (CPT-27.10): Synthèse, its content and its inspector, or what the
  // forecast needs before it starts; each entry after L'année its toolbar until its screen.
  { path: Path.Forecast, area: Area.Forecast, isSplit: true, element: <ForecastSummaryScreen /> },
  // Ventes, its sales and the inspector of the one selected (CPT-27.11).
  {
    path: Path.ForecastSales,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastSalesScreen />,
  },
  // L'année, the first year month by month and its calendar (CPT-27.12).
  {
    path: Path.ForecastYear,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastYearScreen />,
  },
  // Charges, the charges and the staff and the inspector of the row selected (CPT-27.28).
  {
    path: Path.ForecastCharges,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastChargesScreen />,
  },
  // Investissements, the investments and the inspector of the one selected (CPT-27.13).
  {
    path: Path.ForecastInvestments,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastInvestmentsScreen />,
  },
  // Financement, what pays the start, the start, and the inspector of the row selected (CPT-27.13).
  {
    path: Path.ForecastFinancing,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastFinancingScreen />,
  },
  // Trésorerie, the account month by month and its lowest point said first (CPT-27.29).
  {
    path: Path.ForecastCash,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastCashScreen />,
  },
  // Sur 3 ans, what changes over the years and the figures year by year (CPT-27.29).
  {
    path: Path.ForecastThreeYears,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastThreeYearsScreen />,
  },
  // Scénarios, the base and its scenarios, each compared with it (CPT-27.14).
  {
    path: Path.ForecastScenarios,
    area: Area.Forecast,
    isSplit: true,
    element: <ForecastScenariosScreen />,
  },
  // Activité, its content, and the inspector of a request once one is selected (CPT-16.21).
  { path: Path.Activity, area: Area.Activity, isSplit: true, element: <ActivityScreen /> },
  // The window Réglages, a window of its own and no frame.
  { path: Path.Settings, isBare: true, element: <SettingsWindow /> },
  // The window of the notes of an update, a window of its own and no frame.
  { path: Path.UpdateNotes, isBare: true, element: <UpdateWindow /> },
];
