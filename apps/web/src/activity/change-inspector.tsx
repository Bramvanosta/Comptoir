import {
  Badge,
  BadgeColour,
  BadgeSize,
  Button,
  ButtonVariant,
  Callout,
  CalloutTone,
  Change,
  HistoryIcon,
  hueOfIcon,
  Inspector,
  iconOfKey,
  Line,
  Lines,
  List,
  ListRow,
  LockIcon,
  type RowBadge,
  Sheet,
  SheetActions,
  SheetRole,
  SheetWidth,
  TruckIcon,
} from "@comptoir/ui";
import { type ReactElement, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownObjectOfAWrite, ShownValueOfAWrite, ShownWriteToUndo } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";

/** The badge of an icon of the catalogue in its hue, else the grey badge of the journal. */
function badgeOfAnIcon(icon: string | null) {
  return icon === null
    ? { colour: BadgeColour.Grey, icon: HistoryIcon }
    : { colour: hueOfIcon(icon, BadgeColour.Grey), icon: iconOfKey(icon, HistoryIcon) };
}

/**
 * The badge of an object of the write: the icon of what a component is made of; a price and an
 * offer the badge of a supplier, whose name the row says; any other the badge of the journal.
 */
function badgeOfAnObject(object: ShownObjectOfAWrite): RowBadge {
  if (object.icon === null && (object.said === "purchasePrice" || object.said === "offer")) {
    return { colour: BadgeColour.TypeFournisseur, icon: TruckIcon, size: BadgeSize.Line };
  }
  return { ...badgeOfAnIcon(object.icon), size: BadgeSize.Line };
}

/** Prune A's `InspectorHeader` of a change: the badge of its object, its title and its subtitle. */
function ChangeHeader({ read }: { readonly read: ShownWriteToUndo }): ReactElement {
  const { colour, icon } = badgeOfAnIcon(read.icon);
  return (
    <header className="request-inspector-head">
      <Badge colour={colour} icon={icon} size={BadgeSize.Large} />
      <div className="request-inspector-names">
        <h2 className="request-inspector-title">{read.title}</h2>
        <p className="request-inspector-subtitle">{read.subtitle}</p>
      </div>
    </header>
  );
}

/** A section of the inspector: its title, its meta, then what it holds. */
function InspectorSection({
  title,
  meta,
  children,
}: {
  readonly title: string;
  readonly meta?: string;
  readonly children: ReactElement;
}): ReactElement {
  const headingId = useId();
  return (
    <section className="request-inspector-section" aria-labelledby={headingId}>
      <h3 id={headingId} className="request-inspector-heading">
        {title}
        {meta === undefined ? null : <small>{meta}</small>}
      </h3>
      {children}
    </section>
  );
}

/**
 * A row of "Le changement": a value titled and detailed as the core writes it, its value before
 * and after in a `Change` beside the title while both hold on one line, else under it; or an
 * object added or removed whole, one row the core titles with its quantity, struck through when
 * removed, with no value after it (acceptance of 0.3.0-rc.2, CPT-34).
 */
function ValueRow({
  object,
  value,
}: {
  readonly object: ShownObjectOfAWrite;
  readonly value: ShownValueOfAWrite;
}): ReactElement {
  const subtitle = value.detail === null ? {} : { subtitle: value.detail };
  if (value.whole !== null) {
    return (
      <ListRow
        badge={badgeOfAnObject(object)}
        title={
          value.whole === "removed" ? (
            <s className="request-inspector-removed">{value.title}</s>
          ) : (
            value.title
          )
        }
        isWrapped
        {...subtitle}
      />
    );
  }
  return (
    <ListRow badge={badgeOfAnObject(object)} title={value.title} isEndWrapping {...subtitle}>
      <Change
        {...(value.before === null ? {} : { before: value.before })}
        {...(value.after === null ? {} : { after: value.after })}
      />
    </ListRow>
  );
}

/** "Le changement": each value of each object of the write, a row each. */
function TheChange({ read }: { readonly read: ShownWriteToUndo }): ReactElement {
  const { t } = useTranslation();
  return (
    <InspectorSection title={t("activity.change.theChange")}>
      <List label={t("activity.change.theChange")}>
        {read.objects.flatMap((object, at) =>
          object.values.map((value, place) => (
            // An object and its values never move in a write read.
            <ValueRow key={`${String(at)} ${String(place)}`} object={object} value={value} />
          )),
        )}
      </List>
    </InspectorSection>
  );
}

/**
 * "Ce que ça change": the recipes the write changed, as the core counts them, each with its cost
 * per unit as the write made it, the cost without the write struck before it; named alone when
 * the core gives no figure.
 */
function WhatItChanges({ read }: { readonly read: ShownWriteToUndo }): ReactElement | null {
  const { t } = useTranslation();
  if (read.recipes.length === 0 || read.notUndone !== null) {
    return null;
  }
  return (
    <InspectorSection title={t("activity.change.whatItChanges")} meta={read.recipesShown}>
      <Lines>
        {read.recipes.map((recipe) => (
          <Line
            key={recipe.recipeId}
            label={recipe.name}
            {...(recipe.detail === null ? {} : { detail: recipe.detail })}
            {...(recipe.after === null ? {} : { before: recipe.after })}
            {...(recipe.now === null ? {} : { value: recipe.now })}
          />
        ))}
      </Lines>
    </InspectorSection>
  );
}

/** What the inspector of a change does with its write: undo it, or take back the undo it is. */
export type ChangeActions = {
  /** Undoes the write read, once the sheet asked: "Annuler le changement". */
  readonly undo: (read: ShownWriteToUndo) => void;
  /** Undoes the undo read, the write it undid back: "Rétablir le changement". */
  readonly restore: (read: ShownWriteToUndo) => void;
  /** Whether the undo of the write, or of its undo, is being sent: its button then waits. */
  readonly isSending: (write: string) => boolean;
  /** What is said of the last undo of a write, sent from this inspector, the core refused. */
  readonly refusalOf: (write: string) => string | undefined;
};

/**
 * The end of the inspector: "Ne s'annule plus" and the sentence of the core when the write does
 * not undo; else "Annuler ce changement", which asks first in the sheet "Annuler ce changement ?"
 * with the core's sentence, "Garder" and "Annuler le changement"; or, for an undo, "Rétablir le
 * changement", which brings back what it undid at once.
 */
function ChangeEnd({
  read,
  actions,
}: {
  readonly read: ShownWriteToUndo;
  readonly actions: ChangeActions;
}): ReactElement {
  const { t } = useTranslation();
  const [isAsking, setIsAsking] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  if (read.notUndone !== null) {
    return (
      <div className="request-inspector-section">
        <Callout
          tone={CalloutTone.Info}
          isCompact
          icon={LockIcon}
          title={t("activity.change.noLongerUndoes")}
        >
          <p>{read.notUndone.said}</p>
        </Callout>
      </div>
    );
  }
  const isAnUndo = read.undoes !== null;
  const refusal = actions.refusalOf(read.write);
  const isSending = actions.isSending(read.write);
  return (
    <div className="request-inspector-section">
      {refusal === undefined ? null : (
        <p className="request-inspector-refusal" role="alert">
          {refusal}
        </p>
      )}
      <div className="request-inspector-actions">
        <Button
          ref={button}
          variant={ButtonVariant.Secondary}
          busy={
            isSending
              ? t(isAnUndo ? "activity.change.restoring" : "activity.change.undoing")
              : undefined
          }
          disabled={isSending}
          onClick={() => (isAnUndo ? actions.restore(read) : setIsAsking(true))}
        >
          {isAnUndo ? t("activity.change.restore") : t("activity.change.undo")}
        </Button>
      </div>
      {isAnUndo ? null : (
        <Sheet
          title={t("activity.change.ask")}
          {...(read.said === null ? {} : { text: read.said })}
          badge={{ colour: BadgeColour.Blue, icon: HistoryIcon }}
          role={SheetRole.AlertDialog}
          width={SheetWidth.Confirmation}
          open={isAsking}
          onOpenChange={setIsAsking}
          opener={button}
        >
          <SheetActions>
            <Button variant={ButtonVariant.Secondary} onClick={() => setIsAsking(false)}>
              {t("activity.change.keep")}
            </Button>
            <Button
              variant={ButtonVariant.Primary}
              disabled={isSending}
              onClick={() => {
                setIsAsking(false);
                actions.undo(read);
              }}
            >
              {t("activity.change.confirm")}
            </Button>
          </SheetActions>
        </Sheet>
      )}
    </div>
  );
}

/**
 * The inspector of the change selected on Activité (CPT-16.13), as `read_write_to_undo` answers
 * it, every word and figure the core's: its header, "Le changement", "Ce que ça change", and
 * whether it undoes. It is read again when another change is selected, once an undo is answered
 * (`readAgain` changes), and once the database changed; the answer of another write, still shown
 * while this one is read, is not shown for it.
 */
export function ChangeInspector({
  write,
  readAgain,
  actions,
}: {
  /** The write read: the change selected, or the undo that undid it. */
  readonly write: string;
  /** A count that changes once the write may have changed, which reads it again. */
  readonly readAgain: number;
  readonly actions: ChangeActions;
}): ReactElement {
  const { t } = useTranslation();
  const read = useAskedListing(() => desktopApi.readWriteToUndo(write), {
    atOnce: `${write} ${String(readAgain)}`,
  });
  const shown = read.listed?.write === write ? read.listed : undefined;
  return (
    <Inspector label={t("activity.change.inspector")} isFocusable>
      {shown === undefined ? (
        read.hasFailed ? (
          <ListingFailure message={t("activity.change.readFailed")} onRetry={read.readAgain} />
        ) : null
      ) : (
        <div className="request-inspector">
          <ChangeHeader read={shown} />
          <TheChange read={shown} />
          <WhatItChanges read={shown} />
          <ChangeEnd key={shown.write} read={shown} actions={actions} />
        </div>
      )}
    </Inspector>
  );
}
