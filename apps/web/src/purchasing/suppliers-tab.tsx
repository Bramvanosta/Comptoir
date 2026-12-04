import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonSize,
  Panel,
  Tag,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownSupplier, ShownSuppliers, Supplier } from "../api/bindings.ts";
import { Created, useCreationAsked } from "../creation/creation-asked.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListInvitation } from "../listing/list-invitation.tsx";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { askForSuppliers } from "./listed-suppliers.ts";
import { SupplierCreationForm } from "./supplier-creation-form.tsx";
import { type SupplierChanged, SupplierPanel } from "./supplier-panel.tsx";
import "./suppliers.css";

/**
 * One supplier of the list: its badge, its name, its note on its lines, and its offers counted,
 * as the core writes them.
 */
function SupplierLine({
  supplier,
  isSelected,
  panelId,
  onSelect,
  ref,
}: {
  readonly supplier: ShownSupplier;
  readonly isSelected: boolean;
  /** The place of the panel the line opens its supplier in. */
  readonly panelId: string;
  readonly onSelect: () => void;
  readonly ref: (line: HTMLButtonElement | null) => void;
}): ReactElement {
  return (
    <li>
      <button
        type="button"
        className="suppliers-line"
        aria-current={isSelected ? "true" : undefined}
        aria-controls={panelId}
        onClick={onSelect}
        ref={ref}
      >
        <span className="suppliers-with-badge">
          <Badge colour={BadgeColour.TypeFournisseur} icon={TruckIcon} size={BadgeSize.Medium} />
          <span>
            <strong className="suppliers-name">{supplier.name}</strong>
            {supplier.note === null ? null : (
              <span className="suppliers-note">{supplier.note}</span>
            )}
          </span>
        </span>
        {supplier.offersShown === "" ? null : <Tag>{supplier.offersShown}</Tag>}
      </button>
    </li>
  );
}

/**
 * What the tab shows once the suppliers are listed, and what changes them. The core answers the
 * list again after a write that may move a supplier in its order or change what it writes: the
 * last answer replaces the lines, and what was listed stays when the core does not answer.
 */
function useSuppliersShown({ listed, isAsking, readAgain }: SuppliersAnswered) {
  const { t } = useTranslation();
  const [suppliers, setSuppliers] = useState(listed.suppliers);
  // The answer the lines were last taken from: a new one replaces them.
  const [taken, setTaken] = useState(listed);
  if (taken !== listed) {
    setTaken(listed);
    setSuppliers(listed.suppliers);
  }
  const [selectedId, setSelectedId] = useState(listed.suppliers[0]?.id);
  // What changed, said by the status region of the tab (WCAG 4.1.3).
  const [said, setSaid] = useState("");
  // The line that takes the focus once it is drawn in its place: the one created, or the one
  // selected after a deletion.
  const [toFocus, setToFocus] = useState<string | undefined>(undefined);

  return {
    suppliers,
    selected: suppliers.find((supplier) => supplier.id === selectedId),
    said,
    // Once the core has listed the suppliers again, the line is in its place.
    toFocus: isAsking ? undefined : toFocus,
    focused: () => setToFocus(undefined),
    /** Opens a supplier a person chose, and says which. */
    chosen(supplier: ShownSupplier): void {
      setSelectedId(supplier.id);
      setSaid(t("purchasing.suppliers.opened", { name: supplier.name }));
    },
    /**
     * Lists the supplier created where the core puts it, and selects it. Its line is drawn at
     * once, at the end and without its offers, which the core writes: should the core not list
     * the suppliers again, it stays so until the next read.
     */
    created(supplier: Supplier): void {
      setSuppliers((current) => [...current, { ...supplier, offersShown: "" }]);
      readAgain();
      setSelectedId(supplier.id);
      setToFocus(supplier.id);
      setSaid(t("purchasing.suppliers.created", { name: supplier.name }));
    },
    /**
     * Shows what changed of a supplier; a name changed lists the suppliers again, since it may
     * move the supplier, and so does any change while a read is under way, which it could miss.
     */
    changed(id: string, changed: SupplierChanged): void {
      setSuppliers((current) =>
        current.map((supplier) => (supplier.id === id ? { ...supplier, ...changed } : supplier)),
      );
      if (changed.name !== undefined || isAsking) {
        readAgain();
      }
    },
    /**
     * Takes the supplier deleted off the list, and lists the suppliers again: their number is
     * the core's, and a read under way may have answered with the supplier still there.
     */
    deleted(supplier: ShownSupplier): void {
      const remaining = suppliers.filter((one) => one.id !== supplier.id);
      setSuppliers(remaining);
      readAgain();
      setSelectedId(remaining[0]?.id);
      setToFocus(remaining[0]?.id);
      setSaid(t("purchasing.suppliers.deleted", { name: supplier.name }));
    },
  };
}

/** The suppliers as the core last answered them, and what asks it again. */
type SuppliersAnswered = {
  readonly listed: ShownSuppliers;
  /** That the core is asked again, and has not answered yet. */
  readonly isAsking: boolean;
  readonly readAgain: () => void;
};

/**
 * The suppliers and the panel of the one selected beside them, or the creation of a supplier in
 * its place; with no supplier at all, the invitation to create the first one. A supplier created
 * is listed and selected, its line focused.
 */
function ListedSuppliers({
  answered,
  onSummary,
}: {
  readonly answered: SuppliersAnswered;
  readonly onSummary: (summary: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const shown = useSuppliersShown(answered);
  const { suppliers, selected, toFocus, focused } = shown;
  const [isCreating, setIsCreating] = useState(false);
  useCreationAsked(Created.Supplier, () => setIsCreating(true));
  const lines = useRef(new Map<string, HTMLButtonElement>());
  const newSupplier = useRef<HTMLElement>(null);
  // Where the panel of the supplier selected, or the creation, shows.
  const place = useRef<HTMLDivElement>(null);
  const panelId = useId();
  const isEmpty = suppliers.length === 0;
  const summary = isEmpty ? "" : answered.listed.countShown;
  useEffect(() => onSummary(summary), [onSummary, summary]);
  useEffect(() => {
    if (toFocus !== undefined) {
      lines.current.get(toFocus)?.focus();
      focused();
    }
  });

  function stopCreating(): void {
    setIsCreating(false);
    // The button that opened the form, or the invitation's, which the form replaced.
    requestAnimationFrame(() => newSupplier.current?.focus());
  }

  return (
    <>
      <div className="suppliers-columns">
        {isEmpty ? (
          <ListInvitation
            none={t("purchasing.suppliers.none")}
            invitation={t("purchasing.suppliers.noneInvitation")}
            action={t("purchasing.suppliers.createFirst")}
            onAct={() => setIsCreating(true)}
            ref={newSupplier}
          />
        ) : (
          <Panel
            title={t("purchasing.suppliers.title")}
            actions={
              <Button size={ButtonSize.Small} onClick={() => setIsCreating(true)} ref={newSupplier}>
                {t("purchasing.suppliers.newSupplier")}
              </Button>
            }
          >
            <ul className="suppliers-lines" aria-label={t("purchasing.suppliers.title")}>
              {suppliers.map((supplier) => (
                <SupplierLine
                  key={supplier.id}
                  supplier={supplier}
                  isSelected={!isCreating && supplier.id === selected?.id}
                  panelId={panelId}
                  onSelect={() => {
                    setIsCreating(false);
                    shown.chosen(supplier);
                    // The panel is brought into view, when the list has scrolled it away.
                    requestAnimationFrame(() =>
                      place.current?.scrollIntoView({ block: "nearest" }),
                    );
                  }}
                  ref={(line) => {
                    if (line === null) {
                      lines.current.delete(supplier.id);
                    } else {
                      lines.current.set(supplier.id, line);
                    }
                  }}
                />
              ))}
            </ul>
          </Panel>
        )}
        <div id={panelId} ref={place} className="suppliers-place">
          {isCreating ? (
            <SupplierCreationForm
              onCreated={(supplier) => {
                setIsCreating(false);
                shown.created(supplier);
              }}
              onCancel={stopCreating}
            />
          ) : null}
          {!isCreating && selected !== undefined ? (
            <SupplierPanel
              key={selected.id}
              supplier={selected}
              onChanged={shown.changed}
              onDeleted={(supplier) => {
                shown.deleted(supplier);
                if (suppliers.length === 1) {
                  // The last one gone, the invitation's button takes the focus.
                  requestAnimationFrame(() => newSupplier.current?.focus());
                }
              }}
            />
          ) : null}
        </div>
      </div>
      <p className="purchasing-note">{t("purchasing.suppliers.footnote")}</p>
      <p className="visually-hidden" role="status">
        {shown.said}
      </p>
    </>
  );
}

/** The list once asked: nothing while it loads, the suppliers, or the failure and a new try. */
function SuppliersList({
  onRetry,
  onSummary,
}: {
  readonly onRetry: () => void;
  readonly onSummary: (summary: string) => void;
}): ReactElement | null {
  const { t } = useTranslation();
  const { listed, isAsking, hasFailed, readAgain } = useAskedListing(askForSuppliers);
  if (listed !== undefined) {
    return <ListedSuppliers answered={{ listed, isAsking, readAgain }} onSummary={onSummary} />;
  }
  return hasFailed ? (
    <ListingFailure message={t("purchasing.suppliers.loadFailed")} onRetry={onRetry} />
  ) : null;
}

/**
 * The tab Fournisseurs of Purchasing (CPT-06.6): every supplier with its note and the number of
 * its offers, in the order of their names in French; the one selected is changed in the panel
 * beside, its name and its note where they are shown, and deleted when it has no offer. What each
 * supplier sells belongs to the supplier report (CPT-15.3).
 */
export function SuppliersTab({
  onSummary,
}: {
  /** Says how many suppliers there are, which the head of the screen shows. */
  readonly onSummary: (summary: string) => void;
}): ReactElement {
  // Each try mounts the list again, which asks the core again.
  const [tries, setTries] = useState(0);
  return (
    <div className="purchasing-panel">
      <SuppliersList
        key={tries}
        onRetry={() => setTries((count) => count + 1)}
        onSummary={onSummary}
      />
    </div>
  );
}
