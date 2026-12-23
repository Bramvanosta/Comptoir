import {
  BadgeColour,
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  CalloutTone,
  CheckIcon,
  Field,
  FieldType,
  Line,
  Lines,
  List,
  ListRow,
  ReceiptIcon,
  RowTone,
  SegmentedSize,
  Sheet,
  SheetActions,
  SheetPart,
  SheetWidth,
  StoreIcon,
  Tag,
  Text,
  TextSize,
  TextTone,
  TruckIcon,
  TwoWaySwitch,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  ArticleDoseTyped,
  Conversion,
  ShownArticleDose,
  ShownArticleDosed,
  ShownDoseRow,
  Unit,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useStationPreferences } from "../profitability/station-preferences.tsx";
import { Path } from "../routes/paths.ts";
import type { Article } from "./article-page.ts";
import { badgeOfArticle } from "./article-types.ts";
import { refusalOf } from "./offer-move-sheet.tsx";
import "./moves.css";

/** The units a weight is typed in. */
const MassUnit = { Gram: "gram", Kilogram: "kilogram" } as const;
type MassUnit = (typeof MassUnit)[keyof typeof MassUnit];

const isMassUnit = (unit: string): unit is MassUnit => unit === "gram" || unit === "kilogram";

/** A weight as the sheet holds it: the number typed, and its unit. */
type TypedWeight = { readonly text: string; readonly unit: MassUnit };

/** The weights typed, by the conversion they are of. */
type TypedWeights = Partial<Record<Conversion, TypedWeight>>;

/** The dose asked of the core: the unit, the weights typed, and the values typed in the rows. */
function doseOf(
  unit: Unit,
  weights: TypedWeights,
  values: Readonly<Record<string, string>>,
  rows: readonly ShownDoseRow[],
): ArticleDoseTyped {
  const weightOf = (conversion: Conversion) => {
    const typed = weights[conversion];
    return typed === undefined || typed.text.trim() === ""
      ? {}
      : { [conversion]: { value: typed.text, unit: typed.unit } };
  };
  return {
    unit,
    ...weightOf("pieceWeight"),
    ...weightOf("litreWeight"),
    values: rows
      .filter((row) => values[row.id] !== undefined && values[row.id]?.trim() !== "")
      .map((row) => ({ kind: row.kind, id: row.id, value: values[row.id] ?? "" })),
  };
}

/** The weights the core says the change needs, as the article holds them, to type them. */
function typedOf(shown: ShownArticleDose): TypedWeights {
  let typed: TypedWeights = {};
  for (const weight of shown.weights) {
    const unit =
      weight.value !== null && isMassUnit(weight.value.unit) ? weight.value.unit : "gram";
    typed = { ...typed, [weight.weight]: { text: weight.value?.value ?? "", unit } };
  }
  return typed;
}

/** A row of the sheet: what it holds, under it what becomes of it, its tag or its value. */
function DoseRow({
  row,
  value,
  onValueChange,
}: {
  readonly row: ShownDoseRow;
  readonly value: string | undefined;
  readonly onValueChange: (value: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const badge =
    row.kind === "offer"
      ? { badge: { colour: BadgeColour.Slate, icon: TruckIcon } }
      : row.kind === "packaging"
        ? { badge: { colour: BadgeColour.Slate, icon: StoreIcon } }
        : {};
  return (
    <ListRow
      title={row.title}
      subtitle={row.detail}
      subtitleTone={row.warns ? RowTone.Warn : RowTone.Plain}
      {...badge}
    >
      {row.tag === null ? (
        <span className="article-dose-value">
          <Text tone={TextTone.Muted} size={TextSize.Small}>
            {t("purchasing.article.dose.so")}
          </Text>
          <Field
            label={t("purchasing.article.dose.valueOf", {
              unit: row.unitShown ?? "",
              title: row.title,
            })}
            isLabelHidden
            type={FieldType.Decimal}
            isFigure
            value={value ?? row.value ?? ""}
            onValueChange={onValueChange}
          />
          {row.unitShown === null ? null : <Text size={TextSize.Small}>{row.unitShown}</Text>}
        </span>
      ) : (
        <Tag icon={CheckIcon}>{row.tag}</Tag>
      )}
    </ListRow>
  );
}

/**
 * The sheet "Doser … en …" (mockups `Dosage-convertit`, `Dosage-poids-manquant`, `Dosage-bloque`),
 * opened from "Se dose en" in the conversions of an article: the weights the change needs, as the
 * article holds them and saved with it; its offers, the lines of the recipes that hold it and, for
 * a packaging, its packaging, each converting as typed or taking a value in the new unit; "Ce que
 * ça change", the price of the preferred offer before and after, and the recipes whose cost would
 * be incomplete; the invoices still to review that hold the article, each opened from the sheet
 * (mockup `Dosage-factures`, decided by Bram on 2026-12-23); or, for an article sold on a channel,
 * the channels that keep it in pieces, each opened from the sheet. Everything it says is the core's, previewed again as a weight or a value
 * is typed, the latest asked winning; a weight typed fills the rows again. The primary button
 * sends the change; a refusal of the core is said in the sheet, which stays open.
 */
export function ArticleDoseSheet({
  article,
  unit,
  onDosed,
  onClose,
}: {
  readonly article: Article;
  /** The unit asked, the sheet open while there is one. */
  readonly unit: Unit | undefined;
  readonly onDosed: (dosed: ShownArticleDosed) => void;
  readonly onClose: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const station = useStationPreferences();
  const [shown, setShown] = useState<ShownArticleDose | undefined>(undefined);
  const [weights, setWeights] = useState<TypedWeights>({});
  const [values, setValues] = useState<Readonly<Record<string, string>>>({});
  const [isPreviewing, setIsPreviewing] = useState(false);
  const [isDosing, setIsDosing] = useState(false);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  // The latest preview asked: a preview that answers after a later one is dropped.
  const latest = useRef(0);

  const rows = shown === undefined ? [] : [...shown.offers, ...shown.recipes, ...shown.packaging];

  async function preview(
    asked: Unit,
    typedWeights: TypedWeights | undefined,
    typedValues: Readonly<Record<string, string>>,
  ): Promise<void> {
    latest.current += 1;
    const at = latest.current;
    setIsPreviewing(true);
    setRefusal(undefined);
    const dose = doseOf(asked, typedWeights ?? {}, typedValues, rows);
    const answer = await sent(() => answerOrError(desktopApi.previewArticleDose(article.id, dose)));
    if (at !== latest.current) {
      return;
    }
    setIsPreviewing(false);
    if ("data" in answer) {
      setShown(answer.data);
      if (typedWeights === undefined) {
        setWeights(typedOf(answer.data));
      }
      return;
    }
    setRefusal(refusalOf(t, answer));
  }

  // The sheet opens on the preview of the unit asked, the weights as the article holds them.
  // biome-ignore lint/correctness/useExhaustiveDependencies: previewed again only for another unit.
  useEffect(() => {
    setShown(undefined);
    setWeights({});
    setValues({});
    setRefusal(undefined);
    if (unit !== undefined) {
      void preview(unit, undefined, {});
    }
  }, [unit]);

  function close(): void {
    latest.current += 1;
    setShown(undefined);
    onClose();
  }

  function weightChanged(conversion: Conversion, weight: TypedWeight): void {
    if (unit === undefined) {
      return;
    }
    const typed = { ...weights, [conversion]: weight };
    setWeights(typed);
    // A weight typed fills the rows again, as the core converts them with it.
    setValues({});
    void preview(unit, typed, {});
  }

  function valueChanged(row: ShownDoseRow, value: string): void {
    if (unit === undefined) {
      return;
    }
    const typed = { ...values, [row.id]: value };
    setValues(typed);
    void preview(unit, weights, typed);
  }

  async function dose(): Promise<void> {
    if (unit === undefined || shown === undefined || !shown.canDose || isPreviewing) {
      return;
    }
    setIsDosing(true);
    const dosed = await sent(() =>
      answerOrError(desktopApi.changeArticleDose(article.id, doseOf(unit, weights, values, rows))),
    );
    setIsDosing(false);
    if ("data" in dosed) {
      close();
      onDosed(dosed.data);
      return;
    }
    setRefusal(refusalOf(t, dosed));
  }

  if (unit === undefined) {
    return null;
  }
  const part = (label: string, partRows: readonly ShownDoseRow[]) =>
    partRows.length === 0 ? null : (
      <SheetPart isDivided label={label}>
        <List>
          {partRows.map((row) => (
            <DoseRow
              key={row.id}
              row={row}
              value={values[row.id]}
              onValueChange={(value) => valueChanged(row, value)}
            />
          ))}
        </List>
      </SheetPart>
    );
  return (
    <Sheet
      title={shown?.title ?? t("purchasing.article.dose.title", { name: article.name })}
      {...(shown === undefined ? {} : { text: shown.text })}
      badge={badgeOfArticle(article)}
      width={SheetWidth.Rows}
      open
      onOpenChange={(open) => {
        if (!open) {
          close();
        }
      }}
    >
      {shown === undefined || shown.weights.length === 0 ? null : (
        <SheetPart>
          {shown.weights.map((weight) => {
            const typed = weights[weight.weight] ?? { text: "", unit: MassUnit.Gram };
            return (
              <div key={weight.weight} className="article-dose-weight">
                <div className="article-conversions-weight">
                  <Field
                    label={weight.label}
                    type={FieldType.Decimal}
                    isFigure
                    placeholder={t("purchasing.article.dose.unknown")}
                    value={typed.text}
                    onValueChange={(text) => weightChanged(weight.weight, { ...typed, text })}
                  />
                  <TwoWaySwitch
                    label={t(`purchasing.article.${weight.weight}Unit`)}
                    size={SegmentedSize.Small}
                    options={[
                      { value: MassUnit.Gram, label: t("purchasing.article.gram") },
                      { value: MassUnit.Kilogram, label: t("purchasing.article.kilogram") },
                    ]}
                    value={typed.unit}
                    onValueChange={(massUnit) =>
                      isMassUnit(massUnit) &&
                      weightChanged(weight.weight, { ...typed, unit: massUnit })
                    }
                  />
                </div>
                <Text tone={TextTone.Muted} size={TextSize.Small}>
                  {weight.hint}
                </Text>
              </div>
            );
          })}
        </SheetPart>
      )}
      {shown?.blocked == null ? null : (
        <SheetPart>
          <Callout tone={CalloutTone.Warn} title={shown.blocked.title} icon={StoreIcon}>
            <p>{shown.blocked.text}</p>
            <div className="article-dose-channels">
              {shown.blocked.channels.map((channel, at) => (
                <Button
                  key={channel.id}
                  size={ButtonSize.Small}
                  onClick={() => {
                    station?.chooseChannel(channel.id);
                    void navigate(Path.Channels);
                  }}
                >
                  <StoreIcon />
                  {shown.blocked?.opensShown[at] ?? channel.name}
                </Button>
              ))}
            </div>
          </Callout>
        </SheetPart>
      )}
      {shown === undefined ? null : (
        <>
          {part(t("purchasing.article.dose.offers"), shown.offers)}
          {part(t("purchasing.article.dose.recipes"), shown.recipes)}
          {article.type === "packaging"
            ? part(t("purchasing.article.dose.packaging"), shown.packaging)
            : null}
          {shown.invoices.length === 0 ? null : (
            <SheetPart isDivided label={t("purchasing.article.dose.invoices")}>
              <List>
                {shown.invoices.map((invoice) => (
                  <ListRow
                    key={invoice.invoiceId}
                    title={invoice.title}
                    subtitle={invoice.detail}
                    subtitleTone={invoice.warns ? RowTone.Warn : RowTone.Plain}
                    badge={{ colour: BadgeColour.Slate, icon: ReceiptIcon }}
                  >
                    <Button
                      size={ButtonSize.Small}
                      onClick={() =>
                        void navigate(generatePath(Path.Invoice, { id: invoice.invoiceId }))
                      }
                    >
                      {t("purchasing.article.dose.open")}
                    </Button>
                  </ListRow>
                ))}
              </List>
              {shown.invoicesSaid === null ? null : (
                <div className="article-dose-said">
                  <Text size={TextSize.Small} tone={TextTone.Muted}>
                    {shown.invoicesSaid}
                  </Text>
                </div>
              )}
            </SheetPart>
          )}
          {shown.changes.length === 0 && shown.incomplete === null ? null : (
            <SheetPart isDivided label={t("purchasing.article.dose.changes")}>
              <Lines>
                {shown.changes.map((change) => (
                  <Line
                    key={change.label}
                    label={change.label}
                    value={change.value}
                    {...(change.before === null ? {} : { before: change.before })}
                  />
                ))}
              </Lines>
              {shown.changesSaid === null ? null : (
                <div className="article-dose-said">
                  <Text size={TextSize.Small} tone={TextTone.Muted}>
                    {shown.changesSaid}
                  </Text>
                </div>
              )}
              {shown.incomplete === null ? null : (
                <div className="article-dose-notice">
                  <Callout tone={CalloutTone.Warn} isCompact title={shown.incomplete.title}>
                    <p>{shown.incomplete.text}</p>
                  </Callout>
                </div>
              )}
            </SheetPart>
          )}
        </>
      )}
      {refusal === undefined ? null : (
        <SheetPart>
          <p className="article-sheet-refusal" role="alert">
            {refusal}
          </p>
        </SheetPart>
      )}
      <SheetActions>
        <Button onClick={close}>{t("purchasing.article.cancel")}</Button>
        <Button
          variant={ButtonVariant.Primary}
          disabled={shown === undefined || !shown.canDose || isPreviewing}
          busy={isDosing ? t("purchasing.article.dose.dosing") : undefined}
          onClick={() => void dose()}
        >
          {shown?.action ?? t("purchasing.article.dose.title", { name: article.name })}
        </Button>
      </SheetActions>
    </Sheet>
  );
}
