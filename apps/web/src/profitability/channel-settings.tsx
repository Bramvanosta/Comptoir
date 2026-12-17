import { Field, FieldGrid, FieldGridColumns, FieldType, Panel } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type Ref, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ChannelChange, ErrorDto, ShownChannel, TypedRefusal } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";

/** A setting of a channel, by the key its change and its refusal name it with. */
const Setting = {
  Name: "name",
  DefaultVatRate: "defaultVatRate",
  FlatAmountPerPiece: "flatAmountPerPiece",
  TargetMarginRate: "targetMarginRate",
} as const;
type Setting = (typeof Setting)[keyof typeof Setting];

type NotDone = Exclude<Sent<ShownChannel, ErrorDto>, { data: ShownChannel }>;

/** What a setting's field holds of the channel: its name, or the setting as the core writes it. */
const HELD: Readonly<Record<Setting, (channel: ShownChannel) => string>> = {
  [Setting.Name]: (channel) => channel.name,
  [Setting.DefaultVatRate]: (channel) => channel.defaultVatRate ?? "",
  [Setting.FlatAmountPerPiece]: (channel) => channel.flatAmountPerPiece ?? "",
  [Setting.TargetMarginRate]: (channel) => channel.targetMarginRate ?? "",
};

/** What changes a setting, the text sent as typed. */
const CHANGE: Readonly<Record<Setting, (typed: string) => ChannelChange>> = {
  [Setting.Name]: (name) => ({ name }),
  [Setting.DefaultVatRate]: (defaultVatRate) => ({ defaultVatRate }),
  [Setting.FlatAmountPerPiece]: (flatAmountPerPiece) => ({ flatAmountPerPiece }),
  [Setting.TargetMarginRate]: (targetMarginRate) => ({ targetMarginRate }),
};

/** Why the core refused a name, said on its field. */
function nameRefusalOf(t: TFunction, reason: TypedRefusal | undefined): string {
  return t(
    reason === "empty"
      ? "profitability.channels.nameMissing"
      : "profitability.channels.nameRefused",
  );
}

/** Why the core refused a rate, a VAT or a target, said on its field. */
function rateRefusalOf(t: TFunction, reason: TypedRefusal | undefined): string {
  if (reason === "below_zero") {
    return t("profitability.channels.rateBelowZero");
  }
  if (reason === "not_below_a_hundred") {
    return t("profitability.channels.rateNotBelowAHundred");
  }
  return t("profitability.channels.rateNotANumber");
}

/** Why the core refused a flat amount, said on its field. */
function amountRefusalOf(t: TFunction, reason: TypedRefusal | undefined): string {
  return t(
    reason === "below_zero"
      ? "profitability.channels.amountBelowZero"
      : "profitability.channels.amountNotANumber",
  );
}

const REFUSAL: Readonly<
  Record<Setting, (t: TFunction, reason: TypedRefusal | undefined) => string>
> = {
  [Setting.Name]: nameRefusalOf,
  [Setting.DefaultVatRate]: rateRefusalOf,
  [Setting.FlatAmountPerPiece]: amountRefusalOf,
  [Setting.TargetMarginRate]: rateRefusalOf,
};

/** What is said on the field of a setting whose change the core refused, or did not answer. */
function refusalOf(t: TFunction, setting: Setting, failed: NotDone): string {
  if ("isUnreachable" in failed) {
    return t("profitability.channels.unreachable");
  }
  const { failure } = failed;
  if (failure.kind === "channel_name_already_used") {
    return t("profitability.channels.nameUsed");
  }
  if (failure.kind === "invalid_input" && refusedArgument(failure.data) === setting) {
    return REFUSAL[setting](t, failure.data.reason);
  }
  return t("profitability.channels.changeFailed");
}

type SettingFieldProps = {
  readonly channel: ShownChannel;
  readonly setting: Setting;
  readonly label: string;
  readonly placeholder?: string;
  /** The input of the field, for what gives it the focus. */
  readonly fieldRef?: Ref<HTMLElement>;
  readonly onChanged: (channel: ShownChannel) => void;
};

/**
 * A setting of a channel in its field, changed in place: sent as typed once the field is left or
 * Return is pressed, when it differs from what the core holds. A refusal is said on the field,
 * which keeps what was typed; what the core answers is shown again once it changes.
 */
function SettingField({
  channel,
  setting,
  label,
  placeholder,
  fieldRef,
  onChanged,
}: SettingFieldProps): ReactElement {
  const { t } = useTranslation();
  const held = HELD[setting](channel);
  const [typed, setTyped] = useState({ given: held, text: held });
  const [error, setError] = useState<string | undefined>(undefined);
  // What the core holds, read again, takes the field only when it differs from what it was given.
  if (typed.given !== held) {
    setTyped({ given: held, text: held });
  }
  // The text under way: Return then leaving the field sends it once.
  const underWay = useRef<string | undefined>(undefined);

  async function change(): Promise<void> {
    const text = typed.text;
    if (text === held) {
      setError(undefined);
      return;
    }
    if (underWay.current === text) {
      return;
    }
    underWay.current = text;
    const changed = await sent(() =>
      answerOrError(desktopApi.changeChannel(channel.id, CHANGE[setting](text))),
    );
    underWay.current = undefined;
    if ("data" in changed) {
      setError(undefined);
      onChanged(changed.data);
      return;
    }
    setError(refusalOf(t, setting, changed));
  }

  return (
    <form
      noValidate
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        void change();
      }}
    >
      <Field
        label={label}
        type={setting === Setting.Name ? FieldType.Text : FieldType.Decimal}
        value={typed.text}
        maxLength={LONGEST_NAME}
        onValueChange={(text) => setTyped({ given: typed.given, text })}
        onBlur={() => void change()}
        {...(placeholder === undefined ? {} : { placeholder })}
        {...(error === undefined ? {} : { error })}
        {...(fieldRef === undefined ? {} : { ref: fieldRef })}
      />
    </form>
  );
}

/**
 * "Réglages du canal": its name, its default VAT, its flat amount per piece and its target margin
 * rate, each changed in place (`Canaux`, `Rentabilite-canal-vide`); at a venue not subject to VAT,
 * no VAT (`Rentabilite-canaux-sans-tva`, Q-1103). A setting not yet typed shows its unit as a
 * placeholder. "Renommer le canal…" gives the focus to its name (CPT-16.22).
 */
export function ChannelSettings({
  channel,
  subjectToVat,
  nameField,
  onChanged,
}: {
  readonly channel: ShownChannel;
  readonly subjectToVat: boolean;
  /** The field "Nom", for the menu "…" that renames the channel. */
  readonly nameField?: Ref<HTMLElement>;
  readonly onChanged: (channel: ShownChannel) => void;
}): ReactElement {
  const { t } = useTranslation();
  const rate = t("profitability.channels.ratePlaceholder");
  return (
    <Panel>
      <FieldGrid
        columns={subjectToVat ? FieldGridColumns.NameAndThree : FieldGridColumns.NameAndTwo}
      >
        <SettingField
          channel={channel}
          setting={Setting.Name}
          label={t("profitability.channels.name")}
          {...(nameField === undefined ? {} : { fieldRef: nameField })}
          onChanged={onChanged}
        />
        {subjectToVat ? (
          <SettingField
            channel={channel}
            setting={Setting.DefaultVatRate}
            label={t("profitability.channels.defaultVatRate")}
            placeholder={rate}
            onChanged={onChanged}
          />
        ) : null}
        <SettingField
          channel={channel}
          setting={Setting.FlatAmountPerPiece}
          label={t("profitability.channels.flatAmountPerPiece")}
          placeholder={t("profitability.channels.amountPlaceholder")}
          onChanged={onChanged}
        />
        <SettingField
          channel={channel}
          setting={Setting.TargetMarginRate}
          label={t("profitability.channels.targetMarginRate")}
          placeholder={rate}
          onChanged={onChanged}
        />
      </FieldGrid>
    </Panel>
  );
}
