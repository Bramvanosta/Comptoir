import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  ButtonVariant,
  Callout,
  CameraIcon,
  ColumnAlign,
  Menu,
  NameCell,
  Rate,
  RateTone,
  ReceiptIcon,
  Table,
  Text,
  TextCell,
  TextTone,
  TriggerLook,
} from "@comptoir/ui";
import {
  type ReactElement,
  type ReactNode,
  useEffect,
  useEffectEvent,
  useRef,
  useState,
} from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useNavigate } from "react-router";
import type {
  InvoiceFileGiven,
  ShownInvoice,
  ShownInvoiceState,
  ShownInvoices,
  ShownSupplier,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { EmptyList } from "../listing/empty-list.tsx";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { base64Of, carriesAFile, filesIn, transferOf } from "../photo/photo-files.ts";
import { Path } from "../routes/paths.ts";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { ReadingUnderWay } from "./reading-under-way.tsx";
import "./invoices.css";

/**
 * How often the list is read again while an invoice is read, in milliseconds: the reading ends in
 * the core, off the window, and the list shows it once read again.
 */
const READ_AGAIN_WHILE_READING_MS = 1000;

/** The states of an invoice whose file is not read yet: its row is grey, and says so under its title. */
const NOT_READ_YET: ReadonlySet<ShownInvoiceState> = new Set([
  "to_read",
  "waiting_for_the_network",
  "failed",
]);

/**
 * The badge of an invoice, as `M5-factures` draws it: the receipt on slate once read; before, grey,
 * the camera of a photo or the receipt of a PDF.
 */
function badgeOf(invoice: ShownInvoice) {
  if (!NOT_READ_YET.has(invoice.state)) {
    return { colour: BadgeColour.Slate, icon: ReceiptIcon };
  }
  return { colour: BadgeColour.Grey, icon: invoice.isAPhoto ? CameraIcon : ReceiptIcon };
}

/**
 * What the state of an invoice says, in the core's words: after the spinner while it is read,
 * muted once recorded, in the warning tone while it waits for the network or is to review, in the
 * bad tone when its reading failed, with what the person can do under it and "Réessayer" for a
 * reading that can be asked again.
 */
function StateCell({
  invoice,
  onRetry,
}: {
  readonly invoice: ShownInvoice;
  readonly onRetry: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const said: Readonly<Record<ShownInvoiceState, ReactNode>> = {
    to_read: <TextCell text={<ReadingUnderWay said={invoice.stateShown} />} />,
    waiting_for_the_network: <Rate tone={RateTone.Warn}>{invoice.stateShown}</Rate>,
    failed: <Rate tone={RateTone.Bad}>{invoice.stateShown}</Rate>,
    to_review: <Rate tone={RateTone.Warn}>{invoice.stateShown}</Rate>,
    recorded: <TextCell text={invoice.stateShown} isMuted />,
  };
  return (
    <span className="invoices-state">
      <span className="invoices-state-said">
        {said[invoice.state]}
        {invoice.hintShown === null ? null : (
          <small className="invoices-state-hint">{invoice.hintShown}</small>
        )}
      </span>
      {invoice.canRetry ? (
        <Button
          size={ButtonSize.Small}
          aria-label={t("purchasing.invoices.retryNamed", { title: invoice.title })}
          onClick={(event) => {
            // The row under it opens its invoice: the press is the button's alone.
            event.stopPropagation();
            onRetry();
          }}
        >
          {t("purchasing.invoices.retry")}
        </Button>
      ) : null}
    </span>
  );
}

/** The badges of a station without an invoice: a PDF read, a photo not read yet. */
const MARKS_OF_THE_INVOICES = [
  { colour: BadgeColour.Slate, icon: ReceiptIcon },
  { colour: BadgeColour.Grey, icon: CameraIcon },
];

/**
 * What the list shows of the invoices the filter keeps: their table; none at all, the empty state
 * whose "Lire une facture" opens the open panel as the toolbar's does; none kept by a supplier or a
 * search, a sentence in place of the table (acceptance of 0.3.0-rc.2, CPT-29).
 */
function InvoicesShown({
  invoices,
  isFiltered,
  onRead,
  onRetry,
}: {
  readonly invoices: ShownInvoices;
  readonly isFiltered: boolean;
  readonly onRead: () => void;
  readonly onRetry: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  if (invoices.invoices.length > 0) {
    return <InvoicesTable invoices={invoices} onRetry={onRetry} />;
  }
  if (isFiltered) {
    return <Text tone={TextTone.Muted}>{t("purchasing.invoices.noMatch")}</Text>;
  }
  return (
    <EmptyList
      marks={MARKS_OF_THE_INVOICES}
      title={t("purchasing.invoices.empty.title")}
      text={t("purchasing.invoices.empty.text")}
      action={{ label: t("purchasing.invoices.read"), icon: ReceiptIcon, onAct: onRead }}
    />
  );
}

/** The invoices of the filter, a row each in the core's order, a row opening its invoice. */
function InvoicesTable({
  invoices,
  onRetry,
}: {
  readonly invoices: ShownInvoices;
  readonly onRetry: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const end = ColumnAlign.End;
  return (
    <Table
      label={t("purchasing.invoices.title")}
      onOpen={(id) => void navigate(generatePath(Path.Invoice, { id }))}
      columns={[
        { label: t("purchasing.invoices.invoice") },
        { label: t("purchasing.invoices.date") },
        { label: t("purchasing.invoices.lines"), align: end },
        { label: invoices.amountHeading, align: end },
        { label: t("purchasing.invoices.state") },
      ]}
      rows={invoices.invoices.map((invoice) => {
        const subtitle =
          invoice.supplierShown ??
          (NOT_READ_YET.has(invoice.state) ? t("purchasing.invoices.notReadYet") : undefined);
        return {
          id: invoice.id,
          isFlagged: invoice.state === "to_review",
          cells: [
            <NameCell
              key="name"
              badge={badgeOf(invoice)}
              title={invoice.title}
              {...(subtitle === undefined ? {} : { subtitle })}
            />,
            <TextCell key="date" text={invoice.dateShown ?? ""} />,
            <TextCell key="lines" text={invoice.linesShown ?? ""} />,
            <TextCell key="amount" text={invoice.amountShown ?? ""} />,
            <StateCell key="state" invoice={invoice} onRetry={() => onRetry(invoice.id)} />,
          ],
        };
      })}
    />
  );
}

/**
 * The suppliers whose invoices the list keeps, as a pop-up of macOS: every supplier first, then
 * each supplier in the order the core lists them, the one kept checked.
 */
function SupplierPopUp({
  suppliers,
  kept,
  onKeep,
}: {
  readonly suppliers: readonly ShownSupplier[];
  readonly kept: string | null;
  readonly onKeep: (supplierId: string | null) => void;
}): ReactElement {
  const { t } = useTranslation();
  const every = t("purchasing.invoices.allSuppliers");
  const keptName = suppliers.find((supplier) => supplier.id === kept)?.name;
  return (
    <Menu
      trigger={{
        look: TriggerLook.PopUp,
        label: keptName ?? every,
        name:
          keptName === undefined
            ? t("purchasing.invoices.allSuppliersNamed")
            : t("purchasing.invoices.supplierNamed", { supplier: keptName }),
      }}
      items={[
        { value: "", label: every, isChecked: kept === null },
        ...suppliers.map((supplier, index) => ({
          value: supplier.id,
          label: supplier.name,
          isChecked: supplier.id === kept,
          isSeparated: index === 0,
        })),
      ]}
      onChoose={(value) => onKeep(value === "" ? null : value)}
    />
  );
}

/** What the last reading asked was refused for: the file named, and the sentence of the core. */
type Refused = { readonly name: string | undefined; readonly message: string };

/**
 * The reading of files as invoices: by their paths chosen in the open panel, or by their bytes
 * dropped on the window. A file the core refuses adds none of those given, and the core's sentence
 * says why until the next reading.
 */
function useInvoiceFilesRead(onRead: () => void) {
  const { t } = useTranslation();
  const [refused, setRefused] = useState<Refused | undefined>(undefined);
  const isChoosing = useRef(false);

  async function read(files: InvoiceFileGiven[]): Promise<void> {
    setRefused(undefined);
    try {
      const answer = await answerOrError(desktopApi.readInvoiceFiles(files));
      const { error } = answer;
      if (error !== undefined) {
        // A file refused is said in the core's French sentence; any other failure, the database's
        // among them, is no refusal a person can act on.
        setRefused(
          error.kind === "file_unreadable"
            ? { name: error.data.name, message: error.message }
            : { name: undefined, message: t("purchasing.invoices.notRead") },
        );
        return;
      }
      onRead();
    } catch {
      setRefused({ name: undefined, message: t("purchasing.invoices.notRead") });
    }
  }

  return {
    refused,
    /** "Lire une facture": the open panel of the system at once, then the files chosen read. */
    choose: async (): Promise<void> => {
      if (isChoosing.current) {
        return;
      }
      isChoosing.current = true;
      try {
        const chosen = await desktopApi.chooseInvoiceFiles();
        if (chosen !== null) {
          await read(chosen.map((path) => ({ kind: "path", path })));
        }
      } catch {
        setRefused({ name: undefined, message: t("purchasing.invoices.notRead") });
      } finally {
        isChoosing.current = false;
      }
    },
    /** The files dropped on the window, given by their bytes. */
    drop: async (files: readonly File[]): Promise<void> => {
      try {
        const given = await Promise.all(
          files.map(
            async (file): Promise<InvoiceFileGiven> => ({
              kind: "bytes",
              base64: await base64Of(file),
              name: file.name,
            }),
          ),
        );
        await read(given);
      } catch {
        setRefused({ name: undefined, message: t("purchasing.invoices.notRead") });
      }
    },
  };
}

/** The number of files a drag carries, none for a drag of anything else. */
function filesCarried(event: Event): number {
  const transfer = transferOf(event);
  if (!carriesAFile(transfer) || transfer === null) {
    return 0;
  }
  return Math.max(1, Array.from(transfer.items).filter((item) => item.kind === "file").length);
}

/**
 * The files dragged over the window, counted while they hover, and dropped: the window takes the
 * drag of a file, so that the drop is the screen's and not the opening of the file. A drag is
 * followed by the elements it enters and leaves, as WebKit tells no leaving of the window itself.
 * Only while `isShown`, the list and its veil on the screen: a file dropped before, while the list
 * loads or could not, is not taken, so that nothing leaves the Mac without the veil saying so.
 */
function useFilesDragged(isShown: boolean, onDrop: (files: readonly File[]) => void): number {
  const [hovering, setHovering] = useState(0);
  const entered = useRef(0);
  const dropped = useEffectEvent((event: Event) => {
    const files = filesIn(transferOf(event));
    if (files.length > 0) {
      onDrop(files);
    }
  });
  useEffect(() => {
    if (!isShown) {
      return;
    }
    const enter = (event: Event) => {
      const carried = filesCarried(event);
      if (carried > 0) {
        entered.current += 1;
        setHovering(carried);
      }
    };
    const over = (event: Event) => {
      const carried = filesCarried(event);
      if (carried > 0) {
        event.preventDefault();
        setHovering(carried);
      }
    };
    const leave = (event: Event) => {
      if (filesCarried(event) > 0) {
        entered.current = Math.max(0, entered.current - 1);
        if (entered.current === 0) {
          setHovering(0);
        }
      }
    };
    const drop = (event: Event) => {
      entered.current = 0;
      setHovering(0);
      if (carriesAFile(transferOf(event))) {
        event.preventDefault();
        dropped(event);
      }
    };
    document.addEventListener("dragenter", enter);
    document.addEventListener("dragover", over);
    document.addEventListener("dragleave", leave);
    document.addEventListener("drop", drop);
    return () => {
      document.removeEventListener("dragenter", enter);
      document.removeEventListener("dragover", over);
      document.removeEventListener("dragleave", leave);
      document.removeEventListener("drop", drop);
      entered.current = 0;
      setHovering(0);
    };
  }, [isShown]);
  return hovering;
}

/**
 * The veil of files dragged over the screen (`M5-deposer`): how many will be read, what is read,
 * and what leaves the Mac before it leaves, as for the photo of a recipe. It says no cost (decided
 * by Bram on 2026-12-18, "The choices of the tickets of M5", 16).
 */
function DropVeil({ count }: { readonly count: number }): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="invoices-veil">
      <Badge colour={BadgeColour.Slate} icon={ReceiptIcon} size={BadgeSize.Head} />
      <p className="invoices-veil-title">{t("purchasing.invoices.drop.title", { count })}</p>
      <p className="invoices-veil-hint">{t("purchasing.invoices.drop.kinds")}</p>
      <p className="invoices-veil-hint invoices-veil-leaves">
        {t("purchasing.invoices.drop.leaves", { count })}
      </p>
    </div>
  );
}

/** A key of what the list says of the invoices to read and to review, which the sidebar counts. */
const countedOf = (invoices: ShownInvoices | undefined): string =>
  invoices === undefined
    ? ""
    : `${invoices.subtitle} ${invoices.invoices.map(({ state }) => state).join(" ")}`;

/**
 * Factures, the sub-entry of Achats after Fournisseurs (`M5-factures`): the invoices of the
 * supplier the pop-up keeps whose number, supplier or line holds the search, each with its state,
 * every word the core's (`list_invoices`); a row opens its invoice (its screen is CPT-29.7's).
 * "Lire une facture" opens the open panel of the system at once and reads the files chosen, files
 * dropped on the window are read by their bytes, under the veil of `M5-deposer` while they hover.
 * The list is read again once the database changed, the window taken the focus again, and a second
 * after each answer while an invoice is read. The frame puts it in a `Content`.
 */
export function InvoicesScreen(): ReactElement {
  const { t } = useTranslation();
  const [supplierId, setSupplierId] = useState<string | null>(null);
  const [search, setSearch] = useState("");
  const asked = useAskedListing(() => desktopApi.listInvoices({ supplierId, search }), {
    atOnce: supplierId ?? "",
    resting: search.trim(),
  });
  const suppliers = useAskedListing(() => desktopApi.listSuppliers());
  const invoices = asked.listed;
  usePurchasingInTheSidebar(PurchasingSubEntry.Invoices, {
    isAsked: invoices !== undefined || asked.hasFailed,
    counted: countedOf(invoices),
  });
  const files = useInvoiceFilesRead(asked.readAgain);
  const hovering = useFilesDragged(invoices !== undefined, (dropped) => void files.drop(dropped));

  // A second after the last answer, while an invoice is read and nothing is asked: a read under
  // way, or the rest of the typing, is never asked over, and an answer slower than a second is
  // waited for.
  const isReading = invoices?.invoices.some(({ state }) => state === "to_read") ?? false;
  const readAgain = useEffectEvent(() => asked.readAgain());
  useEffect(() => {
    if (!isReading || asked.isAsking) {
      return;
    }
    const timer = window.setTimeout(readAgain, READ_AGAIN_WHILE_READING_MS);
    return () => window.clearTimeout(timer);
  }, [isReading, asked.isAsking]);

  const title = t("purchasing.invoices.title");
  const failure = asked.hasFailed ? (
    <ListingFailure message={t("purchasing.invoices.loadFailed")} onRetry={asked.readAgain} />
  ) : null;
  if (invoices === undefined) {
    return (
      <>
        <ScreenToolbar title={title} />
        {failure}
      </>
    );
  }
  return (
    <>
      <ScreenToolbar title={title} subtitle={invoices.subtitle}>
        <SupplierPopUp
          suppliers={suppliers.listed?.suppliers ?? []}
          kept={supplierId}
          onKeep={setSupplierId}
        />
        <ScreenSearchField
          label={t("purchasing.invoices.search")}
          value={search}
          onValueChange={setSearch}
          shortcut="⌘F"
        />
        <Button variant={ButtonVariant.Primary} onClick={() => void files.choose()}>
          <ReceiptIcon />
          {t("purchasing.invoices.read")}
        </Button>
      </ScreenToolbar>
      {failure}
      {files.refused === undefined ? null : (
        <div className="invoices-refused">
          <Callout {...(files.refused.name === undefined ? {} : { title: files.refused.name })}>
            <p>{files.refused.message}</p>
          </Callout>
        </div>
      )}
      <InvoicesShown
        invoices={invoices}
        isFiltered={supplierId !== null || search.trim() !== ""}
        onRead={() => void files.choose()}
        onRetry={(id) => {
          void desktopApi
            .retryInvoiceReading(id)
            .catch(() => undefined)
            .then(asked.readAgain);
        }}
      />
      {hovering > 0 ? <DropVeil count={hovering} /> : null}
    </>
  );
}
