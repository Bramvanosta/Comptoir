import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import type { InvestmentWritten } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { refusedOn, useChargeWrite } from "./charge-writes.ts";
import { CategoryField } from "./investment-inspector.tsx";

/**
 * The form of "Ajouter un investissement", mounted as the sheet opens: its name and its category,
 * that of the investment selected at first; sent once as typed, the investment then filled in from
 * the inspector, at 0 € to estimate and not depreciated (gap G-27.13-3).
 */
function AdditionForm({
  categories,
  category: proposed,
  onAdded,
  onCancel,
}: {
  readonly categories: readonly string[];
  readonly category: string;
  readonly onAdded: (added: InvestmentWritten) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [name, setName] = useState("");
  const [category, setCategory] = useState(proposed);
  const { isSending, refusal, write } = useChargeWrite(onAdded);

  function submit(event: SubmitEvent<HTMLFormElement>): void {
    event.preventDefault();
    void write(() =>
      desktopApi.addInvestment({
        name,
        category,
        low: "0",
        kept: "0",
        high: "0",
        source: "to_estimate",
        note: null,
        depreciationYears: null,
        vatRate: null,
      }),
    );
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <Field
          label={t("forecast.charges.menu.name")}
          value={name}
          maxLength={LONGEST_NAME}
          onValueChange={setName}
          required
          {...(refusal === undefined || refusal.field === "category"
            ? {}
            : { error: refusal.said })}
        />
        <CategoryField
          category={category}
          categories={
            category === "" || categories.includes(category)
              ? categories
              : [...categories, category]
          }
          {...refusedOn(refusal, "category")}
          onChoose={setCategory}
        />
      </SheetPart>
      <SheetActions>
        <Button onClick={onCancel}>{t("forecast.sales.creation.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("forecast.sales.creation.adding") : undefined}
        >
          {t("forecast.sales.creation.add")}
        </Button>
      </SheetActions>
    </form>
  );
}

/** The sheet "Ajouter un investissement", which no mockup draws (gap G-27.13-3). */
export function InvestmentAdditionSheet({
  isOpen,
  categories,
  category,
  onOpenChange,
  onAdded,
}: {
  readonly isOpen: boolean;
  readonly categories: readonly string[];
  /** The category proposed: that of the investment selected. */
  readonly category: string;
  readonly onOpenChange: (open: boolean) => void;
  readonly onAdded: (added: InvestmentWritten) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <Sheet
      title={t("forecast.investments.add")}
      text={t("forecast.investments.addText")}
      width={SheetWidth.Confirmation}
      open={isOpen}
      onOpenChange={onOpenChange}
    >
      {isOpen ? (
        <AdditionForm
          categories={categories}
          category={category}
          onAdded={onAdded}
          onCancel={() => onOpenChange(false)}
        />
      ) : null}
    </Sheet>
  );
}
