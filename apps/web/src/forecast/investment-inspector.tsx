import { Field, FieldGrid, FieldGridColumns, PlusIcon, type RowBadge } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { InvestmentChangeGiven, InvestmentWritten, ShownInvestment } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { ChargesHeader, NoteSection, RefusalSaid, SourceField } from "./charge-inspector.tsx";
import { type ChargeRefusal, refusedOn, useChargeWrite } from "./charge-writes.ts";
import { badgeOfACategory } from "./investment-badge.ts";
import { FigureField, PopUpField } from "./sale-fields.tsx";
import { InspectorSection } from "./summary-parts.tsx";

/** The entry of the categories that opens a field for a new one: no name holds a line break. */
const NEW_CATEGORY = "\n";

/** A number of years or months as typed, whole, or `undefined` when it is not. */
export function wholeNumberOf(typed: string): number | undefined {
  const trimmed = typed.trim();
  return /^\d+$/u.test(trimmed) ? Number(trimmed) : undefined;
}

/** The categories the investments use, each once, in the order the core lists them. */
export function categoriesOf(rows: readonly { readonly category: string }[]): string[] {
  const categories: string[] = [];
  for (const { category } of rows) {
    if (!categories.includes(category)) {
      categories.push(category);
    }
  }
  return categories;
}

/**
 * "Catégorie", a pop-up of the categories used, each with its icon, then "Nouvelle catégorie",
 * which opens a field for the name of a new one: a category chosen is given at once, a new one
 * once its field is left with a name (gap G-27.13-2).
 */
export function CategoryField({
  category,
  categories,
  error,
  onChoose,
}: {
  readonly category: string;
  readonly categories: readonly string[];
  readonly error?: string;
  readonly onChoose: (category: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isNew, setIsNew] = useState(false);
  const [typed, setTyped] = useState("");
  const label = t("forecast.investments.category.label");
  return (
    <>
      <PopUpField
        label={label}
        shown={isNew ? t("forecast.investments.category.new") : category}
        icon={isNew ? PlusIcon : badgeOfACategory(category).icon}
        items={[
          ...categories.map((one) => ({
            value: one,
            label: one,
            icon: badgeOfACategory(one).icon,
          })),
          {
            value: NEW_CATEGORY,
            label: t("forecast.investments.category.new"),
            icon: PlusIcon,
            isSeparated: true,
          },
        ]}
        value={isNew ? NEW_CATEGORY : category}
        onChoose={(value) => {
          if (value === NEW_CATEGORY) {
            setIsNew(true);
            return;
          }
          setIsNew(false);
          if (value !== category) {
            onChoose(value);
          }
        }}
      />
      {isNew ? (
        <div className="forecast-charge-grid">
          <Field
            label={t("forecast.investments.category.name")}
            value={typed}
            maxLength={LONGEST_NAME}
            onValueChange={setTyped}
            onBlur={() => {
              if (typed.trim() !== "") {
                onChoose(typed);
              }
            }}
            {...(error === undefined ? {} : { error })}
          />
        </div>
      ) : error === undefined ? null : (
        <p className="forecast-sale-refusal forecast-charge-refusal" role="alert">
          {error}
        </p>
      )}
    </>
  );
}

/** A figure the core computed, under its label, to read: "Par an", "480 €", nothing for none. */
export function ReadFigure({
  label,
  value,
}: {
  readonly label: string;
  readonly value: string;
}): ReactElement {
  const id = useId();
  return (
    <div className="ui-field">
      <span className="ui-label" id={id}>
        {label}
      </span>
      <output className="forecast-read-figure" aria-labelledby={id}>
        {value}
      </output>
    </div>
  );
}

/** What a part of the inspector sends: a change of the investment, or a refusal of the screen. */
type Writes = {
  readonly refusal: ChargeRefusal | undefined;
  readonly change: (change: InvestmentChangeGiven) => void;
  readonly refuse: (refusal: ChargeRefusal) => void;
};

/** "Le montant": "Basse" and "Haute", then "Retenu" and "Source"; at a venue subject to VAT, "TVA". */
function AmountParts({
  investment,
  writes,
}: {
  readonly investment: ShownInvestment;
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change } = writes;
  const amount = (field: "low" | "kept" | "high", label: string): ReactElement => (
    <FigureField
      label={label}
      value={investment[field]}
      after="€"
      {...refusedOn(refusal, field)}
      onLeft={(typed) =>
        change(
          field === "low" ? { low: typed } : field === "kept" ? { kept: typed } : { high: typed },
        )
      }
    />
  );
  return (
    <InspectorSection title={t("forecast.charges.amount.title")} meta={null}>
      <FieldGrid columns={FieldGridColumns.Two}>
        {amount("low", t("forecast.charges.amount.low"))}
        {amount("high", t("forecast.charges.amount.high"))}
      </FieldGrid>
      <div className="forecast-charge-grid">
        <FieldGrid columns={FieldGridColumns.Two}>
          {amount("kept", t("forecast.charges.amount.kept"))}
          <SourceField
            source={investment.source}
            shown={investment.sourceShown}
            onChoose={(source) => change({ source })}
          />
        </FieldGrid>
      </div>
      {investment.vatRate === null ? null : (
        <div className="forecast-charge-grid">
          <FieldGrid columns={FieldGridColumns.Two}>
            <FigureField
              label={t("forecast.charges.vat")}
              value={investment.vatRate}
              after="%"
              {...refusedOn(refusal, "vatRate")}
              onLeft={(typed) => change({ vatRate: typed })}
            />
          </FieldGrid>
        </div>
      )}
      <RefusalSaid
        refusal={refusal}
        fields={["low", "kept", "high", "vatRate", "depreciationYears", "category", "note", "name"]}
      />
    </InspectorSection>
  );
}

/**
 * "Amortissement": "Sur", the years it is depreciated over, emptied for none; "Par an", what it
 * depreciates a year as the core computes it; and where it counts (`Previsionnel-investissements`).
 */
function DepreciationParts({
  investment,
  writes,
}: {
  readonly investment: ShownInvestment;
  readonly writes: Writes;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, change, refuse } = writes;
  return (
    <InspectorSection title={t("forecast.investments.depreciation.title")} meta={null}>
      <div className="forecast-duration-field">
        <FieldGrid columns={FieldGridColumns.Two}>
          <FigureField
            label={t("forecast.investments.depreciation.over")}
            value={
              investment.depreciationYears === null ? "" : String(investment.depreciationYears)
            }
            after={t("forecast.investments.depreciation.years")}
            {...refusedOn(refusal, "depreciationYears")}
            onLeft={(typed) => {
              if (typed.trim() === "") {
                change({ depreciationYears: null });
                return;
              }
              const years = wholeNumberOf(typed);
              if (years === undefined) {
                refuse({
                  field: "depreciationYears",
                  said: t("forecast.charges.refused.wholeNumber"),
                });
                return;
              }
              change({ depreciationYears: years });
            }}
          />
          <ReadFigure
            label={investment.perYear?.label ?? t("forecast.investments.depreciation.perYear")}
            value={investment.perYear?.value ?? ""}
          />
        </FieldGrid>
      </div>
      <p className="forecast-isec-text">{t("forecast.investments.depreciation.text")}</p>
    </InspectorSection>
  );
}

/**
 * The inspector of the investment selected (CPT-27.13, `Previsionnel-investissements`): its header
 * and its menu, "Le montant", "Amortissement", its category and its note. Every figure and
 * sentence is the core's; a field is written once it is left, its refusal said on it.
 */
export function InvestmentInspector({
  investment,
  badge,
  categories,
  menu,
  onAnswered,
}: {
  readonly investment: ShownInvestment;
  readonly badge: RowBadge;
  readonly categories: readonly string[];
  readonly menu: ReactNode;
  readonly onAnswered: (written: InvestmentWritten) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { refusal, write, refuse } = useChargeWrite(onAnswered);
  const writes: Writes = {
    refusal,
    change: (change) => void write(() => desktopApi.changeInvestment(investment.id, change)),
    refuse,
  };
  // What the core holds of the investment: its fields start again from it once it changes.
  const held = JSON.stringify(investment);
  return (
    <>
      <ChargesHeader
        badge={badge}
        title={investment.name}
        subtitle={investment.category}
        menu={menu}
      />
      <AmountParts key={`amount ${held}`} investment={investment} writes={writes} />
      <DepreciationParts key={`depreciation ${held}`} investment={investment} writes={writes} />
      <InspectorSection title={t("forecast.investments.category.label")} meta={null}>
        <CategoryField
          key={investment.category}
          category={investment.category}
          categories={categories}
          {...refusedOn(refusal, "category")}
          onChoose={(category) => writes.change({ category })}
        />
      </InspectorSection>
      <NoteSection
        key={investment.note ?? ""}
        note={investment.note}
        {...refusedOn(refusal, "note")}
        onLeft={(note) => writes.change({ note })}
      />
    </>
  );
}
