import { Button, Content, Inspector, PlusIcon, Split } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type {
  ShownFixedCharge,
  ShownFixedCharges,
  ShownVenue,
  ShownWorkSettings,
  ShownWorkshopHourlyCost,
} from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import {
  isInAField,
  usePendingRemovals,
  useReadAfterARemoval,
} from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { FixedChargeCreation } from "./fixed-charge-creation.tsx";
import { FixedChargeInspector } from "./fixed-charge-inspector.tsx";
import { FixedChargesTable } from "./fixed-charges-table.tsx";
import { ProfitabilityEntry, useProfitabilityInTheSidebar } from "./profitability-entries.tsx";
import { VenueHead } from "./venue-head.tsx";
import "./venue.css";

/** The venue, its work and its fixed charges as the core answered them, read together. */
type VenueRead = {
  readonly venue: ShownVenue;
  readonly work: ShownWorkSettings;
  readonly charges: ShownFixedCharges;
};

async function readTheVenue(): Promise<VenueRead> {
  const [venue, work, charges] = await Promise.all([
    desktopApi.readVenue(),
    desktopApi.readWorkSettings(),
    desktopApi.listFixedCharges(),
  ]);
  return { venue, work, charges };
}

/** The dialogs ⌘⌫ leaves alone: a sheet or a popover open over the page. */
const DIALOG = '[role="dialog"], [role="alertdialog"]';

/**
 * The venue, its work and its charges as read, the charges of each write's answer shown from then
 * on with the hourly cost of the workshop they give; read again once the database changed, the
 * window takes the focus back, or a charge deleted is sent.
 */
function useTheVenue() {
  const asked = useAskedListing(readTheVenue);
  useReadAfterARemoval(asked.readAgain);
  const [charges, setCharges] = useState<ShownFixedCharges | undefined>(undefined);
  useEffect(() => {
    if (asked.listed !== undefined) {
      setCharges(asked.listed.charges);
    }
  }, [asked.listed]);
  return { asked, venue: asked.listed?.venue, work: asked.listed?.work, charges, setCharges };
}

/** The id of the charge the answer of a creation holds that the charges before did not. */
const createdIn = (
  before: readonly ShownFixedCharge[],
  after: ShownFixedCharges,
): string | undefined =>
  after.charges.find((charge) => !before.some(({ id }) => id === charge.id))?.id;

/**
 * The charges, the one selected, the one being created, and the deletion of the one selected
 * behind the banner, by its button or by "Supprimer" (⌘⌫) while no field and no dialog has it.
 */
function useTheCharges(
  charges: ShownFixedCharges | undefined,
  onAnswered: (charges: ShownFixedCharges) => void,
) {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { isHidden, removeLater } = usePendingRemovals();
  const [chosen, setChosen] = useState<string | undefined>(undefined);
  const [isCreating, setIsCreating] = useState(false);
  const shown = (charges?.charges ?? []).filter(({ id }) => !isHidden(id));
  const selected = shown.find(({ id }) => id === chosen) ?? shown[0];
  // The table of the charges is the only one of the page.
  const focusTheSelectedRow = () =>
    document
      .querySelector<HTMLElement>('.ui-table tr[aria-current="true"], .ui-table-add')
      ?.focus();

  function remove(charge: ShownFixedCharge): void {
    removeLater({
      id: charge.id,
      message: t("profitability.venue.charges.removed", { name: charge.name }),
      page: pathname,
      send: async () => {
        const deleted = await sent(() => answerOrError(desktopApi.deleteFixedCharge(charge.id)));
        if ("data" in deleted) {
          return undefined;
        }
        if ("failure" in deleted && deleted.failure.kind === "unknown_fixed_charge") {
          return undefined;
        }
        return t("profitability.venue.charges.notDeleted", {
          name: charge.name,
          why: t(
            "isUnreachable" in deleted
              ? "profitability.venue.unreachable"
              : "profitability.venue.changeFailed",
          ),
        });
      },
      // The charge back is read again with the others, then selected again.
      undo: async () => {
        const said = await undoneOrSaid(t, { kind: "fixed_charge", id: charge.id });
        if (said === undefined) {
          const read = await sent(() => answerOrError(desktopApi.listFixedCharges()));
          if ("data" in read) {
            onAnswered(read.data);
            setChosen(charge.id);
          }
        }
        return said;
      },
      focusWhenBack: focusTheSelectedRow,
      focusWhenSent: focusTheSelectedRow,
    });
  }

  useMenuItem(
    MenuItem.Delete,
    selected !== undefined && !isCreating
      ? () => {
          if (document.querySelector(DIALOG) === null && !isInAField(document.activeElement)) {
            remove(selected);
          }
        }
      : undefined,
  );

  function created(answered: ShownFixedCharges): void {
    const id = createdIn(charges?.charges ?? [], answered);
    onAnswered(answered);
    setIsCreating(false);
    if (id !== undefined) {
      setChosen(id);
    }
  }

  return { shown, selected, isCreating, setIsCreating, setChosen, remove, created };
}

/** The page under its toolbar: the content alone, or beside its inspector. */
function Columns({
  label,
  inspector,
  children,
}: {
  readonly label: string;
  readonly inspector: ReactNode;
  readonly children: ReactNode;
}): ReactElement {
  if (inspector === null) {
    return <Content>{children}</Content>;
  }
  return (
    <Split>
      <Content>{children}</Content>
      <Inspector label={label}>{inspector}</Inspector>
    </Split>
  );
}

/**
 * Établissement, the second entry of Rentabilité (`Etablissement-charges`, `Etablissement-vide`,
 * acceptance of 0.3.0-rc.2, CPT-35): its toolbar with "Nouvelle charge"; the hourly cost of the
 * workshop with the settings of the venue summed up and "Modifier dans les Réglages", where they are
 * given; the table of the fixed charges, the first selected at the opening; beside it, the charge
 * selected, or the new one. Without a charge, the empty state and no inspector. Every figure and
 * sentence is the core's.
 */
export function VenueScreen(): ReactElement {
  const { t } = useTranslation();
  useProfitabilityInTheSidebar(ProfitabilityEntry.Venue);
  const { asked, venue, work, charges, setCharges } = useTheVenue();
  const theCharges = useTheCharges(charges, setCharges);
  const title = t("profitability.entries.venue.title");
  if (venue === undefined || work === undefined || charges === undefined) {
    return (
      <>
        <ScreenToolbar title={title} subtitle={t("profitability.venue.subtitle")} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("profitability.venue.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const { shown, selected, isCreating, setIsCreating, setChosen, remove, created } = theCharges;
  const workshop: ShownWorkshopHourlyCost = charges.workshopHourlyCost;
  const subtitle =
    shown.length === 0
      ? t("profitability.venue.subtitle")
      : t("profitability.venue.chargesSubtitle", {
          count: shown.length,
          total: charges.totalSaid,
        });
  return (
    <>
      <ScreenToolbar title={title} subtitle={subtitle}>
        <Button onClick={() => setIsCreating(true)}>
          <PlusIcon />
          {t("profitability.venue.charges.newCharge")}
        </Button>
      </ScreenToolbar>
      <Columns
        label={t("profitability.venue.inspector")}
        inspector={inspectorOf({
          charges,
          selected,
          isCreating,
          setIsCreating,
          remove,
          created,
          setCharges,
        })}
      >
        <VenueHead venue={venue} work={work} workshop={workshop} />
        <FixedChargesTable
          charges={charges}
          shown={shown}
          // While a charge is created, no row is selected: the row that adds is, as it is drawn.
          selected={isCreating ? undefined : selected?.id}
          isAdding={isCreating}
          onSelect={(id) => {
            setIsCreating(false);
            setChosen(id);
          }}
          onAdd={() => setIsCreating(true)}
        />
      </Columns>
    </>
  );
}

/** The inspector: the new charge while it is created, else the charge selected, else none. */
function inspectorOf({
  charges,
  selected,
  isCreating,
  setIsCreating,
  remove,
  created,
  setCharges,
}: {
  readonly charges: ShownFixedCharges;
  readonly selected: ShownFixedCharge | undefined;
  readonly isCreating: boolean;
  readonly setIsCreating: (isCreating: boolean) => void;
  readonly remove: (charge: ShownFixedCharge) => void;
  readonly created: (charges: ShownFixedCharges) => void;
  readonly setCharges: (charges: ShownFixedCharges) => void;
}): ReactNode {
  // Today at the venue as a field of a day holds it, which the cost of the workshop carries.
  const today = charges.workshopHourlyCost.dayShown;
  if (isCreating) {
    return (
      <FixedChargeCreation
        today={today}
        onCreated={created}
        onCancel={() => setIsCreating(false)}
      />
    );
  }
  if (selected === undefined) {
    return null;
  }
  return (
    <FixedChargeInspector
      key={selected.id}
      charge={selected}
      today={today}
      onAnswered={setCharges}
      onDelete={() => remove(selected)}
    />
  );
}
