import { FieldGrid, FieldGridColumns, iconOfKey, LayersIcon } from "@comptoir/ui";
import type { ReactElement } from "react";
import { useTranslation } from "react-i18next";
import type {
  CalendarMonth,
  GatheringShown,
  ShownForecastSale,
  TileOfARecipe,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { EVERY_PART } from "../profitability/station-preferences.tsx";
import {
  type Answered,
  errorOn,
  FigureField,
  MonthsFields,
  PopUpField,
  useSaleChange,
} from "./sale-fields.tsx";
import { gatheringGiven } from "./sale-writes.ts";
import { InspectorSection } from "./summary-parts.tsx";

/** The longest name the core takes, that of a helper named after its sale. */
const LONGEST_HELPER_NAME = 120;

/** The recipes of the station, none chosen, every part counted: those a formula may be. */
const EVERY_RECIPE = { search: "", toLookAt: false, categoryId: null } as const;

/** The recipes of the station, in the order of their list. */
async function readTheRecipes(): Promise<readonly TileOfARecipe[]> {
  const tiles = await desktopApi.listRecipes(EVERY_RECIPE, null, EVERY_PART);
  return tiles.lines.flatMap(({ recipes }) => recipes);
}

/**
 * The gathering (`Previsionnel-ventes-rdv`): "Chaque date", its price a person, its people of each
 * season, its formula among the recipes of the station with what the core says of it, and its
 * hours a date; "Les dates", those of each month; "L'extra", what its helper costs a date and what
 * the core says of it. A helper is added by a cost typed, and taken away by its cost emptied.
 */
export function GatheringParts({
  sale,
  way,
  months,
  onAnswered,
}: {
  readonly sale: ShownForecastSale;
  readonly way: GatheringShown;
  readonly months: readonly CalendarMonth[];
  readonly onAnswered: Answered;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = useSaleChange(sale, onAnswered);
  const recipes = useAskedListing(readTheRecipes, { atOnce: "" });
  const given = gatheringGiven(way);
  const formula = (recipes.listed ?? []).find(({ id }) => id === way.formulaId);
  const formulaShown = way.formulaName ?? t("forecast.sales.gathering.formula");
  return (
    <>
      <InspectorSection
        title={t("forecast.sales.gathering.title")}
        meta={t("forecast.sales.gathering.meta")}
      >
        <FieldGrid columns={FieldGridColumns.Three}>
          <FigureField
            label={t("forecast.sales.gathering.price")}
            value={way.pricePerPerson}
            after="€"
            {...errorOn(refusal, "pricePerPerson")}
            onLeft={(typed) => void change({ way: { ...given, pricePerPerson: typed } })}
          />
          <FigureField
            label={t("forecast.sales.gathering.winter")}
            value={way.peopleInWinter}
            {...errorOn(refusal, "peopleInWinter")}
            onLeft={(typed) => void change({ way: { ...given, peopleInWinter: typed } })}
          />
          <FigureField
            label={t("forecast.sales.gathering.summer")}
            value={way.peopleInSummer}
            {...errorOn(refusal, "peopleInSummer")}
            onLeft={(typed) => void change({ way: { ...given, peopleInSummer: typed } })}
          />
        </FieldGrid>
        <div className="forecast-gathering-formula">
          <FieldGrid columns={FieldGridColumns.Two}>
            <PopUpField
              label={t("forecast.sales.gathering.formula")}
              shown={formulaShown}
              icon={formula === undefined ? LayersIcon : iconOfKey(formula.icon, LayersIcon)}
              isWarned={way.formulaName === null}
              items={(recipes.listed ?? []).map(({ id, name }) => ({ value: id, label: name }))}
              value={way.formulaId}
              onChoose={(formulaId) => {
                if (formulaId !== way.formulaId) {
                  void change({ way: { ...given, formulaId } });
                }
              }}
            />
            <FigureField
              label={t("forecast.sales.gathering.hours")}
              value={way.hoursPerDate}
              after="h"
              {...errorOn(refusal, "hoursPerDate")}
              onLeft={(typed) => void change({ way: { ...given, hoursPerDate: typed } })}
            />
          </FieldGrid>
          {refusal?.field === "formulaId" ? (
            <p className="forecast-sale-refusal" role="alert">
              {refusal.said}
            </p>
          ) : (
            <p className="forecast-isec-text">{way.formulaSaid}</p>
          )}
        </div>
      </InspectorSection>
      <InspectorSection
        title={t("forecast.sales.gathering.dates")}
        meta={t("forecast.sales.gathering.perMonth")}
      >
        <MonthsFields
          months={months}
          values={way.dates}
          onLeft={(dates) => void change({ way: { ...given, dates } })}
        />
        {refusal?.field === "dates" ? (
          <p className="forecast-sale-refusal" role="alert">
            {refusal.said}
          </p>
        ) : null}
      </InspectorSection>
      <InspectorSection
        title={t("forecast.sales.gathering.helper")}
        meta={t("forecast.sales.gathering.eachDate")}
      >
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            label={t("forecast.sales.gathering.costPerDate")}
            value={way.helper?.costPerDate ?? ""}
            after="€"
            {...errorOn(refusal, "helper")}
            onLeft={(typed) =>
              void change({
                way: {
                  ...given,
                  helper:
                    typed.trim() === ""
                      ? null
                      : {
                          name:
                            way.helper?.name ??
                            t("forecast.sales.gathering.helperNamed", { sale: sale.name }).slice(
                              0,
                              LONGEST_HELPER_NAME,
                            ),
                          description: way.helper?.description ?? null,
                          costPerDate: typed,
                        },
                },
              })
            }
          />
        </FieldGrid>
        <p className="forecast-isec-text">{way.helperSaid}</p>
      </InspectorSection>
    </>
  );
}
