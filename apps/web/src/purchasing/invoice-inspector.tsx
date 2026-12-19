import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  Field,
  FieldGrid,
  FieldGridColumns,
  Figure,
  hueOfIcon,
  type Icon,
  Inspector,
  iconOfKey,
  Line,
  Lines,
  List,
  ListRow,
  PackageIcon,
  RowTone,
  SearchField,
  Segmented,
  SegmentedSize,
  TriangleAlertIcon,
  TruckIcon,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type ReactNode, useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  ArticleType,
  ErrorDto,
  InvoicePreview,
  ShownInvoiceFile,
  ShownInvoiceLine,
  ShownInvoiceLineChange,
  ShownInvoiceRead,
  Tone,
  TypedQuantity,
  Unit,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ComparisonParameter, Path } from "../routes/paths.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { ARTICLE_TYPES, badgeOfArticle, TYPE_SHOWN } from "./article-types.ts";
import { invoiceRefusalOf } from "./invoice-refusals.ts";
import { InvoiceSentField, useRefusalSaid, useSending } from "./invoice-sent-field.tsx";
import { PackFormat } from "./pack-fields.tsx";
import "./article-page.css";
import "./invoice.css";

/** The tone of a text of a row or a line, from a tone of the core. */
export function rowToneOf(tone: Tone): RowTone {
  const tones: Readonly<Record<Tone, RowTone>> = {
    plain: RowTone.Plain,
    good: RowTone.Good,
    bad: RowTone.Bad,
    muted: RowTone.Muted,
  };
  return tones[tone];
}

/**
 * The badge of a line: the icon of its article in its hue; the triangle of a warning for a line to
 * link, and the truck on grey for a line left, as the mockup draws the delivery.
 */
export function badgeOfLine(line: ShownInvoiceLine): {
  readonly colour: BadgeColour;
  readonly icon: Icon;
} {
  if (line.state === "to_link") {
    return { colour: BadgeColour.Signal, icon: TriangleAlertIcon };
  }
  if (line.state === "left" || line.icon === null) {
    return { colour: BadgeColour.Grey, icon: line.state === "left" ? TruckIcon : PackageIcon };
  }
  return {
    colour: hueOfIcon(line.icon, BadgeColour.Slate),
    icon: iconOfKey(line.icon, PackageIcon),
  };
}

/** The picture of the first page of a file, as an address of the page, revoked once not shown. */
type Picture = {
  readonly preview: InvoicePreview | undefined;
  readonly address: string | undefined;
  readonly hasFailed: boolean;
};

/**
 * The picture of the first page, asked once per invoice and kept while its screen is open, so
 * that the file shown again after a line is not drawn again.
 */
function usePicture(invoiceId: string): Picture {
  const [shown, setShown] = useState<{
    readonly preview?: InvoicePreview;
    readonly address?: string;
    readonly hasFailed: boolean;
  }>({ hasFailed: false });
  useEffect(() => {
    let address: string | undefined;
    let isShown = true;
    desktopApi.readInvoicePreview(invoiceId).then(
      (preview) => {
        if (!isShown) {
          return;
        }
        const read = atob(preview.base64);
        const bytes = new Uint8Array(read.length);
        for (let index = 0; index < read.length; index += 1) {
          bytes[index] = read.charCodeAt(index);
        }
        address = URL.createObjectURL(new Blob([bytes], { type: preview.mediaType }));
        setShown({ preview, address, hasFailed: false });
      },
      () => {
        if (isShown) {
          setShown({ hasFailed: true });
        }
      },
    );
    return () => {
      isShown = false;
      if (address !== undefined) {
        URL.revokeObjectURL(address);
      }
    };
  }, [invoiceId]);
  return { ...shown, preview: shown.preview, address: shown.address };
}

/** A part of the inspector: its title, what it holds said after it, muted, then its body. */
function Part({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string | null;
  readonly children: ReactNode;
}): ReactElement {
  const headingId = useId();
  return (
    <section className="article-inspector-section" aria-labelledby={headingId}>
      <h2 id={headingId} className="article-inspector-heading">
        {title}
        {meta === undefined || meta === null || meta === "" ? null : <small> {meta}</small>}
      </h2>
      {children}
    </section>
  );
}

/**
 * The file of the invoice (`M5-lecture`): its name, the picture of its first page the core made,
 * when it was read and by whom, its pages once the picture is there, what left the Mac and what
 * its readings cost, then "Ouvrir dans Aperçu". Every word but the titles is the core's.
 */
function FileInspector({
  invoiceId,
  file,
  picture,
}: {
  readonly invoiceId: string;
  readonly file: ShownInvoiceFile;
  readonly picture: Picture;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="article-inspector invoice-inspector">
      <Part title={t("purchasing.invoice.file")} meta={file.name}>
        {picture.address === undefined ? null : (
          <img
            className="invoice-picture"
            src={picture.address}
            alt={t("purchasing.invoice.pictureOf", { name: file.name })}
          />
        )}
        {picture.hasFailed ? (
          <p className="invoice-hint">{t("purchasing.invoice.pictureFailed")}</p>
        ) : null}
      </Part>
      <section className="article-inspector-section">
        <Lines>
          {file.readShown === null ? null : (
            <Line
              label={t("purchasing.invoice.read")}
              detail={file.readByShown}
              value={file.readShown}
            />
          )}
          {picture.preview === undefined ? null : (
            <Line label={t("purchasing.invoice.pages")} value={picture.preview.pagesShown} />
          )}
          <Line
            label={t("purchasing.invoice.sent")}
            detail={file.sentShown}
            {...(file.costShown === null ? {} : { value: file.costShown })}
          />
        </Lines>
        <div className="article-inspector-actions">
          <Button onClick={() => void desktopApi.openInvoiceFile(invoiceId).catch(() => undefined)}>
            {t("purchasing.invoice.openInPreview")}
          </Button>
        </div>
      </section>
    </div>
  );
}

/** The head of a line: the badge of its article, its title and its subtitle, as the core says them. */
function LineHead({ line }: { readonly line: ShownInvoiceLine }): ReactElement {
  const badge = badgeOfLine(line);
  return (
    <div className="invoice-line-head">
      <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Large} />
      <div>
        <h2 className="invoice-line-name">{line.title}</h2>
        <p className="invoice-line-subtitle">{line.subtitle}</p>
      </div>
    </div>
  );
}

/**
 * What the price of the line changes (`M5-hausse`), as `read_invoice_line_change` answers it: the
 * new price from the invoice's day, the price before it and the rise or the fall; the recipes whose
 * cost it changes, before and after, the margins it lowers said under them; the offers that cost
 * less elsewhere, each opening the comparison of the offers of the article.
 */
function PriceChange({ change }: { readonly change: ShownInvoiceLineChange }): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const cheaper = t("purchasing.invoice.cheaper");
  return (
    <>
      <Part title={t("purchasing.invoice.newPrice")} meta={change.fromShown}>
        <div className="invoice-new-price">
          <Figure
            value={change.priceShown}
            {...(change.per === null ? {} : { unit: change.per })}
          />
        </div>
        <Lines>
          <Line
            label={t("purchasing.invoice.before")}
            detail={change.beforeSince}
            value={change.beforeShown}
          />
          <Line
            label={change.changeHeading}
            value={change.change.shown}
            valueTone={rowToneOf(change.change.tone)}
          />
        </Lines>
      </Part>
      <Part title={t("purchasing.invoice.changes")} meta={change.recipesShown}>
        {change.recipes.length === 0 ? null : (
          <Lines>
            {change.recipes.map((recipe) => (
              <Line
                key={recipe.recipeId}
                label={recipe.name}
                detail={recipe.detail}
                before={recipe.before}
                value={recipe.after}
              />
            ))}
          </Lines>
        )}
        {change.marginsSaid.length === 0 ? null : (
          <div className="invoice-said">
            <Callout isCompact>
              {change.marginsSaid.map((sentence) => (
                <p key={sentence}>{sentence}</p>
              ))}
            </Callout>
          </div>
        )}
      </Part>
      {change.cheaper.length === 0 ? null : (
        <Part title={cheaper}>
          <List label={cheaper}>
            {change.cheaper.map((offer) => (
              <ListRow
                key={offer.offerId}
                badge={{ colour: BadgeColour.Slate, icon: TruckIcon, size: BadgeSize.Line }}
                title={offer.supplierName}
                subtitle={offer.said}
              >
                <Button
                  size={ButtonSize.Small}
                  aria-label={t("purchasing.invoice.seeNamed", { supplier: offer.supplierName })}
                  onClick={() => {
                    const chosen = new URLSearchParams({
                      [ComparisonParameter.Offer]: offer.offerId,
                    });
                    void navigate(
                      `${generatePath(Path.OfferComparison, { id: change.articleId })}?${chosen}`,
                    );
                  }}
                >
                  {t("purchasing.invoice.see")}
                </Button>
              </ListRow>
            ))}
          </List>
        </Part>
      )}
    </>
  );
}

/** What a line is asked to do, its refusal said where the person typed what the core refused. */
type LineActions = {
  readonly invoiceId: string;
  readonly line: ShownInvoiceLine;
  readonly onChanged: () => void;
};

/**
 * The quantity, the unit price and the rate of VAT of a line, as the core reads them, each sent
 * to the core once changed (no mockup draws them); read alone once the invoice is recorded.
 */
function LineCorrections({
  invoiceId,
  line,
  read,
  canChange,
  onChanged,
}: LineActions & { readonly read: object; readonly canChange: boolean }): ReactElement {
  const { t } = useTranslation();
  if (!canChange) {
    return (
      <Lines>
        <Line label={t("purchasing.invoice.quantity")} value={line.quantity} />
        <Line label={t("purchasing.invoice.unitPrice")} value={`${line.unitPrice}\u00a0€`} />
        <Line label={t("purchasing.invoice.vatRate")} value={`${line.vatRate}\u00a0%`} />
      </Lines>
    );
  }
  const correct = (correction: { quantity?: string; unitPrice?: string; vatRate?: string }) =>
    desktopApi.correctInvoiceLine(invoiceId, line.id, correction);
  return (
    <FieldGrid columns={FieldGridColumns.Three}>
      <InvoiceSentField
        label={t("purchasing.invoice.quantity")}
        held={line.quantity}
        read={read}
        isFigure
        send={(quantity) => correct({ quantity })}
        onSent={onChanged}
      />
      <InvoiceSentField
        label={t("purchasing.invoice.unitPrice")}
        held={line.unitPrice}
        read={read}
        isFigure
        after="€"
        send={(unitPrice) => correct({ unitPrice })}
        onSent={onChanged}
      />
      <InvoiceSentField
        label={t("purchasing.invoice.vatRate")}
        held={line.vatRate}
        read={read}
        isFigure
        after="%"
        send={(vatRate) => correct({ vatRate })}
        onSent={onChanged}
      />
    </FieldGrid>
  );
}

/** The units a new article is dosed in, as "Se dose en" offers them: grams, pieces, litres. */
const DOSED_IN = ["gram", "piece", "litre"] as const satisfies readonly Unit[];

const isType = (value: string): value is ArticleType =>
  ARTICLE_TYPES.some((type) => type === value);
const isDosedIn = (value: string): value is (typeof DOSED_IN)[number] =>
  DOSED_IN.some((unit) => unit === value);

/** A segmented control under its label, as Prune A's `field` draws it. */
function LabelledSegmented({
  label,
  options,
  value,
  onValueChange,
}: {
  readonly label: string;
  readonly options: readonly { readonly value: string; readonly label: string }[];
  readonly value: string;
  readonly onValueChange: (value: string) => void;
}): ReactElement {
  return (
    <div className="ui-field">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Segmented
        label={label}
        size={SegmentedSize.Small}
        options={options}
        value={value}
        onValueChange={onValueChange}
      />
    </div>
  );
}

/** The pack of the line, typed: its size and its unit. */
type Pack = { readonly size: string; readonly unit: Unit | undefined };

/** The refusals of the core said on the fields of a line to link, or under its actions. */
type LinkRefusal = {
  readonly search?: string;
  readonly name?: string;
  readonly pack?: string;
  readonly form?: string;
};

/** Where a refusal of a link or a creation is said: on the field it names, in the interface's words. */
function refusalOf(t: TFunction, failure: ErrorDto, where: "search" | "form"): LinkRefusal {
  const { field, said } = invoiceRefusalOf(t, failure);
  if (field === "name") {
    return { name: said };
  }
  if (field === "packSize" || field === "packName") {
    return { pack: said };
  }
  return { [where]: said };
}

/**
 * A line to link (`M5-ligne-inconnue`): "Relier à un article" searches the articles of the station
 * and links the line to the one chosen; "Ou le créer" marks the line to create its article, a
 * name, a type and what it is dosed in, with its first offer at the invoice's supplier in the
 * line's pack, whose size the person gives in "Format" since the invoice prints none the core
 * reads; "Laisser la ligne" leaves a line that is no article. The size typed also goes with a link
 * to an article without an offer of that supplier. A refusal is said on its field.
 */
function LineToLink({
  invoiceId,
  line,
  supplierShown,
  onChanged,
}: LineActions & { readonly supplierShown: string | null }): ReactElement {
  const { t } = useTranslation();
  const said = useRefusalSaid();
  const sending = useSending();
  const [search, setSearch] = useState("");
  const [name, setName] = useState("");
  const [type, setType] = useState<ArticleType>("ingredient");
  const [unit, setUnit] = useState<Unit>("gram");
  const [pack, setPack] = useState<Pack>({ size: "", unit: undefined });
  const [refusal, setRefusal] = useState<LinkRefusal>({});
  const [isSending, setIsSending] = useState(false);
  const searched = search.trim();
  const found = useAskedListing(
    () => desktopApi.listArticles({ search, type: null, without: null }),
    { resting: searched, skip: searched === "" },
  );
  const articles = found.answeredFor === searched ? found.listed?.articles : undefined;
  const packSize: TypedQuantity = { value: pack.size, unit: pack.unit ?? unit };

  async function send(call: () => Promise<null>, where: "search" | "form"): Promise<void> {
    if (isSending) {
      return;
    }
    setIsSending(true);
    setRefusal({});
    const answer = await sending(() => sent(() => answerOrError(call())));
    setIsSending(false);
    if ("data" in answer) {
      onChanged();
      return;
    }
    setRefusal(
      "isUnreachable" in answer ? { [where]: said(answer) } : refusalOf(t, answer.failure, where),
    );
  }

  const link = (articleId: string) =>
    send(
      () =>
        desktopApi.linkInvoiceLine(invoiceId, line.id, {
          kind: "article",
          articleId,
          packSize: pack.size.trim() === "" ? null : packSize,
        }),
      "search",
    );

  return (
    <>
      <Part title={t("purchasing.invoice.linkTo")}>
        <div className="invoice-link">
          <SearchField
            label={t("purchasing.invoice.searchArticle")}
            value={search}
            onValueChange={setSearch}
          />
          {articles === undefined ? null : articles.length === 0 ? (
            <p className="invoice-hint">{t("purchasing.invoice.noArticle")}</p>
          ) : (
            <List label={t("purchasing.invoice.linkTo")}>
              {articles.map((article) => (
                <ListRow
                  key={article.id}
                  badge={{ ...badgeOfArticle(article), size: BadgeSize.Line }}
                  title={article.name}
                  subtitle={t(TYPE_SHOWN[article.type].label)}
                  onSelect={() => void link(article.id)}
                />
              ))}
            </List>
          )}
          {refusal.search === undefined ? null : (
            <p className="invoice-hint" role="alert">
              {refusal.search}
            </p>
          )}
        </div>
      </Part>
      <Part title={t("purchasing.invoice.orCreate")}>
        <form
          noValidate
          className="invoice-creation"
          onSubmit={(event) => {
            event.preventDefault();
            void send(
              () =>
                desktopApi.createArticleForInvoiceLine(invoiceId, line.id, {
                  name,
                  type,
                  unit,
                  packSize,
                }),
              "form",
            );
          }}
        >
          <Field
            label={t("purchasing.creation.name")}
            value={name}
            maxLength={LONGEST_NAME}
            onValueChange={setName}
            {...(refusal.name === undefined ? {} : { error: refusal.name })}
          />
          <LabelledSegmented
            label={t("purchasing.creation.type")}
            options={ARTICLE_TYPES.map((each) => ({
              value: each,
              label: t(TYPE_SHOWN[each].label),
            }))}
            value={type}
            onValueChange={(chosen) => isType(chosen) && setType(chosen)}
          />
          <LabelledSegmented
            label={t("purchasing.creation.unit")}
            options={DOSED_IN.map((each) => ({
              value: each,
              label: t(`purchasing.creation.dosedIn.${each}`),
            }))}
            value={unit}
            onValueChange={(chosen) => isDosedIn(chosen) && setUnit(chosen)}
          />
          <Lines>
            <Line
              label={t("purchasing.invoice.firstOffer")}
              {...(supplierShown === null ? {} : { detail: supplierShown })}
            />
          </Lines>
          <PackFormat
            size={pack.size}
            unit={pack.unit ?? unit}
            onSizeChange={(size) => setPack({ ...pack, size })}
            onUnitChange={(chosen) => setPack({ ...pack, unit: chosen })}
            {...(refusal.pack === undefined ? {} : { error: refusal.pack })}
          />
          {refusal.form === undefined ? null : (
            <p className="invoice-hint" role="alert">
              {refusal.form}
            </p>
          )}
          <div className="article-inspector-actions">
            <Button
              disabled={isSending}
              onClick={() =>
                void send(() => desktopApi.leaveInvoiceLine(invoiceId, line.id), "form")
              }
            >
              {t("purchasing.invoice.leave")}
            </Button>
            <Button variant={ButtonVariant.Primary} type="submit" disabled={isSending}>
              {t("purchasing.invoice.createAndLink")}
            </Button>
          </div>
        </form>
      </Part>
    </>
  );
}

/**
 * The inspector of the line selected: for a line whose price changes, its head and what its price
 * changes (`M5-hausse`); then the line as printed and its quantity, unit price and rate of VAT to
 * correct; and for a line to link, its link or its creation (`M5-ligne-inconnue`).
 */
function LineInspector({
  invoice,
  line,
  onChanged,
}: {
  readonly invoice: ShownInvoiceRead;
  readonly line: ShownInvoiceLine;
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const canChange = invoice.fields.canChange;
  const number = invoice.lines.findIndex(({ id }) => id === line.id) + 1;
  // Asked again once the line or the day of its price changed, as the price it gives does.
  const asked = useAskedListing(
    async () => ({ change: await desktopApi.readInvoiceLineChange(invoice.id, line.id) }),
    {
      atOnce: [line.id, line.quantity, line.unitPrice, line.vatRate, invoice.fields.dateShown].join(
        " ",
      ),
      skip: !canChange,
    },
  );
  const change = asked.listed?.change ?? null;
  const isToLink = line.state === "to_link";
  return (
    <div className="article-inspector invoice-inspector">
      {isToLink ? null : <LineHead line={line} />}
      {change === null ? null : <PriceChange change={change} />}
      <Part title={t("purchasing.invoice.line", { number })}>
        <p className="invoice-label">{line.label}</p>
        <LineCorrections
          invoiceId={invoice.id}
          line={line}
          read={invoice}
          canChange={canChange}
          onChanged={onChanged}
        />
      </Part>
      {isToLink && canChange ? (
        <LineToLink
          invoiceId={invoice.id}
          line={line}
          supplierShown={invoice.fields.supplierShown}
          onChanged={onChanged}
        />
      ) : null}
    </div>
  );
}

/**
 * The inspector of an invoice: the file by default (`M5-lecture`), the line selected otherwise,
 * each part read again with the invoice.
 */
export function InvoiceInspector({
  invoice,
  selected,
  onChanged,
}: {
  readonly invoice: ShownInvoiceRead;
  readonly selected: ShownInvoiceLine | undefined;
  readonly onChanged: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const picture = usePicture(invoice.id);
  return (
    <Inspector label={t("purchasing.invoice.inspector")} isFocusable>
      {selected === undefined ? (
        <FileInspector invoiceId={invoice.id} file={invoice.file} picture={picture} />
      ) : (
        <LineInspector key={selected.id} invoice={invoice} line={selected} onChanged={onChanged} />
      )}
    </Inspector>
  );
}
