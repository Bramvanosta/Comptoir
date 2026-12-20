import {
  BadgeColour,
  Button,
  ButtonVariant,
  Sheet,
  SheetActions,
  SheetPart,
  SheetRole,
  SheetWidth,
  Tag,
  TriangleAlertIcon,
} from "@comptoir/ui";
import { type ReactElement, type RefObject, useRef } from "react";
import { useTranslation } from "react-i18next";
import { Link } from "react-router";
import "./deletion-refused.css";

/** What keeps a thing from being deleted, named in the sheet with the way to its page. */
export type KeptBy = { readonly key: string; readonly name: string; readonly path: string };

/** Why a thing stays: the sentence of the sheet, and what it names, each a link to its page. */
export type Kept = { readonly said: string; readonly by: readonly KeptBy[] };

/**
 * The sheet that says a thing cannot be deleted (Prune A, "Suppression refusée",
 * `Canal-suppression-refusee`): the signal badge, the thing named in its title, why it stays and
 * what to do as the screen or the core says it, what keeps it, each a tag that links to its page,
 * the tags side by side and wrapping (CPT-9), and "OK", which closes it, the focus back on the
 * opener, or on what had it when the sheet opened. Nothing was written.
 */
export function DeletionRefused({
  title,
  kept,
  opener,
  onClose,
}: {
  /** `Marché ne peut pas être supprimé`. */
  readonly title: string;
  /** Why it stays, the sheet open while it is given. */
  readonly kept: Kept | undefined;
  /** The control that takes the focus back once the sheet closes: the menu "…" it was asked from. */
  readonly opener?: RefObject<HTMLElement | null>;
  readonly onClose: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const ok = useRef<HTMLButtonElement>(null);
  return (
    <Sheet
      title={title}
      {...(kept === undefined ? {} : { text: kept.said })}
      badge={{ colour: BadgeColour.Signal, icon: TriangleAlertIcon }}
      role={SheetRole.AlertDialog}
      width={SheetWidth.Confirmation}
      open={kept !== undefined}
      onOpenChange={(isOpen) => {
        if (!isOpen) {
          onClose();
        }
      }}
      initialFocus={ok}
      {...(opener === undefined ? {} : { opener })}
    >
      {kept === undefined || kept.by.length === 0 ? null : (
        <SheetPart>
          <ul className="deletion-refused-uses">
            {kept.by.map(({ key, name, path }) => (
              <li key={key}>
                <Link to={path}>
                  <Tag>{name}</Tag>
                </Link>
              </li>
            ))}
          </ul>
        </SheetPart>
      )}
      <SheetActions>
        <Button ref={ok} variant={ButtonVariant.Primary} onClick={onClose}>
          {t("removal.ok")}
        </Button>
      </SheetActions>
    </Sheet>
  );
}
