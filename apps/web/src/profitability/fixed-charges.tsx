import {
  BadgeColour,
  BadgeSize,
  HouseIcon,
  List,
  ListAddRow,
  ListRow,
  SectionHeader,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useLocation } from "react-router";
import type { ShownFixedCharge, ShownFixedCharges } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { usePendingRemovals } from "../removal/pending-removal.tsx";
import { undoneOrSaid } from "../removal/undo-deletion.ts";
import { FixedChargeCreation } from "./fixed-charge-creation.tsx";
import { FixedChargeOpened } from "./fixed-charge-opened.tsx";

/** The badge of every charge: a charge has no icon of its own. */
const CHARGE_BADGE = { colour: BadgeColour.Slate, icon: HouseIcon, size: BadgeSize.Line } as const;

/** What the last row of the list shows: the invitation, the new charge, or a charge opened. */
type Editing =
  | { readonly kind: "none" }
  | { readonly kind: "creating" }
  | { readonly kind: "opened"; readonly id: string };

const NOTHING: Editing = { kind: "none" };

/**
 * "Charges fixes" in the inspector of Établissement (`Etablissement`, `Rentabilite-charge-nouvelle`):
 * their total per month, then each charge, its name, what the core writes under it and its amount
 * per month, a row that opens it in place; and "Ajouter une charge", which opens "Nouvelle charge"
 * in the last row. A charge deleted is hidden behind the banner until it closes. Every figure and
 * sentence is the core's.
 */
export function FixedCharges({
  charges,
  onAnswered,
}: {
  readonly charges: ShownFixedCharges;
  /** The charges as the core answered a write, which the screen shows from then on. */
  readonly onAnswered: (charges: ShownFixedCharges) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { pathname } = useLocation();
  const { isHidden, removeLater } = usePendingRemovals();
  const [editing, setEditing] = useState<Editing>(NOTHING);
  const rows = useRef(new Map<string, HTMLButtonElement>());
  const section = useRef<HTMLElement>(null);
  const focusTheAddRow = () =>
    section.current?.querySelector<HTMLButtonElement>(".ui-row-add")?.focus();
  // Today at the venue as a field of a day holds it, which the cost of the workshop carries.
  const today = charges.workshopHourlyCost.dayShown;

  // Where the focus goes once the row closed is drawn: back on the charge's row, or on the add row.
  const focusNext = useRef<string | null | undefined>(undefined);
  useEffect(() => {
    const next = focusNext.current;
    if (next === undefined) {
      return;
    }
    focusNext.current = undefined;
    const row = next === null ? undefined : rows.current.get(next);
    if (row === undefined) {
      focusTheAddRow();
    } else {
      row.focus();
    }
  });

  function close(id?: string): void {
    focusNext.current = id ?? null;
    setEditing(NOTHING);
  }

  function remove(charge: ShownFixedCharge): void {
    setEditing(NOTHING);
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
      // The charge back is read again with the others, so that the focus finds its row.
      undo: async () => {
        const said = await undoneOrSaid(t, { kind: "fixed_charge", id: charge.id });
        if (said === undefined) {
          const read = await sent(() => answerOrError(desktopApi.listFixedCharges()));
          if ("data" in read) {
            onAnswered(read.data);
          }
        }
        return said;
      },
      focusWhenBack: () => rows.current.get(charge.id)?.focus(),
      focusWhenSent: focusTheAddRow,
    });
  }

  const shown = charges.charges.filter(({ id }) => !isHidden(id));
  return (
    <section className="venue-inspector-section" ref={section}>
      <SectionHeader title={t("profitability.venue.charges.title")} meta={charges.totalSaid} />
      <List label={t("profitability.venue.charges.title")}>
        {shown.map((charge) =>
          editing.kind === "opened" && editing.id === charge.id ? (
            <FixedChargeOpened
              key={charge.id}
              charge={charge}
              today={today}
              onAnswered={onAnswered}
              onDelete={() => remove(charge)}
              onClosed={() => close(charge.id)}
            />
          ) : (
            <ListRow
              key={charge.id}
              badge={CHARGE_BADGE}
              title={charge.name}
              subtitle={charge.said}
              value={charge.perMonth}
              onSelect={() => setEditing({ kind: "opened", id: charge.id })}
              selectRef={(row) => {
                if (row === null) {
                  rows.current.delete(charge.id);
                } else {
                  rows.current.set(charge.id, row);
                }
              }}
            />
          ),
        )}
        {editing.kind === "creating" ? (
          <FixedChargeCreation
            today={today}
            onCreated={(created) => {
              onAnswered(created);
              close();
            }}
            onCancel={() => close()}
          />
        ) : (
          <ListAddRow onAdd={() => setEditing({ kind: "creating" })}>
            {t("profitability.venue.charges.add")}
          </ListAddRow>
        )}
      </List>
    </section>
  );
}
