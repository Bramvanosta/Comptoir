import type { HeldStanding, ShownWorkSettings } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";

/** The fields of a value of a setting, named as the core names them in a refusal. */
export const VALUE_FIELDS = ["amount", "hoursPerWeek", "weeksPerYear"] as const;
export type ValueField = (typeof VALUE_FIELDS)[number];

/** A value as typed in its fields: the rate, or the hours per week and the weeks per year. */
export type TypedValue = Partial<Record<ValueField, string>>;

/** A value of the history of a setting, as its line and its fields show it. */
export type SettingValue = {
  readonly id: string;
  /** Its line: `20,00 € de l'heure`, `30 h par semaine, 46 semaines par an`. */
  readonly label: string;
  /** The days it holds: `depuis le 1er nov. 2026`, `du 1er sept. au 31 oct.`. */
  readonly held: string;
  readonly standing: HeldStanding;
  /** Its value as its fields hold it, to be corrected. */
  readonly typed: TypedValue;
};

/**
 * A setting of the work changed from a date (`Rentabilite-taux-date`): its fields, its texts, its
 * history as the core wrote it, and its writes, each answering the settings read again.
 */
export type WorkSettingOf = {
  readonly fields: readonly ValueField[];
  readonly title: "profitability.venue.sheet.rateTitle" | "profitability.venue.sheet.hoursTitle";
  readonly text: "profitability.venue.sheet.rateText" | "profitability.venue.sheet.hoursText";
  readonly labelOf: (
    field: ValueField,
  ) =>
    | "profitability.venue.sheet.amount"
    | "profitability.venue.sheet.hoursPerWeek"
    | "profitability.venue.sheet.weeksPerYear";
  readonly valuesOf: (work: ShownWorkSettings) => readonly SettingValue[];
  /** What its fields hold as the sheet opens: the value of today, or nothing without one. */
  readonly todayOf: (work: ShownWorkSettings) => TypedValue;
  readonly set: (date: string, typed: TypedValue) => Promise<ShownWorkSettings>;
  readonly correct: (id: string, typed: TypedValue) => Promise<ShownWorkSettings>;
  readonly remove: (id: string) => Promise<ShownWorkSettings>;
};

/** The value of today among those of a history, the one that holds on the day read. */
function todayAmong(values: readonly SettingValue[]): TypedValue {
  return values.find((value) => value.standing === "current")?.typed ?? {};
}

const LABELS = {
  amount: "profitability.venue.sheet.amount",
  hoursPerWeek: "profitability.venue.sheet.hoursPerWeek",
  weeksPerYear: "profitability.venue.sheet.weeksPerYear",
} as const;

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

/** The target hourly rate, typed with its euro sign at the end of its field (`21,00 €`). */
export const TARGET_HOURLY_RATE: WorkSettingOf = {
  fields: ["amount"],
  title: "profitability.venue.sheet.rateTitle",
  text: "profitability.venue.sheet.rateText",
  labelOf: (field) => LABELS[field],
  valuesOf: ratesOf,
  todayOf: (work) => todayAmong(ratesOf(work)),
  set: (date, typed) => desktopApi.setTargetHourlyRate({ date, amount: typed.amount ?? "" }),
  correct: (id, typed) => desktopApi.correctTargetHourlyRate(id, { amount: typed.amount ?? "" }),
  remove: (id) => desktopApi.removeTargetHourlyRate(id),
};

/** The production hours: the hours per week and the weeks worked per year, changed together. */
export const PRODUCTION_HOURS: WorkSettingOf = {
  fields: ["hoursPerWeek", "weeksPerYear"],
  title: "profitability.venue.sheet.hoursTitle",
  text: "profitability.venue.sheet.hoursText",
  labelOf: (field) => LABELS[field],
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
