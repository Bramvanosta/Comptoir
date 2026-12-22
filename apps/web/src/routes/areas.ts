/**
 * The areas of the application, each a moment of work with its entry in the navigation (Q-402):
 * a screen belongs to one area at most, and the entry of an area shows once a screen of it exists
 * (Q-705).
 */
export const Area = {
  Recipes: "recipes",
  Purchasing: "purchasing",
  Profitability: "profitability",
  Forecast: "forecast",
  Activity: "activity",
} as const;
export type Area = (typeof Area)[keyof typeof Area];
