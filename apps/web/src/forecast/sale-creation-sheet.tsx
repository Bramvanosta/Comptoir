import {
  Button,
  ButtonType,
  ButtonVariant,
  CalendarIcon,
  Field,
  FieldGrid,
  FieldGridColumns,
  FieldType,
  type Icon,
  iconOf,
  Menu,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  StoreIcon,
  TriggerLook,
  UserIcon,
  useRadioGroup,
} from "@comptoir/ui";
import { type ReactElement, type RefObject, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  CalendarMonth,
  ForecastSaleWritten,
  SaleWayGiven,
  SaleWayKey,
  ShownChannel,
  TileOfARecipe,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import "../creation/creation.css";
import { useAskedListing } from "../listing/asked-listing.ts";
import { EVERY_PART } from "../profitability/station-preferences.tsx";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { type SaleRefusal, saleRefusalOf, useSaleWrite } from "./sale-writes.ts";

/** The four ways in the order the sheet draws their cards, two a line. */
const WAYS: readonly SaleWayKey[] = [
  "visitors_and_basket",
  "by_market",
  "gathering",
  "amount_over_the_year",
];

/** The icon of each way on its card (`Previsionnel-vente-nouvelle`). */
const ICON_OF_THE_WAY: Readonly<Record<SaleWayKey, Icon>> = {
  visitors_and_basket: UserIcon,
  by_market: StoreIcon,
  gathering: CalendarIcon,
  amount_over_the_year: iconOf("euro"),
};

/** The recipes of the station, none chosen, every part counted: those a formula may be. */
const EVERY_RECIPE = { search: "", toLookAt: false, categoryId: null } as const;

/** What the fields of the sheet hold, as typed, whatever the way chosen. */
type Typed = {
  readonly name: string;
  readonly channelId: string | undefined;
  readonly way: SaleWayKey;
  readonly winter: string;
  readonly summer: string;
  readonly markets: string;
  readonly placement: string;
  readonly formulaId: string | undefined;
  readonly price: string;
  readonly dates: string;
  readonly people: string;
  readonly amount: string;
  readonly shares: readonly string[];
};

/** A figure typed once for a month, given to each month open and 0 to a month closed. */
function eachOpenMonth(months: readonly CalendarMonth[], typed: string): string[] {
  return months.map(({ season }) => (season === null ? "0" : typed));
}

/**
 * The way as the core takes it, from the fields of the way chosen: a basket the inspector fills
 * ("Changer le panier"), a market product by product whose pieces it fills, a gathering without
 * hours or helper, an amount without hours, each of which CPT-27.27 or the inspector gives.
 */
function wayOf(typed: Typed, months: readonly CalendarMonth[]): SaleWayGiven {
  switch (typed.way) {
    case "visitors_and_basket":
      return {
        kind: typed.way,
        visitorsInWinter: typed.winter,
        visitorsInSummer: typed.summer,
        basket: [],
      };
    case "by_market":
      return {
        kind: typed.way,
        pieces: [],
        oneAmount: null,
        placement: typed.placement,
        markets: eachOpenMonth(months, typed.markets),
      };
    case "gathering":
      return {
        kind: typed.way,
        pricePerPerson: typed.price,
        peopleInWinter: typed.people,
        peopleInSummer: typed.people,
        formulaId: typed.formulaId ?? "",
        dates: eachOpenMonth(months, typed.dates),
        hoursPerDate: "0",
        helper: null,
      };
    case "amount_over_the_year":
      return {
        kind: typed.way,
        amount: typed.amount,
        shares: [...typed.shares],
        hoursPer100Euros: "0",
        lastYearShares: null,
      };
  }
}

/** The field of the sheet a refusal of the core names: the summer's people are the participants. */
const FIELD_OF: Readonly<Record<string, string>> = {
  peopleInSummer: "peopleInWinter",
};

/** The channels and the recipes the sheet chooses from. */
type Choices = {
  readonly channels: readonly ShownChannel[];
  readonly recipes: readonly TileOfARecipe[];
};

async function readTheChoices(): Promise<Choices> {
  const [{ channels }, tiles] = await Promise.all([
    desktopApi.listChannels(),
    desktopApi.listRecipes(EVERY_RECIPE, null, EVERY_PART),
  ]);
  return { channels, recipes: tiles.lines.flatMap(({ recipes }) => recipes) };
}

/** A pop-up under its label, as Prune A's `PopUpButton` in a field. */
function PopUpField({
  label,
  shown,
  items,
  value,
  onChoose,
}: {
  readonly label: string;
  readonly shown: string;
  readonly items: readonly { readonly value: string; readonly label: string }[];
  readonly value: string | undefined;
  readonly onChoose: (value: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="ui-field">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Menu
        trigger={{
          look: TriggerLook.PopUp,
          label: shown,
          name: t("forecast.sales.creation.chosen", { label, value: shown }),
        }}
        items={items.map((item) => ({ ...item, isChecked: item.value === value }))}
        onChoose={onChoose}
      />
    </div>
  );
}

/** The four ways as cards, two a line, the one chosen marked: a group of radios. */
function WayCards({
  way,
  onChoose,
}: {
  readonly way: SaleWayKey;
  readonly onChoose: (way: SaleWayKey) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { group, radioOf } = useRadioGroup({
    label: t("forecast.sales.creation.how"),
    values: WAYS,
    value: way,
    onValueChange: (chosen) => {
      const known = WAYS.find((key) => key === chosen);
      if (known !== undefined) {
        onChoose(known);
      }
    },
  });
  return (
    <div className="forecast-ways" {...group}>
      {WAYS.map((key) => {
        const WayIcon = ICON_OF_THE_WAY[key];
        return (
          <button key={key} className="forecast-way" {...radioOf(key)}>
            <WayIcon aria-hidden />
            <span className="forecast-way-text">
              <b>{t(`forecast.sales.creation.ways.${key}.title`)}</b>
              <small>{t(`forecast.sales.creation.ways.${key}.text`)}</small>
            </span>
          </button>
        );
      })}
    </div>
  );
}

/**
 * The form of the sheet, mounted as it opens so that it opens empty: the name, the channel, the
 * way and its fields, sent once as typed. A refusal is said on the field the core names, any other
 * under the form.
 */
function CreationForm({
  nameInput,
  months,
  onAdded,
  onCancel,
}: {
  readonly nameInput: RefObject<HTMLElement | null>;
  readonly months: readonly CalendarMonth[];
  readonly onAdded: (written: ForecastSaleWritten) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const choices = useAskedListing(readTheChoices, { atOnce: "" });
  const [typed, setTyped] = useState<Typed>({
    name: "",
    channelId: undefined,
    way: "visitors_and_basket",
    winter: "",
    summer: "",
    markets: "",
    placement: "",
    formulaId: undefined,
    price: "",
    dates: "",
    people: "",
    amount: "",
    shares: months.map(() => ""),
  });
  const [refusal, setRefusal] = useState<SaleRefusal | undefined>(undefined);
  const { isSending, send } = useSaleWrite();
  const channels = choices.listed?.channels ?? [];
  const recipes = choices.listed?.recipes ?? [];
  const channel = channels.find(({ id }) => id === typed.channelId) ?? channels[0];
  const formula = recipes.find(({ id }) => id === typed.formulaId) ?? recipes[0];
  const errorOf = (field: string): { error?: string } =>
    refusal?.field !== undefined && (FIELD_OF[refusal.field] ?? refusal.field) === field
      ? { error: refusal.said }
      : {};
  const typing =
    (field: keyof Typed) =>
    (value: string): void =>
      setTyped({ ...typed, [field]: value });
  const figure = (
    field: keyof Typed,
    label: string,
    refused: string,
    after?: string,
  ): ReactElement => (
    <Field
      label={label}
      type={FieldType.Decimal}
      isFigure
      value={String(typed[field] ?? "")}
      onValueChange={typing(field)}
      {...(after === undefined ? {} : { after })}
      {...errorOf(refused)}
    />
  );

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    if (channel === undefined) {
      return;
    }
    const added = await send(() =>
      desktopApi.addForecastSale({
        name: typed.name,
        channelId: channel.id,
        way: wayOf({ ...typed, formulaId: formula?.id }, months),
        source: "to_estimate",
        note: null,
        lastYear: null,
      }),
    );
    if (added === undefined) {
      return;
    }
    if ("data" in added) {
      onAdded(added.data);
      return;
    }
    const refused = saleRefusalOf(t, added);
    setRefusal(refused);
    if (refused.field === "name") {
      nameInput.current?.focus();
    }
  }

  return (
    <form noValidate onSubmit={submit}>
      <SheetPart>
        <div className="forecast-new-sale-names">
          <Field
            label={t("forecast.sales.creation.name")}
            value={typed.name}
            maxLength={LONGEST_NAME}
            onValueChange={typing("name")}
            required
            ref={nameInput}
            {...errorOf("name")}
          />
          <PopUpField
            label={t("forecast.sales.creation.channel")}
            shown={channel?.name ?? ""}
            items={channels.map(({ id, name }) => ({ value: id, label: name }))}
            value={channel?.id}
            onChoose={typing("channelId")}
          />
        </div>
      </SheetPart>
      <SheetPart label={t("forecast.sales.creation.how")} isDivided>
        <WayCards way={typed.way} onChoose={(way) => setTyped({ ...typed, way })} />
        <div className="forecast-way-fields" data-way={typed.way}>
          {typed.way === "visitors_and_basket" ? (
            <FieldGrid columns={FieldGridColumns.Two}>
              {figure("winter", t("forecast.sales.creation.winter"), "visitorsInWinter")}
              {figure("summer", t("forecast.sales.creation.summer"), "visitorsInSummer")}
            </FieldGrid>
          ) : null}
          {typed.way === "by_market" ? (
            <FieldGrid columns={FieldGridColumns.Two}>
              {figure("markets", t("forecast.sales.creation.markets"), "markets")}
              {figure("placement", t("forecast.sales.creation.placement"), "placement", "€")}
            </FieldGrid>
          ) : null}
          {typed.way === "gathering" ? (
            <div className="forecast-gathering-fields">
              <PopUpField
                label={t("forecast.sales.creation.formula")}
                shown={formula?.name ?? ""}
                items={recipes.map(({ id, name }) => ({ value: id, label: name }))}
                value={formula?.id}
                onChoose={typing("formulaId")}
              />
              {figure("price", t("forecast.sales.creation.price"), "pricePerPerson", "€")}
              {figure("dates", t("forecast.sales.creation.dates"), "dates")}
              {figure("people", t("forecast.sales.creation.people"), "peopleInWinter")}
            </div>
          ) : null}
          {typed.way === "amount_over_the_year" ? (
            <>
              <FieldGrid columns={FieldGridColumns.Two}>
                {figure("amount", t("forecast.sales.creation.amount"), "amount", "€")}
              </FieldGrid>
              <div className="forecast-months">
                {months.map((month, at) => (
                  <Field
                    key={month.month}
                    label={month.label}
                    type={FieldType.Decimal}
                    isFigure
                    value={typed.shares[at] ?? ""}
                    onValueChange={(share) =>
                      setTyped({
                        ...typed,
                        shares: typed.shares.map((was, which) => (which === at ? share : was)),
                      })
                    }
                  />
                ))}
              </div>
              {refusal?.field === "shares" ? (
                <p className="forecast-sale-refusal" role="alert">
                  {refusal.said}
                </p>
              ) : null}
            </>
          ) : null}
        </div>
      </SheetPart>
      {refusal === undefined || refusal.field !== undefined ? null : (
        <SheetPart>
          <p className="creation-form-refusal" role="alert">
            {refusal.said}
          </p>
        </SheetPart>
      )}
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

/**
 * "Ajouter une vente" (`Previsionnel-vente-nouvelle`): the sheet the last row of Ventes opens, its
 * name focused; added, it closes and its owner selects the sale the core answered. Every way starts
 * "À estimer", without a note.
 */
export function SaleCreationSheet({
  isOpen,
  months,
  onOpenChange,
  onAdded,
}: {
  readonly isOpen: boolean;
  readonly months: readonly CalendarMonth[];
  readonly onOpenChange: (isOpen: boolean) => void;
  readonly onAdded: (written: ForecastSaleWritten) => void;
}): ReactElement {
  const { t } = useTranslation();
  const nameInput = useRef<HTMLElement>(null);
  return (
    <Sheet
      title={t("forecast.sales.list.add")}
      text={t("forecast.sales.creation.text")}
      width={SheetWidth.Choices}
      open={isOpen}
      onOpenChange={onOpenChange}
      initialFocus={nameInput}
    >
      {isOpen ? (
        <CreationForm
          nameInput={nameInput}
          months={months}
          onAdded={(written) => {
            onOpenChange(false);
            onAdded(written);
          }}
          onCancel={() => onOpenChange(false)}
        />
      ) : null}
    </Sheet>
  );
}
