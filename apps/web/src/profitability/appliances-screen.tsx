import { Button, Content, Inspector, PlusIcon, Split } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { generatePath, useLocation } from "react-router";
import type { ApplianceOnItsPage } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { DeletionRefused, type Kept } from "../removal/deletion-refused.tsx";
import {
  isInAField,
  useIsDrawn,
  usePendingRemovals,
  useReadAfterARemoval,
} from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { Path } from "../routes/paths.ts";
import { useMenuItem } from "../shell/menu-events.tsx";
import { MenuItem } from "../shell/menu-items.ts";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import {
  ApplianceCreation,
  ApplianceInspector,
  ApplianceRefusal,
  type NameGiven,
} from "./appliance-inspector.tsx";
import { AppliancesTable } from "./appliances-table.tsx";
import { KwhPriceSummary } from "./kwh-price.tsx";
import { nameToLinkIn } from "./name-to-link.ts";
import { NamesWithoutAnAppliance } from "./names-without-an-appliance.tsx";
import { ProfitabilityEntry, useProfitabilityInTheSidebar } from "./profitability-entries.tsx";
import "./appliances.css";
import "./venue.css";

/** The dialogs ⌘⌫ leaves alone: a sheet or a popover open over the page. */
const DIALOG = '[role="dialog"], [role="alertdialog"]';

/** The table of the appliances is the only one of the page: its row selected, or its last row. */
const focusTheSelectedRow = () =>
  document.querySelector<HTMLElement>('.ui-table tr[aria-current="true"], .ui-table-add')?.focus();

/**
 * The appliances, the one selected, the one being created, and the deletion of the one selected,
 * by its button or by "Supprimer" (⌘⌫) while no field and no dialog has it.
 *
 * The deletion is asked of the core at once, one at a time (CPT-16.22). Deleted, the appliance is
 * written and leaves the table behind its banner, whose "Annuler" brings it back from the change
 * journal, selected again; refused because steps use it, the sheet names their recipes as the core
 * does, each a link to its page, nothing written.
 */
function useTheAppliances(appliances: readonly ApplianceOnItsPage[], readAgain: () => void) {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { isHidden, removeLater } = usePendingRemovals();
  const isDrawn = useIsDrawn();
  const [chosen, setChosen] = useState<string | undefined>(undefined);
  const [isCreating, setIsCreating] = useState(false);
  const [nameGiven, setNameGiven] = useState<NameGiven>({ name: "", times: 0 });
  const [kept, setKept] = useState<Kept | undefined>(undefined);
  const [refusedName, setRefusedName] = useState("");
  // What is said of a deletion that did not go through, on the appliances it was said with: the
  // screen read again after another write takes it away.
  const [failure, setFailure] = useState<
    { readonly said: string; readonly with: readonly ApplianceOnItsPage[] } | undefined
  >(undefined);
  // The deletion under way: another asked meanwhile, by the button or ⌘⌫, is not sent.
  const underWay = useRef(false);
  // The appliance brought back by "Annuler", whose row takes the focus once the screen read again
  // holds it.
  const focusOnceBack = useRef<string | undefined>(undefined);
  const shown = appliances.filter(({ appliance }) => !isHidden(appliance.id));
  const selected = shown.find(({ appliance }) => appliance.id === chosen) ?? shown[0];

  useEffect(() => {
    if (focusOnceBack.current !== undefined && selected?.appliance.id === focusOnceBack.current) {
      focusOnceBack.current = undefined;
      focusTheSelectedRow();
    }
  });

  async function remove({ appliance }: ApplianceOnItsPage): Promise<void> {
    if (underWay.current) {
      return;
    }
    underWay.current = true;
    setFailure(undefined);
    const deleted = await sent(() => answerOrError(desktopApi.deleteAppliance(appliance.id)));
    underWay.current = false;
    if (!isDrawn.current) {
      return;
    }
    if ("data" in deleted) {
      removeLater({
        id: appliance.id,
        message: t("profitability.appliances.deleted", { name: appliance.name }),
        page: pathname,
        // The deletion was written as it was asked: the banner has nothing more to send.
        send: () => Promise.resolve(undefined),
        undo: async () => {
          const said = await undoneOrSaid(t, { kind: "appliance", id: appliance.id });
          if (said === undefined) {
            setChosen(appliance.id);
          }
          return said;
        },
        focusWhenBack: () => {
          focusOnceBack.current = appliance.id;
        },
        focusWhenSent: focusTheSelectedRow,
      });
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "unknown_appliance") {
      readAgain();
      return;
    }
    if ("failure" in deleted && deleted.failure.kind === "appliance_in_use") {
      const { said: why, recipes } = deleted.failure.data;
      setRefusedName(appliance.name);
      setKept({
        said: why,
        by: recipes.map(({ id, name }) => ({
          key: id,
          name,
          path: generatePath(Path.Recipe, { id }),
        })),
      });
      return;
    }
    const why =
      "isUnreachable" in deleted
        ? t("profitability.appliances.unreachable")
        : t("profitability.appliances.changeFailed");
    setFailure({
      said: t("profitability.appliances.notDeleted", { name: appliance.name, why }),
      with: appliances,
    });
  }

  useMenuItem(
    MenuItem.Delete,
    selected !== undefined && !isCreating && kept === undefined
      ? () => {
          if (document.querySelector(DIALOG) === null && !isInAField(document.activeElement)) {
            void remove(selected);
          }
        }
      : undefined,
  );

  // "Nouvel appareil" empties the name given; "Créer cet appareil" gives its name, each time anew.
  function create(name = ""): void {
    setNameGiven(({ times }) => (name === "" ? { name, times: 0 } : { name, times: times + 1 }));
    setIsCreating(true);
  }

  return {
    shown,
    selected,
    isCreating,
    nameGiven,
    create,
    cancel: () => setIsCreating(false),
    created: (id: string) => {
      setIsCreating(false);
      setChosen(id);
      readAgain();
    },
    setChosen,
    remove,
    failure: failure?.with === appliances ? failure.said : undefined,
    refused: { kept, name: refusedName, close: () => setKept(undefined) },
  };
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
 * Appareils, the third entry of Rentabilité, laid out as Établissement (`Appareils-table`,
 * `Appareils-nouveau`, `Appareils-vide`, acceptance of 0.3.0-rc.3, CPT-39): its toolbar with
 * "Nouvel appareil"; the price of the kWh summed up, given in Réglages; the names the steps hold
 * without an appliance, each linked to an appliance or created; the table of the appliances, the
 * first selected at the opening; beside it, the appliance selected, or the new one. Without an
 * appliance, the empty state and no inspector. One read of the core answers it all, read again
 * after each write, once the database changed or the window takes the focus back; the count of the
 * sidebar follows. Opened from the cost of a recipe on a name to link, that name takes the focus
 * once shown.
 */
export function AppliancesScreen(): ReactElement {
  const { t } = useTranslation();
  const asked = useAskedListing(() => desktopApi.readAppliancesPage());
  const page = asked.listed;
  useProfitabilityInTheSidebar(ProfitabilityEntry.Appliances, page?.subtitle ?? "");
  // An appliance deleted, or brought back by "Annuler": the screen is read again.
  useReadAfterARemoval(asked.readAgain);
  const theAppliances = useTheAppliances(page?.appliances ?? [], asked.readAgain);
  const title = t("profitability.entries.appliances.title");
  const nameToLink = nameToLinkIn(useLocation().state);

  if (page === undefined) {
    return (
      <>
        <ScreenToolbar title={title} />
        <Content>
          {asked.hasFailed ? (
            <ListingFailure
              message={t("profitability.appliances.loadFailed")}
              onRetry={asked.readAgain}
            />
          ) : null}
        </Content>
      </>
    );
  }
  const { shown, selected, isCreating, create, setChosen, remove, failure, refused } =
    theAppliances;
  const inspector = isCreating ? (
    <ApplianceCreation
      nameGiven={theAppliances.nameGiven}
      onCreated={({ id }) => theAppliances.created(id)}
      onCancel={theAppliances.cancel}
    />
  ) : selected === undefined ? null : (
    <ApplianceInspector
      key={selected.appliance.id}
      shown={selected}
      onChanged={asked.readAgain}
      onDelete={() => void remove(selected)}
    />
  );
  return (
    <>
      <ScreenToolbar title={title} subtitle={page.subtitle}>
        <Button onClick={() => create()}>
          <PlusIcon />
          {t("profitability.appliances.newAppliance")}
        </Button>
      </ScreenToolbar>
      <Columns label={t("profitability.appliances.inspector")} inspector={inspector}>
        <KwhPriceSummary page={page} />
        <NamesWithoutAnAppliance
          names={page.namesWithoutAnAppliance}
          countShown={page.namesCountShown}
          appliances={page.appliances}
          nameToLink={nameToLink}
          onLinked={asked.readAgain}
          onCreate={create}
        />
        <AppliancesTable
          shown={shown}
          selected={isCreating ? undefined : selected?.appliance.id}
          isAdding={isCreating}
          onSelect={(id) => {
            theAppliances.cancel();
            setChosen(id);
          }}
          onAdd={() => create()}
        />
        <ApplianceRefusal refusal={failure} />
      </Columns>
      <DeletionRefused
        title={t("profitability.appliances.cannotBeDeleted", { name: refused.name })}
        kept={refused.kept}
        onClose={refused.close}
      />
    </>
  );
}
