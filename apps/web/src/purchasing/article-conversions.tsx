import {
  Button,
  ButtonType,
  ButtonVariant,
  Field,
  FieldType,
  Popover,
  SegmentedSize,
  TriggerLook,
  TwoWaySwitch,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, ShownWeight, TypedQuantity } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import type { ArticleChangeNotDone } from "./article-name.tsx";
import type { Article } from "./article-page.ts";

/** A conversion an article holds: what a piece of it weighs, and what a litre of it weighs. */
type Weight = Article["conversions"][number];

/** The weights held, of the article or of a variant of it, each `null` for none. */
export type HeldWeights = Readonly<Record<Weight, ShownWeight | null>>;

/** The weights that differ from those held, each as typed: one left blank is removed. */
export type WeightsChange = Partial<Record<Weight, TypedQuantity>>;

/** The units a weight is written in. */
const MassUnit = { Gram: "gram", Kilogram: "kilogram" } as const;
type MassUnit = (typeof MassUnit)[keyof typeof MassUnit];

/** A weight as the form holds it: the number typed, and its unit. */
type TypedWeight = { readonly text: string; readonly unit: MassUnit };

const isMassUnit = (unit: string): unit is MassUnit => unit === "gram" || unit === "kilogram";

/** A weight held as the form first shows it: its number as French writes it, and its unit. */
function typedOf(weights: HeldWeights, weight: Weight): TypedWeight {
  const held = weights[weight];
  if (held === null) {
    return { text: "", unit: MassUnit.Gram };
  }
  return {
    text: held.value,
    unit: isMassUnit(held.unit) ? held.unit : MassUnit.Gram,
  };
}

/** The change of the weights that differ from those held, each as it was typed: the core removes one left blank. */
function changeOf(
  held: HeldWeights,
  typed: Readonly<Record<Weight, TypedWeight>>,
  weights: readonly Weight[],
): WeightsChange {
  let change: WeightsChange = {};
  for (const weight of weights) {
    const { text, unit } = typed[weight];
    const first = typedOf(held, weight);
    if (text !== first.text || unit !== first.unit) {
      change = { ...change, [weight]: { value: text, unit } };
    }
  }
  return change;
}

/** The weight the core refused, among those the form shows. */
function weightRefusedBy(
  failed: ArticleChangeNotDone,
  weights: readonly Weight[],
): Weight | undefined {
  if (!("failure" in failed) || failed.failure.kind !== "invalid_input") {
    return undefined;
  }
  const refused = refusedArgument(failed.failure.data);
  return weights.find((weight) => weight === refused);
}

/**
 * The form of the conversions of an article, those the core says it can hold: the weight of a
 * piece and the weight of a litre, as the article holds them, each in grams or kilograms; a
 * weight emptied is removed. What changed is sent as it was typed; a weight the core refuses is
 * said beside it and takes the focus, and the form closes once the core has the change, or once
 * it is cancelled. The weights of a variant of the article are typed in the same form, sent by
 * their own command.
 */
export function ConversionsForm({
  article,
  usual = {},
  held = article,
  placeholder,
  send = (change) => sent(() => answerOrError(desktopApi.changeArticle(article.id, change))),
  onChanged,
  onCancel,
}: {
  readonly article: Article;
  /** The usual value of a weight, suggested in its field to be checked, never set. */
  readonly usual?: Partial<Record<Weight, string>>;
  /** The weights the form shows: the article's unless said, a variant's. */
  readonly held?: HeldWeights;
  /** What an empty field says, "facultatif" unless said. */
  readonly placeholder?: string;
  /** Sends the change: to the article unless said, to a variant of it. */
  readonly send?: (change: WeightsChange) => Promise<Sent<Article, ErrorDto>>;
  readonly onChanged: (article: Article) => void;
  readonly onCancel: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const weights = article.conversions;
  const [typed, setTyped] = useState<Readonly<Record<Weight, TypedWeight>>>({
    pieceWeight: typedOf(held, "pieceWeight"),
    litreWeight: typedOf(held, "litreWeight"),
  });
  const [refused, setRefused] = useState<Partial<Record<Weight, true>>>({});
  const [failure, setFailure] = useState<string | undefined>(undefined);
  const [isSending, setIsSending] = useState(false);
  const inputs = useRef<Partial<Record<Weight, HTMLElement | null>>>({});

  async function submit(event: SubmitEvent<HTMLFormElement>): Promise<void> {
    event.preventDefault();
    const change = changeOf(held, typed, weights);
    setRefused({});
    setFailure(undefined);
    if (Object.keys(change).length === 0) {
      onChanged(article);
      return;
    }
    setIsSending(true);
    const changed = await send(change);
    setIsSending(false);
    if ("data" in changed) {
      onChanged(changed.data);
      return;
    }
    const refusedByTheCore = weightRefusedBy(changed, weights);
    if (refusedByTheCore !== undefined) {
      setRefused({ [refusedByTheCore]: true });
      inputs.current[refusedByTheCore]?.focus();
      return;
    }
    setFailure(
      t(
        "isUnreachable" in changed
          ? "purchasing.article.unreachable"
          : "purchasing.article.changeFailed",
      ),
    );
  }

  return (
    <form className="article-conversions" noValidate onSubmit={submit}>
      {weights.map((weight) => (
        <div key={weight} className="article-conversions-weight">
          <Field
            label={t(`purchasing.article.${weight}`)}
            type={FieldType.Decimal}
            placeholder={usual[weight] ?? placeholder ?? t("purchasing.article.optional")}
            value={typed[weight].text}
            onValueChange={(text) => setTyped({ ...typed, [weight]: { ...typed[weight], text } })}
            ref={(input) => {
              inputs.current[weight] = input;
            }}
            {...(refused[weight] === true ? { error: t("purchasing.article.weightRefused") } : {})}
          />
          <TwoWaySwitch
            label={t(`purchasing.article.${weight}Unit`)}
            size={SegmentedSize.Small}
            options={[
              { value: MassUnit.Gram, label: t("purchasing.article.gram") },
              { value: MassUnit.Kilogram, label: t("purchasing.article.kilogram") },
            ]}
            value={typed[weight].unit}
            onValueChange={(unit) =>
              isMassUnit(unit) && setTyped({ ...typed, [weight]: { ...typed[weight], unit } })
            }
          />
        </div>
      ))}
      {failure === undefined ? null : (
        <p className="article-page-refusal" role="alert">
          {failure}
        </p>
      )}
      <div className="article-inspector-actions">
        <Button onClick={onCancel}>{t("purchasing.article.cancel")}</Button>
        <Button
          type={ButtonType.Submit}
          variant={ButtonVariant.Primary}
          busy={isSending ? t("purchasing.article.saving") : undefined}
        >
          {t("purchasing.article.save")}
        </Button>
      </div>
    </form>
  );
}

/** A weight as the tag writes it: `60 g`, `1,032 kg`. */
function weightShown(weight: ShownWeight, t: TFunction): string {
  const unit = isMassUnit(weight.unit) ? t(`purchasing.article.${weight.unit}`) : weight.unit;
  return t("purchasing.article.weightShown", { value: weight.value, unit });
}

/**
 * Each weight the article holds, as the tags beside its unit write it: `60 g la pièce`,
 * `0,911 kg le litre`.
 */
export function weightsOf(article: Article, t: TFunction): readonly string[] {
  return [
    article.pieceWeight === null
      ? undefined
      : t("purchasing.article.weightOfAPiece", { weight: weightShown(article.pieceWeight, t) }),
    article.litreWeight === null
      ? undefined
      : t("purchasing.article.weightOfALitre", { weight: weightShown(article.litreWeight, t) }),
  ].filter((weight) => weight !== undefined);
}

/**
 * The tag of the unit of the article, `En grammes`, which opens its conversions: what a piece of
 * it weighs and what a litre of it weighs, which bring an offer in another unit to its price.
 */
export function ArticleConversions({
  article,
  onChanged,
}: {
  readonly article: Article;
  readonly onChanged: (article: Article) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [isOpen, setIsOpen] = useState(false);
  return (
    <Popover
      trigger={{ look: TriggerLook.Tag, label: t(`purchasing.article.dosedIn.${article.unit}`) }}
      label={t("purchasing.article.conversionsTitle")}
      open={isOpen}
      onOpenChange={setIsOpen}
    >
      <p className="article-popover-title" aria-hidden="true">
        {t("purchasing.article.conversionsTitle")}
      </p>
      <ConversionsForm
        article={article}
        onChanged={(changed) => {
          setIsOpen(false);
          onChanged(changed);
        }}
        onCancel={() => setIsOpen(false)}
      />
    </Popover>
  );
}
