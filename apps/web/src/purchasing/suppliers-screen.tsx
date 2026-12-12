import {
  BadgeColour,
  Button,
  ButtonVariant,
  Content,
  EmptyState,
  List,
  ListRow,
  PlusIcon,
  Rate,
  Split,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useParams } from "react-router";
import { Created, useCreationAsked } from "../creation/creation-asked.ts";
import type { ShownSupplier, ShownSuppliers, Supplier } from "../api/bindings.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { usePendingRemovals, useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { askForSuppliers } from "./listed-suppliers.ts";
import { PurchasingSubEntry, usePurchasingInTheSidebar } from "./purchasing-in-the-sidebar.ts";
import { SupplierCreationSheet } from "./supplier-creation-sheet.tsx";
import { type SupplierChanged, SupplierInspector } from "./supplier-inspector.tsx";
import "./suppliers.css";

/** The badge of a supplier, in a row and in the empty state. */
const SUPPLIER_BADGE = { colour: BadgeColour.TypeFournisseur, icon: TruckIcon } as const;

/**
 * What the screen shows once the suppliers are listed, and what changes them. The core answers the
 * list again after a write that may move a supplier in its order or change what it writes: the
 * last answer replaces the rows, and what was listed stays when the core does not answer. The
 * supplier the address names is selected first, as "Modifier" of the report opens it (CPT-15.12),
 * else the first listed.
 */
function useSuppliersShown({ listed, isAsking, readAgain }: SuppliersAnswered) {
  const { t } = useTranslation();
  const { id: chosen } = useParams();
  const { isHidden } = usePendingRemovals();
  const [suppliers, setSuppliers] = useState(listed.suppliers);
  // The answer the rows were last taken from: a new one replaces them.
  const [taken, setTaken] = useState(listed);
  if (taken !== listed) {
    setTaken(listed);
    setSuppliers(listed.suppliers);
  }
  const [selectedId, setSelectedId] = useState(
    listed.suppliers.find(({ id }) => id === chosen)?.id ?? listed.suppliers[0]?.id,
  );
  // What changed, said by the status region of the screen (WCAG 4.1.3).
  const [said, setSaid] = useState("");
  // The row that takes the focus once it is drawn in its place: the one created, or the one
  // selected after a deletion.
  const [toFocus, setToFocus] = useState<string | undefined>(undefined);

  // A supplier removed is hidden from its banner on, until the core kept it.
  const shown = suppliers.filter(({ id }) => !isHidden(id));

  return {
    suppliers: shown,
    selected: shown.find((supplier) => supplier.id === selectedId),
    said,
    // Once the core has listed the suppliers again, the row is in its place.
    toFocus: isAsking ? undefined : toFocus,
    focused: () => setToFocus(undefined),
    /** Opens a supplier a person chose, and says which. */
    chosen(supplier: ShownSupplier): void {
      setSelectedId(supplier.id);
      setSaid(t("purchasing.suppliers.opened", { name: supplier.name }));
    },
    /**
     * Lists the supplier created where the core puts it, and selects it. Its row is drawn at once,
     * at the end and without its offers, which the core writes: should the core not list the
     * suppliers again, it stays so until the next read.
     */
    created(supplier: Supplier): void {
      setSuppliers((current) => [...current, { ...supplier, offersShown: "", hasOffers: false }]);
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
     * Selects the first supplier left once one is removed behind its banner, which hides it and
     * says so; the list is read again once the core deleted it, their number being the core's.
     */
    removed(supplier: ShownSupplier): void {
      const remaining = shown.filter((one) => one.id !== supplier.id);
      setSelectedId(remaining[0]?.id);
      setToFocus(remaining[0]?.id);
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

/** Whether the sheet of a new supplier is open, and what opens or closes it. */
type Creation = { readonly isOpen: boolean; readonly onOpenChange: (isOpen: boolean) => void };

/** The screen with no supplier at all: the badge of a supplier, a sentence, and the creation. */
function NoSupplier({ onCreate }: { readonly onCreate: () => void }): ReactElement {
  const { t } = useTranslation();
  return (
    <Content>
      <EmptyState
        marks={[SUPPLIER_BADGE]}
        title={t("purchasing.suppliers.empty.title")}
        text={t("purchasing.suppliers.empty.text")}
      >
        <div className="suppliers-empty-actions">
          <Button variant={ButtonVariant.Primary} onClick={onCreate}>
            <PlusIcon />
            {t("purchasing.suppliers.newSupplier")}
          </Button>
        </div>
      </EmptyState>
    </Content>
  );
}

/**
 * The suppliers in a list, and the inspector of the one selected beside it; with no supplier at
 * all, the empty state. A supplier created in the sheet is listed and selected, its row focused.
 */
function ListedSuppliers({ answered }: { readonly answered: SuppliersAnswered }): ReactElement {
  const { t } = useTranslation();
  const shown = useSuppliersShown(answered);
  const { suppliers, selected, toFocus, focused } = shown;
  const [isCreating, setIsCreating] = useState(false);
  useCreationAsked(Created.Supplier, () => setIsCreating(true));
  const rows = useRef(new Map<string, HTMLButtonElement>());
  usePurchasingInTheSidebar(PurchasingSubEntry.Suppliers, {
    isAsked: true,
    counted: String(suppliers.length),
  });
  useEffect(() => {
    if (toFocus !== undefined) {
      rows.current.get(toFocus)?.focus();
      focused();
    }
  });
  const isEmpty = suppliers.length === 0;
  const creation: Creation = { isOpen: isCreating, onOpenChange: setIsCreating };

  return (
    <>
      <SuppliersToolbar
        subtitle={isEmpty ? t("purchasing.suppliers.none") : answered.listed.countShown}
        creation={creation}
        onCreated={shown.created}
      />
      {isEmpty ? (
        <NoSupplier onCreate={() => setIsCreating(true)} />
      ) : (
        <Split>
          <Content>
            <List label={t("purchasing.suppliers.title")}>
              {suppliers.map((supplier) => (
                <ListRow
                  key={supplier.id}
                  badge={SUPPLIER_BADGE}
                  title={supplier.name}
                  subtitle={supplier.note ?? t("purchasing.suppliers.withoutNote")}
                  isWrapped
                  isSelected={supplier.id === selected?.id}
                  onSelect={() => shown.chosen(supplier)}
                  selectRef={(row) => {
                    if (row === null) {
                      rows.current.delete(supplier.id);
                    } else {
                      rows.current.set(supplier.id, row);
                    }
                  }}
                >
                  {supplier.offersShown === "" ? undefined : <Rate>{supplier.offersShown}</Rate>}
                </ListRow>
              ))}
            </List>
          </Content>
          {selected === undefined ? null : (
            <SupplierInspector
              key={selected.id}
              supplier={selected}
              onChanged={shown.changed}
              onRemoved={shown.removed}
            />
          )}
        </Split>
      )}
      <p className="visually-hidden" role="status">
        {shown.said}
      </p>
    </>
  );
}

/** The toolbar of the screen: its title, how many suppliers there are, and "Nouveau fournisseur". */
function SuppliersToolbar({
  subtitle,
  creation,
  onCreated,
}: {
  readonly subtitle?: string;
  readonly creation: Creation;
  readonly onCreated: (supplier: Supplier) => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <ScreenToolbar title={t("purchasing.suppliers.title")} subtitle={subtitle}>
      <SupplierCreationSheet
        isOpen={creation.isOpen}
        onOpenChange={creation.onOpenChange}
        onCreated={onCreated}
      />
    </ScreenToolbar>
  );
}

/** The list once asked: the toolbar alone while it loads, the suppliers, or the failure and a new try. */
function SuppliersList({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  const { listed, isAsking, hasFailed, readAgain } = useAskedListing(askForSuppliers);
  useReadAfterARemoval(readAgain);
  // Nothing is listed to create a supplier beside until the core answers.
  const [isCreating, setIsCreating] = useState(false);
  if (listed !== undefined) {
    return <ListedSuppliers answered={{ listed, isAsking, readAgain }} />;
  }
  return (
    <>
      <SuppliersToolbar
        creation={{ isOpen: isCreating, onOpenChange: setIsCreating }}
        onCreated={() => {
          setIsCreating(false);
          readAgain();
        }}
      />
      <Content>
        {hasFailed ? (
          <ListingFailure message={t("purchasing.suppliers.loadFailed")} onRetry={onRetry} />
        ) : null}
      </Content>
    </>
  );
}

/**
 * The screen Fournisseurs of Achats (CPT-06.6, CPT-25.22): every supplier with its note and the
 * number of its offers, in the order of their names in French; the one selected in the inspector
 * beside, its name and its note changed where they are shown, and deleted when it has no offer. A
 * supplier is created in a sheet. What each supplier sells belongs to the supplier report (M3).
 */
export function SuppliersScreen(): ReactElement {
  // Each try mounts the list again, which asks the core again.
  const [tries, setTries] = useState(0);
  return <SuppliersList key={tries} onRetry={() => setTries((count) => count + 1)} />;
}
