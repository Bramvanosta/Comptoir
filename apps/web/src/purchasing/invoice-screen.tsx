import {
  BadgeColour,
  BadgeSize,
  Button,
  ButtonVariant,
  Callout,
  Change,
  ChangeTone,
  Content,
  EllipsisIcon,
  Line,
  Lines,
  List,
  ListRow,
  Menu,
  MenuItemTone,
  Panel,
  Rate,
  RateTone,
  ReceiptIcon,
  RowTone,
  Section,
  SectionHeader,
  Sheet,
  SheetActions,
  SheetRole,
  SheetWidth,
  Split,
  Tag,
  Text,
  TextTone,
  Trash2Icon,
  TriggerLook,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate, useParams } from "react-router";
import type {
  ShownInvoiceFields,
  ShownInvoiceLine,
  ShownInvoiceLinePrice,
  ShownInvoiceRead,
  Tone,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { Path } from "../routes/paths.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { badgeOfLine, InvoiceInspector, rowToneOf } from "./invoice-inspector.tsx";
import { stateOfARecording } from "./invoice-recorded.ts";
import {
  InvoiceSends,
  InvoiceSentField,
  useRefusalSaid,
  useSending,
} from "./invoice-sent-field.tsx";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { ReadingUnderWay } from "./reading-under-way.tsx";
import { useRecordingBanner } from "./recording-banner.ts";
import { SupplierCreationSheet } from "./supplier-creation-sheet.tsx";
import "./invoice.css";

/** The entries of the menu "…" of an invoice. */
const Action = { Open: "open", Discard: "discard" } as const;

/** The entry of the pop-up of the supplier that creates one, last. */
const NEW_SUPPLIER = "";

/** The entry of the pop-up that creates the supplier the reading read, first. */
const SUPPLIER_READ = "read";

/** The tone of a change of price, from a tone of the core. */
function changeToneOf(tone: Tone): ChangeTone {
  return tone === "bad" ? ChangeTone.Bad : tone === "good" ? ChangeTone.Good : ChangeTone.Plain;
}

/** The tone of a rate, from a tone of the core. */
function rateToneOf(tone: Tone): RateTone {
  return tone === "bad" ? RateTone.Bad : tone === "good" ? RateTone.Good : RateTone.Plain;
}

/**
 * What the right of a line shows, as the core says it: the price before and after, a rate, a tag
 * and a figure, or, for a line to link, "Relier", drawn as the mockup draws it: the row it is in
 * is the control that opens what links it, in the inspector.
 */
function PriceOfALine({ price }: { readonly price: ShownInvoiceLinePrice }): ReactNode {
  const { t } = useTranslation();
  if (price.kind === "change") {
    return <Change before={price.before} after={price.after} tone={changeToneOf(price.tone)} />;
  }
  if (price.kind === "rate") {
    return <Rate tone={rateToneOf(price.tone)}>{price.shown}</Rate>;
  }
  if (price.kind === "tagged") {
    return (
      <>
        <Tag>{price.tag}</Tag>
        <b className="invoice-line-figure">{price.shown}</b>
      </>
    );
  }
  return (
    <span className="ui-button" data-variant="secondary" data-size="small" aria-hidden="true">
      {t("purchasing.invoice.toLink")}
    </span>
  );
}

/** The rows that stand in for the lines of an invoice while its reading is under way, by key. */
const LINES_WHILE_READING = ["first", "second", "third", "fourth"] as const;

/**
 * The lines of an invoice whose reading is under way (Recette 0.3.0-rc.1, CPT-12): rows drawn as
 * bars where the badge, the label and the price will be, hidden from assistive technology, which
 * the subtitle tells that the reading is under way.
 */
function LinesBeingRead(): ReactElement {
  return (
    <div className="invoice-lines-being-read" aria-hidden="true">
      {LINES_WHILE_READING.map((key) => (
        <div key={key} className="invoice-line-being-read">
          <span className="invoice-bar-badge" />
          <span className="invoice-bars">
            <span className="invoice-bar" />
            <span className="invoice-bar" />
          </span>
          <span className="invoice-bar invoice-bar-price" />
        </div>
      ))}
    </div>
  );
}

/**
 * The lines of the invoice in its order, each as the core says it, a line to link or refused
 * flagged with what the core says on it; a row selects its line in the inspector, and selected
 * again gives the inspector back to the file. Then the total of the lines and its check. While the
 * reading is under way, rows that stand in for the lines, and no total.
 */
function InvoiceLines({
  invoice,
  selected,
  onSelect,
}: {
  readonly invoice: ShownInvoiceRead;
  readonly selected: string | undefined;
  readonly onSelect: (line: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("purchasing.invoice.lines");
  const { total } = invoice;
  if (invoice.state === "to_read") {
    return (
      <Section>
        <SectionHeader title={title} />
        <LinesBeingRead />
      </Section>
    );
  }
  const isRead = invoice.state === "to_review" || invoice.state === "recorded";
  return (
    <Section>
      <SectionHeader title={title} meta={invoice.linesMeta} />
      {invoice.lines.length === 0 && isRead ? (
        // A reading that gave no line, once it is done (acceptance of 0.3.0-rc.2, CPT-29).
        <Text tone={TextTone.Muted}>{t("purchasing.invoice.noLine")}</Text>
      ) : null}
      {invoice.lines.length === 0 ? null : (
        <List label={title}>
          {invoice.lines.map((line) => (
            <ListRow
              key={line.id}
              badge={{ ...badgeOfLine(line), size: BadgeSize.Line }}
              title={line.title}
              subtitle={line.said === null ? line.subtitle : `${line.subtitle}\n${line.said}`}
              subtitleTone={
                line.subtitleWarns || (line.flagged && !line.proposed)
                  ? RowTone.Warn
                  : RowTone.Plain
              }
              isWrapped
              isFlagged={line.flagged && line.id !== selected}
              isSelected={line.id === selected}
              onSelect={() => onSelect(line.id === selected ? undefined : line.id)}
            >
              <span className="invoice-line-quantity">{line.quantityShown}</span>
              <PriceOfALine price={line.price} />
            </ListRow>
          ))}
        </List>
      )}
      <div className="invoice-total">
        <Lines>
          <Line
            label={total.heading}
            detail={total.checked.shown}
            detailTone={rowToneOf(total.checked.tone)}
            {...(total.shown === null ? {} : { value: total.shown })}
          />
        </Lines>
      </div>
    </Section>
  );
}

/**
 * The supplier of the invoice in a pop-up of macOS: every supplier of the station in the order the
 * core lists them, the invoice's checked, then "Nouveau fournisseur", which opens the sheet of a
 * new supplier the invoice then takes (decided by Bram on 2026-12-18, "The choices of the tickets of
 * M5", 10). Each choice is sent to the core, which matches the lines again. An invoice without a
 * supplier whose reading read one the station does not have proposes it first, "Créer « Crèmerie
 * exemple »" (example), which opens the same sheet on the name read, selected, to keep or to change;
 * created, the invoice takes it (decided by Bram on 2026-12-21, "The supplier an invoice names",
 * renamed before it is created at the acceptance of 0.3.0-rc.3, CPT-28).
 */
function SupplierPopUp({
  invoiceId,
  fields,
  onChanged,
  onRefused,
}: {
  readonly invoiceId: string;
  readonly fields: ShownInvoiceFields;
  readonly onChanged: () => void;
  readonly onRefused: (said: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const said = useRefusalSaid();
  const sending = useSending();
  const suppliers = useAskedListing(() => desktopApi.listSuppliers());
  const [isCreating, setIsCreating] = useState(false);
  // The name the sheet opens on: the supplier read, or none for "Nouveau fournisseur".
  const [nameRead, setNameRead] = useState<string | undefined>(undefined);
  const trigger = useRef<HTMLElement>(null);
  const label = t("purchasing.invoice.supplier");
  const shown = fields.supplierShown ?? t("purchasing.invoice.chooseSupplier");

  async function choose(supplierId: string): Promise<void> {
    const answer = await sending(() =>
      sent(() => answerOrError(desktopApi.changeInvoice(invoiceId, { supplierId }))),
    );
    if ("data" in answer) {
      onChanged();
      return;
    }
    onRefused(said(answer));
  }

  const listed = suppliers.listed?.suppliers;
  // The core says which name read no supplier of the station has (acceptance of 0.3.0-rc.2, CPT-28).
  const read = fields.supplierToCreate;
  const canCreateRead = read !== null && listed !== undefined;
  return (
    <div className="ui-field">
      <span className="ui-label" aria-hidden="true">
        {label}
      </span>
      <Menu
        triggerRef={trigger}
        trigger={{
          look: TriggerLook.PopUp,
          label: shown,
          name: t("purchasing.invoice.supplierNamed", { supplier: shown }),
        }}
        items={[
          ...(canCreateRead
            ? [
                {
                  value: SUPPLIER_READ,
                  label: t("purchasing.invoice.createSupplierRead", { supplier: read }),
                },
              ]
            : []),
          ...(listed ?? []).map((supplier, at) => ({
            value: supplier.id,
            label: supplier.name,
            isChecked: supplier.id === fields.supplierId,
            ...(canCreateRead && at === 0 ? { isSeparated: true } : {}),
          })),
          { value: NEW_SUPPLIER, label: t("purchasing.invoice.newSupplier"), isSeparated: true },
        ]}
        onChoose={(value) => {
          if (value === SUPPLIER_READ && read !== null) {
            setNameRead(read);
            setIsCreating(true);
          } else if (value === NEW_SUPPLIER) {
            setNameRead(undefined);
            setIsCreating(true);
          } else if (value !== fields.supplierId) {
            void choose(value);
          }
        }}
      />
      <SupplierCreationSheet
        isOpen={isCreating}
        onOpenChange={setIsCreating}
        opener={trigger}
        {...(nameRead === undefined ? {} : { nameRead })}
        onCreated={(supplier) => {
          suppliers.readAgain();
          void choose(supplier.id);
        }}
      />
    </div>
  );
}

/** A field of an invoice recorded: its label over its value, which nothing types. */
function FieldRead({ label, value }: { readonly label: string; readonly value: string }) {
  return (
    <div className="invoice-field-read">
      <span className="ui-label">{label}</span>
      <p>{value}</p>
    </div>
  );
}

/**
 * A field of an invoice whose reading is under way (acceptance of 0.3.0-rc.3, CPT-12): its label
 * over a bar where its value will be, drawn as the rows that stand in for the lines, hidden from
 * assistive technology, which the subtitle tells that the reading is under way.
 */
function FieldBeingRead({ label }: { readonly label: string }): ReactElement {
  return (
    <div className="invoice-field-read">
      <span className="ui-label">{label}</span>
      <span className="invoice-field-being-read" aria-hidden="true" />
    </div>
  );
}

/**
 * "La facture" (`M5-lecture`): the supplier, the number, the day prices count from, typed in French
 * as every day, and the amount under the core's heading ("Montant HT", "Montant" at a venue not
 * subject to VAT), each change sent to the core, which matches the lines again; read alone once
 * the invoice is recorded, and a bar in place of each value while its reading is under way.
 */
function InvoiceFields({
  invoice,
  onChanged,
  onRefused,
}: {
  readonly invoice: ShownInvoiceRead;
  readonly onChanged: () => void;
  readonly onRefused: (said: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { fields } = invoice;
  const change = (given: { number?: string; date?: string; amount?: string }) =>
    desktopApi.changeInvoice(invoice.id, given);
  return (
    <Section>
      <SectionHeader title={t("purchasing.invoice.fields")} />
      <Panel>
        <div className="invoice-fields">
          {invoice.state === "to_read" ? (
            <>
              <FieldBeingRead label={t("purchasing.invoice.supplier")} />
              <FieldBeingRead label={t("purchasing.invoice.number")} />
              <FieldBeingRead label={t("purchasing.invoice.date")} />
              <FieldBeingRead label={fields.amountHeading} />
            </>
          ) : fields.canChange ? (
            <>
              <SupplierPopUp
                invoiceId={invoice.id}
                fields={fields}
                onChanged={onChanged}
                onRefused={onRefused}
              />
              <InvoiceSentField
                label={t("purchasing.invoice.number")}
                held={fields.number}
                read={invoice}
                send={(number) => change({ number })}
                onSent={onChanged}
              />
              <InvoiceSentField
                label={t("purchasing.invoice.date")}
                held={fields.dateShown}
                read={invoice}
                send={(date) => change({ date })}
                onSent={onChanged}
              />
              <InvoiceSentField
                label={fields.amountHeading}
                held={fields.amountShown}
                read={invoice}
                isFigure
                send={(amount) => change({ amount })}
                onSent={onChanged}
              />
            </>
          ) : (
            <>
              <FieldRead
                label={t("purchasing.invoice.supplier")}
                value={fields.supplierShown ?? fields.supplierWritten ?? ""}
              />
              <FieldRead label={t("purchasing.invoice.number")} value={fields.number} />
              <FieldRead label={t("purchasing.invoice.date")} value={fields.dateShown} />
              <FieldRead label={fields.amountHeading} value={fields.amountShown} />
            </>
          )}
        </div>
      </Panel>
    </Section>
  );
}

/**
 * The menu "…" of an invoice (decided by Bram on 2026-12-18, "The choices of the tickets of M5",
 * 15): "Ouvrir dans Aperçu", and for an invoice not recorded "Supprimer la facture", which asks
 * first and then discards the invoice with its file, Factures opening; a recorded invoice is undone
 * from the journal, never deleted.
 */
function InvoiceMenu({
  invoice,
  onRefused,
}: {
  readonly invoice: ShownInvoiceRead;
  readonly onRefused: (said: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const said = useRefusalSaid();
  const [isAsking, setIsAsking] = useState(false);
  const trigger = useRef<HTMLElement>(null);
  const canDiscard = invoice.state !== "recorded";

  async function discard(): Promise<void> {
    setIsAsking(false);
    const answer = await sent(() => answerOrError(desktopApi.discardInvoice(invoice.id)));
    if ("data" in answer) {
      void navigate(Path.Invoices, { replace: true });
      return;
    }
    onRefused(said(answer));
  }

  return (
    <>
      <Menu
        triggerRef={trigger}
        trigger={{
          label: t("purchasing.invoice.actions"),
          icon: EllipsisIcon,
          isLabelHidden: true,
        }}
        items={[
          { value: Action.Open, label: t("purchasing.invoice.openInPreview") },
          ...(canDiscard
            ? [
                {
                  value: Action.Discard,
                  label: t("purchasing.invoice.discard"),
                  tone: MenuItemTone.Danger,
                  isSeparated: true,
                },
              ]
            : []),
        ]}
        onChoose={(value) => {
          if (value === Action.Open) {
            void desktopApi.openInvoiceFile(invoice.id).catch(() => undefined);
          } else {
            setIsAsking(true);
          }
        }}
      />
      {canDiscard ? (
        <Sheet
          title={t("purchasing.invoice.discardAsked")}
          text={t("purchasing.invoice.discardSaid")}
          badge={{ colour: BadgeColour.Red, icon: Trash2Icon }}
          role={SheetRole.AlertDialog}
          width={SheetWidth.Confirmation}
          open={isAsking}
          onOpenChange={setIsAsking}
          opener={trigger}
        >
          <SheetActions>
            <Button variant={ButtonVariant.Secondary} onClick={() => setIsAsking(false)}>
              {t("purchasing.invoice.cancel")}
            </Button>
            <Button variant={ButtonVariant.Danger} onClick={() => void discard()}>
              {t("purchasing.invoice.discardConfirm")}
            </Button>
          </SheetActions>
        </Sheet>
      ) : null}
    </>
  );
}

/**
 * The primary button with the core's count ("Enregistrer 1 prix"), unavailable while the core says
 * the invoice does not record, its help saying why (decided by Bram on 2026-12-18, "The choices of
 * the tickets of M5", 5). Pressed, it records the invoice and opens Articles on the first article
 * whose price it wrote, carrying the recording for its banner (CPT-29.8).
 */
function RecordButton({
  invoice,
  isSending,
  onRefused,
}: {
  readonly invoice: ShownInvoiceRead;
  /** A change of the invoice is sent and not answered yet: the button waits for it. */
  readonly isSending: boolean;
  readonly onRefused: (said: string) => void;
}): ReactElement {
  const navigate = useNavigate();
  const showTheBanner = useRecordingBanner();
  const said = useRefusalSaid();
  const helpId = useId();
  const [isRecording, setIsRecording] = useState(false);

  async function record(): Promise<void> {
    if (isSending) {
      return;
    }
    setIsRecording(true);
    const answer = await sent(() => answerOrError(desktopApi.recordInvoice(invoice.id)));
    setIsRecording(false);
    if ("data" in answer) {
      const recording = answer.data;
      const opened =
        recording.articleId === null
          ? Path.Purchasing
          : generatePath(Path.Article, { id: recording.articleId });
      showTheBanner(recording, opened);
      void navigate(opened, { state: stateOfARecording(recording) });
      return;
    }
    onRefused(said(answer));
  }

  const help = invoice.recordHelp;
  return (
    <>
      <Button
        variant={ButtonVariant.Primary}
        disabled={!invoice.canRecord || isRecording || isSending}
        {...(help === null ? {} : { title: help, "aria-describedby": helpId })}
        onClick={() => void record()}
      >
        {invoice.recordShown}
      </Button>
      {help === null ? null : (
        <span id={helpId} className="visually-hidden">
          {help}
        </span>
      )}
    </>
  );
}

/**
 * The screen of an invoice read (`M5-lecture`, `M5-ligne-inconnue`, `M5-hausse`), at its own path
 * under Factures: the toolbar with the history, the receipt, the core's title and subtitle, the
 * menu "…" and the button that records; "La facture" and its fields, "Lignes" and the total; the
 * inspector of the file, or of the line selected. Every figure and sentence is the core's
 * (`read_invoice`), read again after each change and once the database changed; nothing is written
 * to the purchases before the button is pressed. A recorded invoice opens on the same screen
 * without a field to type nor the button.
 */
export function InvoiceScreen(): ReactElement {
  const { t } = useTranslation();
  const { id = "" } = useParams();
  const asked = useAskedListing(() => desktopApi.readInvoice(id), { atOnce: id });
  const invoice = asked.listed;
  const [selected, setSelected] = useState<string | undefined>(undefined);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  usePurchasingInTheSidebar(PurchasingSubEntry.Invoices, {
    isAsked: true,
    counted: invoice === undefined ? "" : `${invoice.state} ${invoice.subtitle}`,
  });

  if (invoice === undefined) {
    return (
      <>
        <ScreenToolbar title={t("purchasing.invoices.invoice")} isReachedFromAList />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("purchasing.invoice.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const changed = () => {
    setRefusal(undefined);
    asked.readAgain();
  };
  const line: ShownInvoiceLine | undefined = invoice.lines.find(({ id: one }) => one === selected);
  return (
    <InvoiceSends>
      {(sending) => (
        <>
          <ScreenToolbar
            title={invoice.title}
            subtitle={
              invoice.state === "to_read" ? (
                <ReadingUnderWay said={invoice.subtitle} />
              ) : (
                invoice.subtitle
              )
            }
            isReachedFromAList
            badge={{ colour: BadgeColour.Slate, icon: ReceiptIcon }}
          >
            <InvoiceMenu invoice={invoice} onRefused={setRefusal} />
            {invoice.state === "recorded" ? null : (
              <RecordButton invoice={invoice} isSending={sending > 0} onRefused={setRefusal} />
            )}
          </ScreenToolbar>
          <Split>
            <Content>
              {refusal === undefined ? null : (
                <div className="invoice-refused">
                  <Callout>
                    <p>{refusal}</p>
                  </Callout>
                </div>
              )}
              <InvoiceFields invoice={invoice} onChanged={changed} onRefused={setRefusal} />
              <InvoiceLines invoice={invoice} selected={line?.id} onSelect={setSelected} />
            </Content>
            <InvoiceInspector invoice={invoice} selected={line} onChanged={changed} />
          </Split>
        </>
      )}
    </InvoiceSends>
  );
}
