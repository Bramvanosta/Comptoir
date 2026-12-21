import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  CalloutTone,
  ChevronLeftIcon,
  ChevronRightIcon,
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
import { type ReactElement, type ReactNode, useEffect, useId, useRef, useState } from "react";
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
import { InterpretedMark } from "../photo/draft-step.tsx";
import { LONGEST_NAME, LONGEST_OFFER_NOTE, LONGEST_PACK_NAME } from "../typed-lengths.ts";
import { ARTICLE_TYPES, badgeOfArticle, TYPE_SHOWN } from "./article-types.ts";
import { useCreationBanner } from "./creation-banner.ts";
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

/** A page of the file drawn: what the core answered, and the address of its picture in the page. */
type DrawnPage = { readonly preview: InvoicePreview; readonly address: string };

/** The picture of the page shown of a file, as an address of the page, revoked once not shown. */
type Picture = {
  readonly preview: InvoicePreview | undefined;
  readonly address: string | undefined;
  readonly hasFailed: boolean;
};

/** The address in the page of the picture the core drew. */
function addressOf(preview: InvoicePreview): string {
  const read = atob(preview.base64);
  const bytes = new Uint8Array(read.length);
  for (let index = 0; index < read.length; index += 1) {
    bytes[index] = read.charCodeAt(index);
  }
  return URL.createObjectURL(new Blob([bytes], { type: preview.mediaType }));
}

/**
 * The picture of a page of the file, each page asked once per invoice and kept while its screen is
 * open, so that the file shown again after a line, or a page shown again, is not drawn again;
 * while a page is asked, the page shown before stays. Every address is revoked once the screen
 * is left.
 */
function usePicture(invoiceId: string, page: number): Picture {
  const addresses = useRef<string[]>([]);
  // The page last shown, of its invoice, which stays while another page is asked.
  const lastDrawn = useRef<{ readonly invoiceId: string; readonly page: DrawnPage } | undefined>(
    undefined,
  );
  const [drawn, setDrawn] = useState<{
    readonly invoiceId: string;
    readonly pages: ReadonlyMap<number, DrawnPage>;
  }>({ invoiceId, pages: new Map() });
  const [hasFailed, setHasFailed] = useState(false);
  const held = drawn.invoiceId === invoiceId ? drawn.pages.get(page) : undefined;
  useEffect(
    () => () => {
      for (const address of addresses.current) {
        URL.revokeObjectURL(address);
      }
    },
    [],
  );
  useEffect(() => {
    if (held !== undefined) {
      return;
    }
    let isShown = true;
    desktopApi.readInvoicePreview(invoiceId, page).then(
      (preview) => {
        const address = addressOf(preview);
        addresses.current.push(address);
        if (!isShown) {
          return;
        }
        setHasFailed(false);
        setDrawn((before) => ({
          invoiceId,
          pages: new Map(before.invoiceId === invoiceId ? before.pages : []).set(page, {
            preview,
            address,
          }),
        }));
      },
      () => {
        if (isShown) {
          setHasFailed(true);
        }
      },
    );
    return () => {
      isShown = false;
    };
  }, [invoiceId, page, held]);
  if (held !== undefined) {
    lastDrawn.current = { invoiceId, page: held };
  }
  const before = lastDrawn.current;
  const shown = held ?? (before?.invoiceId === invoiceId ? before.page : undefined);
  return { preview: shown?.preview, address: shown?.address, hasFailed };
}

/**
 * Under the picture of a file of several pages (the preview's pages, an addition of the acceptance
 * of 0.3.0-rc.2): "Page précédente", the page shown of its pages, "1/3" (example), said "Page 1 sur
 * 3" to assistive technology when it changes, and "Page suivante". A button with no page beyond
 * it says it is unavailable and keeps the focus; nothing for a file of one page.
 */
function PageNavigation({
  page,
  pages,
  onPage,
}: {
  readonly page: number;
  readonly pages: number;
  readonly onPage: (page: number) => void;
}): ReactElement | null {
  const { t } = useTranslation();
  if (pages <= 1) {
    return null;
  }
  const hasPrevious = page > 1;
  const hasNext = page < pages;
  return (
    <div className="invoice-pages">
      <Button
        variant={ButtonVariant.Quiet}
        size={ButtonSize.Small}
        isSquare
        aria-label={t("purchasing.invoice.previousPage")}
        aria-disabled={!hasPrevious}
        onClick={() => {
          if (hasPrevious) {
            onPage(page - 1);
          }
        }}
      >
        <ChevronLeftIcon />
      </Button>
      <span className="invoice-pages-at" aria-live="polite">
        <span aria-hidden="true">{t("purchasing.invoice.pageAt", { page, pages })}</span>
        <span className="visually-hidden">
          {t("purchasing.invoice.pageAtSaid", { page, pages })}
        </span>
      </span>
      <Button
        variant={ButtonVariant.Quiet}
        size={ButtonSize.Small}
        isSquare
        aria-label={t("purchasing.invoice.nextPage")}
        aria-disabled={!hasNext}
        onClick={() => {
          if (hasNext) {
            onPage(page + 1);
          }
        }}
      >
        <ChevronRightIcon />
      </Button>
    </div>
  );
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
 * The note under the picture of the file (Recette 0.3.0-rc.2, CPT-23 and CPT-24): when the AI last
 * read it and its pages once the picture is there, "Analysée par l'IA aujourd'hui à 11:02, 2 pages"
 * (example), each part the core's; nothing while neither is known.
 */
function FileNote({
  readShown,
  pagesShown,
}: {
  readonly readShown: string | null;
  readonly pagesShown: string | undefined;
}): ReactNode {
  const { t } = useTranslation();
  const pages = pagesShown === "" ? undefined : pagesShown;
  if (readShown === null && pages === undefined) {
    return null;
  }
  const said =
    readShown !== null && pages !== undefined
      ? t("purchasing.invoice.readAndPages", { read: readShown, pages })
      : (readShown ?? pages);
  return <p className="invoice-file-note">{said}</p>;
}

/**
 * The file of the invoice (`M5-lecture`): its name, the picture of its first page the core made,
 * the note of its last reading and its pages, then "Ouvrir dans Aperçu".
 */
function FileInspector({
  invoiceId,
  file,
  picture,
  onPage,
  isReading,
}: {
  readonly invoiceId: string;
  readonly file: ShownInvoiceFile;
  readonly picture: Picture;
  /** Another page of the file asked. */
  readonly onPage: (page: number) => void;
  /** Its reading is under way: a band of light sweeps down the page (CPT-12). */
  readonly isReading: boolean;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="article-inspector invoice-inspector">
      <Part title={t("purchasing.invoice.file")} meta={file.name}>
        {picture.address === undefined ? null : (
          <div className="invoice-picture-frame">
            <img
              className="invoice-picture"
              // A page is paper in both appearances: its ground the white of the light one.
              data-theme="light"
              src={picture.address}
              alt={t("purchasing.invoice.pictureOf", {
                page: picture.preview?.page ?? 1,
                name: file.name,
              })}
            />
            {isReading ? <span className="invoice-reading-sweep" aria-hidden="true" /> : null}
          </div>
        )}
        {picture.preview === undefined ? null : (
          <PageNavigation
            page={picture.preview.page}
            pages={picture.preview.pages}
            onPage={onPage}
          />
        )}
        {picture.hasFailed ? (
          <p className="invoice-hint">{t("purchasing.invoice.pictureFailed")}</p>
        ) : null}
      </Part>
      <section className="article-inspector-section">
        <FileNote readShown={file.readShown} pagesShown={picture.preview?.pagesShown} />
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

/**
 * A segmented control under its label, as Prune A's `field` draws it, the mark of the reading after
 * the label while the choice is the reading's, and what is asked of it under it, in the warning's
 * tone: a choice none made.
 */
function LabelledSegmented({
  label,
  isMarked = false,
  options,
  value,
  onValueChange,
  asked,
}: {
  readonly label: string;
  readonly isMarked?: boolean;
  readonly options: readonly { readonly value: string; readonly label: string }[];
  readonly value: string;
  readonly onValueChange: (value: string) => void;
  readonly asked?: string;
}): ReactElement {
  return (
    <div className="ui-field">
      <MarkedLabel label={label} isMarked={isMarked} />
      <Segmented
        label={label}
        size={SegmentedSize.Small}
        options={options}
        value={value}
        onValueChange={onValueChange}
      />
      {asked === undefined ? null : (
        <p className="invoice-asked" role="status">
          {asked}
        </p>
      )}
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
  readonly packName?: string;
  readonly note?: string;
  readonly form?: string;
};

/** Where a refusal of a link or a creation is said: on the field it names, in the interface's words. */
function refusalOf(t: TFunction, failure: ErrorDto, where: "search" | "form"): LinkRefusal {
  const { field, said } = invoiceRefusalOf(t, failure);
  if (field === "name") {
    return { name: said };
  }
  if (field === "packSize") {
    return { pack: said };
  }
  if (field === "packName") {
    return { packName: said };
  }
  if (field === "note") {
    return { note: said };
  }
  return { [where]: said };
}

/** The fields of "Ou le créer" a reading proposes, each marked until the person changes it. */
type Proposed = "name" | "type" | "unit" | "packSize" | "packName" | "note";

/** The unit a pack is typed in by default for an article dosed so: grams, pieces or litres. */
const PACK_UNIT_OF: Readonly<Record<(typeof DOSED_IN)[number], Unit>> = {
  gram: "gram",
  piece: "piece",
  litre: "litre",
};

/** What "Ou le créer" starts from: the proposal of the line, empty for a charge or a discount. */
function seeded(line: ShownInvoiceLine) {
  const proposal = line.proposal;
  const isNotAnArticle = proposal?.kind === "charge" || proposal?.kind === "discount";
  const given = isNotAnArticle ? null : proposal;
  const unit = given?.unit ?? null;
  return {
    name: given?.name ?? "",
    type: given?.type ?? null,
    unit: unit !== null && isDosedIn(unit) ? unit : null,
    pack: {
      size: given?.packSize?.value ?? "",
      unit: given?.packSize?.unit,
    } satisfies Pack,
    packName: given?.packName ?? "",
    note: given?.note ?? "",
    interpreted: new Set<Proposed>(
      given === null
        ? []
        : (
            [
              ["name", given.interpreted.name],
              ["type", given.interpreted.type],
              ["unit", given.interpreted.unit],
              ["packSize", given.interpreted.packSize],
              ["packName", given.interpreted.packName],
              ["note", given.interpreted.note],
            ] as const
          )
            .filter(([, isInterpreted]) => isInterpreted)
            .map(([field]) => field),
    ),
  };
}

/**
 * The label of a choice of "Ou le créer", the mark of the reading after it while the value is the
 * reading's, laid out as the label of every field (`labelAfter` of `Field`).
 */
function MarkedLabel({
  label,
  isMarked,
}: {
  readonly label: string;
  readonly isMarked: boolean;
}): ReactElement {
  return (
    <span className="ui-label ui-label-with-after">
      <span aria-hidden="true">{label}</span>
      {isMarked ? <InterpretedMark /> : null}
    </span>
  );
}

/**
 * A text field of "Ou le créer": the field of every form, at its one gap under its label, the mark
 * of the reading after the label while the value is the reading's (CPT-19 of the acceptance of
 * 0.3.0-rc.2).
 */
function MarkedField({
  isMarked,
  ...field
}: {
  readonly label: string;
  readonly isMarked: boolean;
  readonly value: string;
  readonly onValueChange: (value: string) => void;
  readonly maxLength: number;
  readonly placeholder?: string;
  readonly error?: string;
  readonly isWrapping?: boolean;
}): ReactElement {
  return <Field {...field} {...(isMarked ? { labelAfter: <InterpretedMark /> } : {})} />;
}

/**
 * The article on top of "Relier à un article", proposed by the reading of the line: one of the
 * station of its name, without an offer of the supplier ("Déjà dans tes articles"), or the one
 * another line creates ("Créé par la ligne 2"); "Relier" links the line to it, and the offer it
 * gains is said under it with its format.
 */
function ProposedOnTop({
  line,
  isSending,
  onLink,
}: {
  readonly line: ShownInvoiceLine;
  readonly isSending: boolean;
  readonly onLink: () => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const existing = line.proposal?.existingArticle ?? null;
  const created = line.proposal?.createdByLine ?? null;
  if (existing === null && created === null) {
    return null;
  }
  const name = existing?.name ?? created?.name ?? "";
  const badge =
    existing === null
      ? { colour: BadgeColour.Slate, icon: PackageIcon }
      : {
          colour: hueOfIcon(existing.icon, BadgeColour.Slate),
          icon: iconOfKey(existing.icon, PackageIcon),
        };
  return (
    <div className="invoice-proposed">
      <List label={t("purchasing.invoice.linkTo")}>
        <ListRow
          badge={{ ...badge, size: BadgeSize.Line }}
          title={name}
          subtitle={
            existing === null
              ? t("purchasing.invoice.createdByLine", { number: created?.lineNumber ?? 0 })
              : t("purchasing.invoice.alreadyAnArticle")
          }
        >
          <Button
            size={ButtonSize.Small}
            variant={ButtonVariant.Primary}
            disabled={isSending}
            aria-label={t("purchasing.invoice.linkNamed", { article: name })}
            onClick={onLink}
          >
            {t("purchasing.invoice.link")}
          </Button>
        </ListRow>
      </List>
      <p className="invoice-hint">{existing?.said ?? created?.said}</p>
    </div>
  );
}

/**
 * A line its reading takes for a charge (`M5-ligne-inconnue`, CPT-2): said in the part of the
 * line, "Laisser la ligne" beside it.
 */
function ChargeSaid({ invoiceId, line, onChanged }: LineActions): ReactElement {
  const { t } = useTranslation();
  const said = useRefusalSaid();
  const sending = useSending();
  const [isSending, setIsSending] = useState(false);
  const [refused, setRefused] = useState<string | undefined>(undefined);
  const leave = async () => {
    if (isSending) {
      return;
    }
    setIsSending(true);
    const answer = await sending(() =>
      sent(() => answerOrError(desktopApi.leaveInvoiceLine(invoiceId, line.id))),
    );
    setIsSending(false);
    if ("data" in answer) {
      onChanged();
      return;
    }
    setRefused(said(answer));
  };
  return (
    <div className="invoice-said">
      <Callout tone={CalloutTone.Info} isCompact>
        <div className="invoice-charge">
          <span>{t("purchasing.invoice.looksLikeCharges")}</span>
          <Button size={ButtonSize.Small} disabled={isSending} onClick={() => void leave()}>
            {t("purchasing.invoice.leave")}
          </Button>
        </div>
      </Callout>
      {refused === undefined ? null : (
        <p className="invoice-hint" role="alert">
          {refused}
        </p>
      )}
    </div>
  );
}

/**
 * A line to link (`M5-ligne-inconnue`): "Relier à un article" proposes on top the article the
 * reading names, of the station or created by another line, then searches the articles of the
 * station and links the line to the one chosen; "Ou le créer" marks the line to create its
 * article, seeded from what the reading of the line proposed (CPT-2 of the acceptance of
 * 0.3.0-rc.1): a name, a type and what it is dosed in, its first offer at the invoice's supplier
 * in a format and a container, its note; each value the reading interpreted is marked until it is
 * changed. A type and a unit not proposed are chosen before "Créer et relier", which asks them;
 * it alone marks the line, never Return nor ⌘↵ in a field, and its banner offers "Annuler" (CPT-22
 * of the acceptance of 0.3.0-rc.2).
 * "Première offre" says the pack and the price the core gives it. "Laisser la ligne" leaves a line
 * that is no article. A refusal is said on its field.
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
  const showCreated = useCreationBanner();
  const [start] = useState(() => seeded(line));
  const [search, setSearch] = useState("");
  const [name, setName] = useState(start.name);
  const [type, setType] = useState<ArticleType | null>(start.type);
  const [unit, setUnit] = useState<(typeof DOSED_IN)[number] | null>(start.unit);
  const [pack, setPack] = useState<Pack>(start.pack);
  const [packName, setPackName] = useState(start.packName);
  const [note, setNote] = useState(start.note);
  const [marked, setMarked] = useState<ReadonlySet<Proposed>>(start.interpreted);
  const [isAsked, setIsAsked] = useState(false);
  const [refusal, setRefusal] = useState<LinkRefusal>({});
  const [isSending, setIsSending] = useState(false);
  const searched = search.trim();
  const found = useAskedListing(
    () => desktopApi.listArticles({ search, type: null, without: null }),
    { resting: searched, skip: searched === "" },
  );
  const articles = found.answeredFor === searched ? found.listed?.articles : undefined;
  const packUnit: Unit = pack.unit ?? (unit === null ? "gram" : PACK_UNIT_OF[unit]);
  const packSize: TypedQuantity = { value: pack.size, unit: packUnit };
  const isCharge = line.proposal?.kind === "charge";
  const firstOffer = useAskedListing(
    () =>
      desktopApi.readInvoiceLineFirstOffer(invoiceId, line.id, {
        unit: unit ?? "gram",
        packSize,
        packName: packName.trim() === "" ? null : packName,
      }),
    { resting: [unit, pack.size, packUnit, packName].join(" "), skip: pack.size.trim() === "" },
  );
  const offerShown = pack.size.trim() === "" ? undefined : firstOffer.listed;
  const changed = (field: Proposed) =>
    setMarked((before) => new Set([...before].filter((each) => each !== field)));
  const isMarked = (field: Proposed) => marked.has(field);
  const typeAsked = type === null && (isAsked || start.interpreted.size > 0);
  const unitAsked = unit === null && isAsked;

  async function send(
    call: () => Promise<null>,
    where: "search" | "form",
    taken?: () => void,
  ): Promise<void> {
    if (isSending) {
      return;
    }
    setIsSending(true);
    setRefusal({});
    const answer = await sending(() => sent(() => answerOrError(call())));
    setIsSending(false);
    if ("data" in answer) {
      taken?.();
      onChanged();
      return;
    }
    setRefusal(
      "isUnreachable" in answer ? { [where]: said(answer) } : refusalOf(t, answer.failure, where),
    );
  }

  const link = (articleId: string, size: TypedQuantity | null) =>
    send(
      () =>
        desktopApi.linkInvoiceLine(invoiceId, line.id, {
          kind: "article",
          articleId,
          packSize: size ?? (pack.size.trim() === "" ? null : packSize),
        }),
      "search",
    );

  const linkProposed = () => {
    const existing = line.proposal?.existingArticle ?? null;
    if (existing !== null) {
      void link(existing.articleId, existing.packSize);
      return;
    }
    const created = line.proposal?.createdByLine ?? null;
    if (created !== null) {
      void send(
        () =>
          desktopApi.createArticleForInvoiceLine(invoiceId, line.id, {
            name: created.name,
            type: created.type,
            unit: created.unit,
            packSize: created.packSize,
            packName: created.packName ?? "",
            note: created.note ?? "",
          }),
        "search",
      );
    }
  };

  const create = () => {
    if (type === null || unit === null) {
      setIsAsked(true);
      return;
    }
    void send(
      () =>
        desktopApi.createArticleForInvoiceLine(invoiceId, line.id, {
          name,
          type,
          unit,
          packSize,
          packName,
          note,
        }),
      "form",
      () => showCreated(invoiceId, line.id, name),
    );
  };

  return (
    <>
      <Part title={t("purchasing.invoice.linkTo")}>
        <div className="invoice-link">
          <ProposedOnTop line={line} isSending={isSending} onLink={linkProposed} />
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
                  onSelect={() => void link(article.id, null)}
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
        {/* No form: neither Return nor ⌘↵ in a field creates the article, "Créer et relier"
            alone does, and its banner offers "Annuler" (CPT-22 of the acceptance of 0.3.0-rc.2). */}
        <div className="invoice-creation">
          {start.interpreted.size === 0 ? null : (
            <p className="invoice-interpreted">
              <InterpretedMark />
              <span>{t("purchasing.invoice.interpretedFromTheLine")}</span>
            </p>
          )}
          <MarkedField
            label={t("purchasing.creation.name")}
            isMarked={isMarked("name")}
            value={name}
            maxLength={LONGEST_NAME}
            placeholder={t("purchasing.article.name")}
            onValueChange={(typed) => {
              setName(typed);
              changed("name");
            }}
            {...(refusal.name === undefined ? {} : { error: refusal.name })}
          />
          <LabelledSegmented
            label={t("purchasing.creation.type")}
            isMarked={isMarked("type")}
            options={ARTICLE_TYPES.map((each) => ({
              value: each,
              label: t(TYPE_SHOWN[each].label),
            }))}
            value={type ?? ""}
            onValueChange={(chosen) => {
              if (isType(chosen)) {
                setType(chosen);
                changed("type");
              }
            }}
            {...(typeAsked ? { asked: t("purchasing.invoice.chooseType") } : {})}
          />
          <LabelledSegmented
            label={t("purchasing.creation.unit")}
            isMarked={isMarked("unit")}
            options={DOSED_IN.map((each) => ({
              value: each,
              label: t(`purchasing.creation.dosedIn.${each}`),
            }))}
            value={unit ?? ""}
            onValueChange={(chosen) => {
              if (isDosedIn(chosen)) {
                setUnit(chosen);
                changed("unit");
              }
            }}
            {...(unitAsked ? { asked: t("purchasing.invoice.chooseUnit") } : {})}
          />
          <div className="invoice-pack">
            <PackFormat
              size={pack.size}
              unit={packUnit}
              labelAfter={isMarked("packSize") ? <InterpretedMark /> : null}
              onSizeChange={(size) => {
                setPack({ ...pack, size });
                changed("packSize");
              }}
              onUnitChange={(chosen) => {
                setPack({ ...pack, unit: chosen });
                changed("packSize");
              }}
              {...(refusal.pack === undefined ? {} : { error: refusal.pack })}
            />
            <MarkedField
              label={t("purchasing.article.packName")}
              isMarked={isMarked("packName")}
              value={packName}
              maxLength={LONGEST_PACK_NAME}
              placeholder={t("purchasing.invoice.packNamePlaceholder")}
              onValueChange={(typed) => {
                setPackName(typed);
                changed("packName");
              }}
              {...(refusal.packName === undefined ? {} : { error: refusal.packName })}
            />
          </div>
          {start.note === "" && note === "" ? null : (
            <MarkedField
              label={t("purchasing.invoice.offerNote")}
              isMarked={isMarked("note")}
              value={note}
              maxLength={LONGEST_OFFER_NOTE}
              isWrapping
              onValueChange={(typed) => {
                setNote(typed);
                changed("note");
              }}
              {...(refusal.note === undefined ? {} : { error: refusal.note })}
            />
          )}
          <Lines>
            <Line
              label={t("purchasing.invoice.firstOffer")}
              {...(supplierShown === null
                ? {}
                : {
                    detail:
                      offerShown?.packShown == null
                        ? supplierShown
                        : `${supplierShown}, ${offerShown.packShown}`,
                  })}
              {...(offerShown?.priceShown == null ? {} : { value: offerShown.priceShown })}
            />
          </Lines>
          {refusal.form === undefined ? null : (
            <p className="invoice-hint" role="alert">
              {refusal.form}
            </p>
          )}
          <div className="article-inspector-actions">
            {isCharge ? null : (
              <Button
                disabled={isSending}
                onClick={() =>
                  void send(() => desktopApi.leaveInvoiceLine(invoiceId, line.id), "form")
                }
              >
                {t("purchasing.invoice.leave")}
              </Button>
            )}
            <Button variant={ButtonVariant.Primary} disabled={isSending} onClick={create}>
              {t("purchasing.invoice.createAndLink")}
            </Button>
          </div>
        </div>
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
        {isToLink && canChange && line.proposal?.kind === "charge" ? (
          <ChargeSaid invoiceId={invoice.id} line={line} onChanged={onChanged} />
        ) : null}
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
  // The page of the file shown, the first for another invoice.
  const [asked, setAsked] = useState({ invoiceId: invoice.id, page: 1 });
  const page = asked.invoiceId === invoice.id ? asked.page : 1;
  const picture = usePicture(invoice.id, page);
  return (
    <Inspector label={t("purchasing.invoice.inspector")} isFocusable>
      {selected === undefined ? (
        <FileInspector
          invoiceId={invoice.id}
          file={invoice.file}
          picture={picture}
          onPage={(chosen) => setAsked({ invoiceId: invoice.id, page: chosen })}
          isReading={invoice.state === "to_read"}
        />
      ) : (
        <LineInspector key={selected.id} invoice={invoice} line={selected} onChanged={onChanged} />
      )}
    </Inspector>
  );
}
