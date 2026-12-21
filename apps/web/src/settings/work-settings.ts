import type { TFunction } from "i18next";
import type { HeldStanding, ShownKwhPrice, ShownWorkSettings } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";

/** The fields of a value of a setting, named as the core names them in a refusal. */
export const VALUE_FIELDS = ["amount", "hoursPerWeek", "weeksPerYear"] as const;
export type ValueField = (typeof VALUE_FIELDS)[number];

/** A value as typed in its fields: the rate or the price, or the hours per week and the weeks. */
export type TypedValue = Partial<Record<ValueField, string>>;

/** A value of the history of a setting, as its line and its fields show it. */
export type SettingValue = {
  readonly id: string;
  /** Its line: `20,00 € de l'heure`, `30 h par semaine, 46 semaines par an`, `0,25 € le kWh`. */
  readonly label: string;
  /** The days it holds: `depuis le 1er nov. 2026`, `du 1er sept. au 31 oct.`. */
  readonly held: string;
  readonly standing: HeldStanding;
  /** Its value as its fields hold it, to be corrected. */
  readonly typed: TypedValue;
};

/** The texts of an amount refused: left empty, written with an ambiguous point, or not taken. */
type AmountRefusals = {
  readonly missing: "settings.venue.sheet.amountMissing" | "settings.venue.sheet.kwhPriceMissing";
  readonly ambiguous:
    | "settings.venue.sheet.amountAmbiguous"
    | "settings.venue.sheet.kwhPriceAmbiguous";
  readonly refused: "settings.venue.sheet.amountRefused" | "settings.venue.sheet.kwhPriceRefused";
};

/**
 * A setting of the venue changed from a date (`Rentabilite-taux-date`, `Reglages-etablissement`):
 * its fields, its texts, its history as the core wrote it, and its writes, each answering what
 * `Read` the core reads again: the work settings, or the price of the kWh.
 */
export type WorkSettingOf<Read> = {
  readonly fields: readonly ValueField[];
  readonly title:
    | "settings.venue.sheet.rateTitle"
    | "settings.venue.sheet.hoursTitle"
    | "settings.venue.sheet.kwhTitle";
  readonly text:
    | "settings.venue.sheet.rateText"
    | "settings.venue.sheet.hoursText"
    | "settings.venue.sheet.kwhText";
  readonly labelOf: (
    field: ValueField,
  ) =>
    | "settings.venue.sheet.amount"
    | "settings.venue.sheet.kwhPrice"
    | "settings.venue.sheet.hoursPerWeek"
    | "settings.venue.sheet.weeksPerYear";
  readonly amountRefusals: AmountRefusals;
  readonly valuesOf: (read: Read, t: TFunction) => readonly SettingValue[];
  /** What its fields hold as the sheet opens: the value of today, or nothing without one. */
  readonly todayOf: (read: Read, t: TFunction) => TypedValue;
  readonly set: (date: string, typed: TypedValue) => Promise<Read>;
  readonly correct: (id: string, typed: TypedValue) => Promise<Read>;
  readonly remove: (id: string) => Promise<Read>;
};

/** The value of today among those of a history, the one that holds on the day read. */
function todayAmong(values: readonly SettingValue[]): TypedValue {
  return values.find((value) => value.standing === "current")?.typed ?? {};
}

const LABELS = {
  amount: "settings.venue.sheet.amount",
  hoursPerWeek: "settings.venue.sheet.hoursPerWeek",
  weeksPerYear: "settings.venue.sheet.weeksPerYear",
} as const;

const AMOUNT_REFUSALS: AmountRefusals = {
  missing: "settings.venue.sheet.amountMissing",
  ambiguous: "settings.venue.sheet.amountAmbiguous",
  refused: "settings.venue.sheet.amountRefused",
};

const ratesOf = (work: ShownWorkSettings): readonly SettingValue[] =>
  work.targetHourlyRate.values.map((rate) => ({
    id: rate.id,
    label: rate.label,
    held: rate.held,
    standing: rate.standing,
    typed: { amount: rate.amount },
  }));

const hoursOf = (work: ShownWorkSettings): readonly SettingValue[] =>
  work.productionHours.values.map((hours) => ({
    id: hours.id,
    label: hours.label,
    held: hours.held,
    standing: hours.standing,
    typed: { hoursPerWeek: hours.hoursPerWeek, weeksPerYear: hours.weeksPerYear },
  }));

const pricesOf = (price: ShownKwhPrice, t: TFunction): readonly SettingValue[] =>
  price.values.map((value) => ({
    id: value.id,
    label: t("settings.venue.kwhLine", { amount: value.amount }),
    held: value.held,
    standing: value.standing,
    typed: { amount: value.amount },
  }));

/** The target hourly rate, typed with its euro sign at the end of its field (`21,00 €`). */
export const TARGET_HOURLY_RATE: WorkSettingOf<ShownWorkSettings> = {
  fields: ["amount"],
  title: "settings.venue.sheet.rateTitle",
  text: "settings.venue.sheet.rateText",
  labelOf: (field) => LABELS[field],
  amountRefusals: AMOUNT_REFUSALS,
  valuesOf: ratesOf,
  todayOf: (work) => todayAmong(ratesOf(work)),
  set: (date, typed) => desktopApi.setTargetHourlyRate({ date, amount: typed.amount ?? "" }),
  correct: (id, typed) => desktopApi.correctTargetHourlyRate(id, { amount: typed.amount ?? "" }),
  remove: (id) => desktopApi.removeTargetHourlyRate(id),
};

/** The production hours: the hours per week and the weeks worked per year, changed together. */
export const PRODUCTION_HOURS: WorkSettingOf<ShownWorkSettings> = {
  fields: ["hoursPerWeek", "weeksPerYear"],
  title: "settings.venue.sheet.hoursTitle",
  text: "settings.venue.sheet.hoursText",
  labelOf: (field) => LABELS[field],
  amountRefusals: AMOUNT_REFUSALS,
  valuesOf: hoursOf,
  todayOf: (work) => todayAmong(hoursOf(work)),
  set: (date, typed) =>
    desktopApi.setProductionHours({
      date,
      hoursPerWeek: typed.hoursPerWeek ?? "",
      weeksPerYear: typed.weeksPerYear ?? "",
    }),
  correct: (id, typed) =>
    desktopApi.correctProductionHours(id, {
      hoursPerWeek: typed.hoursPerWeek ?? "",
      weeksPerYear: typed.weeksPerYear ?? "",
    }),
  remove: (id) => desktopApi.removeProductionHours(id),
};

/** The price of the kWh, excluding tax, typed with its euro sign at the end of its field. */
export const KWH_PRICE: WorkSettingOf<ShownKwhPrice> = {
  fields: ["amount"],
  title: "settings.venue.sheet.kwhTitle",
  text: "settings.venue.sheet.kwhText",
  labelOf: (field) => (field === "amount" ? "settings.venue.sheet.kwhPrice" : LABELS[field]),
  amountRefusals: {
    missing: "settings.venue.sheet.kwhPriceMissing",
    ambiguous: "settings.venue.sheet.kwhPriceAmbiguous",
    refused: "settings.venue.sheet.kwhPriceRefused",
  },
  valuesOf: pricesOf,
  todayOf: (price, t) => todayAmong(pricesOf(price, t)),
  set: (date, typed) => desktopApi.setKwhPrice({ date, amount: typed.amount ?? "" }),
  correct: (id, typed) => desktopApi.correctKwhPrice(id, { amount: typed.amount ?? "" }),
  remove: (id) => desktopApi.removeKwhPrice(id),
};
