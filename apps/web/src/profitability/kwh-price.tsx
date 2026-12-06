import {
  Button,
  ButtonType,
  ButtonVariant,
  Callout,
  CalloutTone,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  Figure,
  SectionHeader,
  Text,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import { type ReactElement, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { AppliancesOnTheirPage } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { FormRefusal } from "./appliance-form.tsx";
import {
  firstRefused,
  KWH_PRICE_FIELDS,
  type KwhPriceField,
  kwhPriceRefusalOf,
  type Refusal,
  useWrite,
} from "./appliance-writes.ts";

/**
 * "Prix du kWh" in the inspector of Appareils (`Appareils`): the price of today and the days it
 * holds, or what is missing said; then "À partir du", today at the venue as the core writes it,
 * "Nouveau prix" and "Enregistrer". Sent as typed; a refusal is said on its field, which takes the
 * focus; once the core has the price, the price is emptied and the screen read again.
 */
function KwhPrice({
  page,
  onSaved,
}: {
  readonly page: AppliancesOnTheirPage;
  readonly onSaved: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const [date, setDate] = useState(page.dayShown);
  const [amount, setAmount] = useState("");
  const [refusal, setRefusal] = useState<Refusal<KwhPriceField>>({});
  const { isSending, send } = useWrite();
  const dateField = useRef<HTMLElement>(null);
  const amountField = useRef<HTMLElement>(null);
  const price = page.kwhPrice;

  async function save(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const done = await send(() => desktopApi.setKwhPrice({ date, amount }));
    if (done === undefined) {
      return;
    }
    if ("data" in done) {
      setAmount("");
      setRefusal({});
      onSaved();
      return;
    }
    const refused = kwhPriceRefusalOf(t, done);
    setRefusal(refused);
    const field = firstRefused(refused, KWH_PRICE_FIELDS);
    (field === "date" ? dateField : amountField).current?.focus();
  }

  return (
    <section className="appliances-inspector-section">
      <SectionHeader
        title={t("profitability.appliances.kwhPrice")}
        {...(price === null ? {} : { meta: price.held })}
      />
      {price === null ? (
        <p className="appliances-inspector-text">{t("profitability.appliances.kwhMissing")}</p>
      ) : (
        <Figure value={price.amount} unit={t("profitability.appliances.kwhUnit")} />
      )}
      <form
        className="kwh-price-form"
        noValidate
        onSubmit={save}
        aria-label={t("profitability.appliances.newPrice")}
      >
        <FieldGrid columns={FieldGridColumns.Two}>
          <Field
            label={t("profitability.appliances.from")}
            value={date}
            onValueChange={setDate}
            ref={dateField}
            {...(refusal.date === undefined ? {} : { error: refusal.date })}
          />
          <div className="appliance-figure">
            <Field
              label={t("profitability.appliances.newPrice")}
              placeholder={t("profitability.appliances.pricePlaceholder")}
              type={FieldType.Decimal}
              value={amount}
              onValueChange={setAmount}
              ref={amountField}
              {...(refusal.amount === undefined ? {} : { error: refusal.amount })}
            />
          </div>
        </FieldGrid>
        <FormRefusal refusal={refusal.form} />
        <div className="kwh-price-actions">
          <Button
            type={ButtonType.Submit}
            variant={ButtonVariant.Primary}
            busy={isSending ? t("profitability.appliances.saving") : undefined}
          >
            {t("profitability.appliances.save")}
          </Button>
        </div>
      </form>
    </section>
  );
}

/**
 * "Comment se compte l'énergie d'une étape" (`Appareils`): the product, the computation of the
 * step of the venue whose energy is highest as the core writes it, when there is one, and what
 * the utilisation is.
 */
function HowTheEnergyIsCounted({
  exampleStep,
}: {
  readonly exampleStep: string | null;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <section className="appliances-inspector-section">
      <SectionHeader title={t("profitability.appliances.howCounted")} />
      <Text>{t("profitability.appliances.formula")}</Text>
      {exampleStep === null ? null : (
        <div className="appliances-example">
          <Callout tone={CalloutTone.Info} isCompact>
            <p>{exampleStep}</p>
          </Callout>
        </div>
      )}
      <Text tone={TextTone.Muted} size={TextSize.Small}>
        {t("profitability.appliances.utilisationSaid")}
      </Text>
    </section>
  );
}

/** The inspector of Appareils: the price of the kWh, then how the energy of a step is counted. */
export function AppliancesInspector({
  page,
  onSaved,
}: {
  readonly page: AppliancesOnTheirPage;
  readonly onSaved: () => void;
}): ReactElement {
  return (
    <div className="appliances-inspector">
      <KwhPrice page={page} onSaved={onSaved} />
      <HowTheEnergyIsCounted exampleStep={page.exampleStep} />
    </div>
  );
}
