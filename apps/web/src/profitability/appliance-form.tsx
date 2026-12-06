import { Field, FieldType } from "@comptoir/ui";
import type { ReactElement, ReactNode, Ref } from "react";
import { useTranslation } from "react-i18next";
import { LONGEST_NAME } from "../typed-lengths.ts";
import type { ApplianceField, Refusal } from "./appliance-writes.ts";

/** An appliance as typed in its form: its name, its power and its utilisation. */
export type TypedAppliance = {
  readonly name: string;
  readonly power: string;
  readonly utilisation: string;
};

/** The fields of the form, for the focus of the one refused or asked. */
export type ApplianceFieldRefs = Readonly<Record<ApplianceField, Ref<HTMLElement>>>;

/** The refusal of a form as a whole, under its fields, said at once. */
export function FormRefusal({
  refusal,
}: {
  readonly refusal: string | undefined;
}): ReactElement | null {
  return refusal === undefined ? null : (
    <p className="appliance-refusal" role="alert">
      {refusal}
    </p>
  );
}

/**
 * The fields of an appliance on one line, as the last row of Appareils draws them (`Appareils`):
 * the name, then the power and the utilisation typed at the end of their fields, then the actions;
 * each refusal said under its field. The name's label is the form's own on a new appliance.
 */
export function ApplianceFields({
  typed,
  onTyped,
  refusal,
  refs,
  nameLabel,
  actions,
}: {
  readonly typed: TypedAppliance;
  readonly onTyped: (typed: TypedAppliance) => void;
  readonly refusal: Refusal<ApplianceField>;
  readonly refs: ApplianceFieldRefs;
  readonly nameLabel: string;
  readonly actions: ReactNode;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="appliance-fields">
      <Field
        label={nameLabel}
        placeholder={t("profitability.appliances.name")}
        value={typed.name}
        maxLength={LONGEST_NAME}
        onValueChange={(name) => onTyped({ ...typed, name })}
        ref={refs.name}
        {...(refusal.name === undefined ? {} : { error: refusal.name })}
      />
      <div className="appliance-figure">
        <Field
          label={t("profitability.appliances.power")}
          placeholder={t("profitability.appliances.powerPlaceholder")}
          type={FieldType.Decimal}
          value={typed.power}
          onValueChange={(power) => onTyped({ ...typed, power })}
          ref={refs.power}
          {...(refusal.power === undefined ? {} : { error: refusal.power })}
        />
      </div>
      <div className="appliance-figure">
        <Field
          label={t("profitability.appliances.utilisation")}
          type={FieldType.Decimal}
          value={typed.utilisation}
          onValueChange={(utilisation) => onTyped({ ...typed, utilisation })}
          ref={refs.utilisation}
          {...(refusal.utilisation === undefined ? {} : { error: refusal.utilisation })}
        />
      </div>
      <div className="appliance-actions">{actions}</div>
    </div>
  );
}
