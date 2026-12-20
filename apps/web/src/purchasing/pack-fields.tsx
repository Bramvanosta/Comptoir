import { Field, FieldType, Select } from "@comptoir/ui";
import { type ReactElement, type ReactNode, type Ref, useId } from "react";
import { useTranslation } from "react-i18next";
import type { Unit } from "../api/bindings.ts";
import { LONGEST_PACK_NAME } from "../typed-lengths.ts";

/** The units of the pack of an offer, in the order of their pop-up. */
export const PACK_UNITS: readonly Unit[] = ["gram", "kilogram", "millilitre", "litre", "piece"];

export const isPackUnit = (value: string): value is Unit =>
  PACK_UNITS.some((unit) => unit === value);

export type PackFormatProps = {
  readonly size: string;
  readonly unit: Unit;
  readonly onSizeChange: (size: string) => void;
  readonly onUnitChange: (unit: Unit) => void;
  /** Whether a size must be typed: an offer always has one, the first offer of a new article only once chosen. */
  readonly isRequired?: boolean;
  /** Why the core refused the size, said under it. */
  readonly error?: string;
  /** The input of the size, which takes the focus once refused. */
  readonly sizeRef?: Ref<HTMLElement>;
  /** What follows the label: the mark of a format a reading proposed. */
  readonly labelAfter?: ReactNode;
};

/**
 * The format of the pack of an offer, wherever it is typed or edited (decisions.md, "The forms of
 * an offer and of the first variants, made clearer"): one label, "Format", over its size and its
 * unit side by side (`800` `g`), the unit named for assistive technology alone.
 */
export function PackFormat({
  size,
  unit,
  onSizeChange,
  onUnitChange,
  isRequired = true,
  error,
  sizeRef,
  labelAfter,
}: PackFormatProps): ReactElement {
  const { t } = useTranslation();
  const labelId = useId();
  return (
    // A fieldset holds a box of its own: the WebKit of Safari 11.1 lays out no grid on it.
    <fieldset className="pack-format-set" aria-labelledby={labelId}>
      <div className="pack-format">
        {labelAfter == null ? (
          <span id={labelId} className="ui-label">
            {t("purchasing.article.packSize")}
          </span>
        ) : (
          <span className="ui-label invoice-marked-label">
            <span id={labelId}>{t("purchasing.article.packSize")}</span>
            {labelAfter}
          </span>
        )}
        <div className="pack-format-fields">
          <Field
            label={t("purchasing.article.packSize")}
            isLabelHidden
            type={FieldType.Decimal}
            value={size}
            onValueChange={onSizeChange}
            required={isRequired}
            {...(sizeRef === undefined ? {} : { ref: sizeRef })}
            {...(error === undefined ? {} : { error })}
          />
          <Select
            label={t("purchasing.article.packUnit")}
            isLabelHidden
            options={PACK_UNITS.map((each) => ({
              value: each,
              label: t(`purchasing.article.unitShort.${each}`),
            }))}
            value={unit}
            onValueChange={(chosen) => isPackUnit(chosen) && onUnitChange(chosen)}
            required={isRequired}
          />
        </div>
      </div>
    </fieldset>
  );
}

export type PackNameFieldProps = {
  readonly value: string;
  readonly onValueChange: (name: string) => void;
  /** Why the core refused the name, said under it. */
  readonly error?: string;
  /** The input, which takes the focus once refused. */
  readonly inputRef?: Ref<HTMLElement>;
};

/**
 * "Contenant", the name of the pack of an offer, optional, examples of it in its field ("sachet,
 * plaque, carton") rather than in a hint under it.
 */
export function PackNameField({
  value,
  onValueChange,
  error,
  inputRef,
}: PackNameFieldProps): ReactElement {
  const { t } = useTranslation();
  return (
    <Field
      label={t("purchasing.article.packName")}
      value={value}
      onValueChange={onValueChange}
      placeholder={t("purchasing.article.packNamePlaceholder")}
      maxLength={LONGEST_PACK_NAME}
      {...(inputRef === undefined ? {} : { ref: inputRef })}
      {...(error === undefined ? {} : { error })}
    />
  );
}
