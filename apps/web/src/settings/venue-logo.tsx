import {
  ButtonSize,
  CheckIcon,
  IconSearch,
  IconSearchLook,
  iconOfKey,
  Popover,
  StoreIcon,
} from "@comptoir/ui";
import { type ReactElement, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownVenue, VenueChange } from "../api/bindings.ts";
import { iconsProposed } from "../recipes/icon-picker.tsx";
import "./venue-logo.css";

/**
 * The logo of the venue as the core draws it (`ShownVenueMark`): its icon in white on its colour,
 * or the first letter of its name, named as the core says it ("Logo : Cupcake, sur Prune").
 */
function VenueMark({ mark }: { readonly mark: ShownVenue["mark"] }): ReactElement {
  const Drawn = mark.icon === null ? undefined : iconOfKey(mark.icon, StoreIcon);
  return (
    <span className="venue-mark" role="img" aria-label={mark.said} data-venue-colour={mark.colour}>
      {Drawn === undefined ? mark.letter : <Drawn />}
    </span>
  );
}

/**
 * The row "Logo et couleur" of the tab Établissement (`Reglages-etablissement-logo`): the logo,
 * its colour, and "Changer…", which opens the grid of the catalogue searched by the core, by its
 * groups with their bar, then the colours the core offers (`Reglages-etablissement-logo-choix`),
 * on the left of the logo rather than under the button (G-27.25-2).
 * A choice, of an icon or of a colour, is sent at once and shows on the row; the popover stays
 * open, Escape or a press outside closing it. Nothing takes the logo away: none is offered.
 * Given `named`, it is the row "L'en-tête" of the export's tab "Dossier PDF"
 * (`Previsionnel-export-pdf`, CPT-27.16): the logo at 36 points, then the name of the venue and
 * where its logo and its colour come from, the colour and "Changer…" at the end of the row.
 */
export function VenueLogo({
  venue,
  named,
  onChange,
}: {
  readonly venue: ShownVenue;
  /** The name of the venue and what is said under it, the row then that of the export. */
  readonly named?: { readonly name: string; readonly said: string };
  /** Sends a change of the venue: answers nothing once it is kept, or what to say when it was not. */
  readonly onChange: (change: VenueChange) => Promise<string | undefined>;
}): ReactElement {
  const { t } = useTranslation();
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  const colourLabel = `${useId()}colour`;
  const chosen = venue.colours.find(({ key }) => key === venue.mark.colour);

  // The logo, its colour and "Changer…": the popover opens on their left, so that a choice shows
  // on the logo beside it, the window of Réglages being too short to hold it under the button.
  const tools = useRef<HTMLSpanElement>(null);

  async function choose(change: VenueChange): Promise<void> {
    setRefusal(await onChange(change));
  }

  function openOrClose(isOpened: boolean): void {
    setRefusal(undefined);
    if (isOpened) {
      return;
    }
    // Closed, the focus goes back to the button, unless a press outside gave it to a control.
    setTimeout(() => {
      const button = tools.current?.querySelector("button");
      const active = document.activeElement;
      if (button != null && (active === null || active === document.body)) {
        button.focus();
      }
    }, 0);
  }

  return (
    <span
      ref={tools}
      className="venue-logo-tools"
      data-look={named === undefined ? undefined : "head"}
    >
      <VenueMark mark={venue.mark} />
      {named === undefined ? null : (
        <span className="ui-row-text venue-logo-named">
          <b>{named.name}</b>
          <small>{named.said}</small>
        </span>
      )}
      <span className="venue-colour-square" aria-hidden data-venue-colour={venue.mark.colour} />
      <Popover
        trigger={{ label: t("settings.venue.changeLogo"), size: ButtonSize.Small }}
        anchor={tools}
        // On the sheet of the export, under the row, which leaves the logo in view as it changes.
        isUnderTheAnchor={named !== undefined}
        label={t("settings.venue.logo")}
        onOpenChange={openOrClose}
      >
        <div className="venue-logo-grid">
          <IconSearch
            label={t("icons.search")}
            gridLabel={t("icons.grid")}
            search={iconsProposed}
            onChoose={(key) => {
              if (key !== venue.logo) {
                void choose({ logo: key });
              }
            }}
            {...(venue.logo === null ? {} : { current: venue.logo })}
            look={IconSearchLook.Compact}
            byGroups
            groupsLabel={t("icons.groups")}
            nothingFound={t("icons.nothingFound")}
          />
        </div>
        <div className="venue-colours">
          <div className="venue-colours-head">
            <span id={colourLabel}>{t("settings.venue.colour")}</span>
            <span>{chosen?.name}</span>
          </div>
          <fieldset className="venue-colours-set" aria-labelledby={colourLabel}>
            {/* A fieldset is no flex container in older WebKit: the colours stand in a box of their own. */}
            <div className="venue-colours-row">
              {venue.colours.map(({ key, name }) => {
                const isChosen = key === venue.mark.colour;
                return (
                  <button
                    key={key}
                    type="button"
                    className="venue-colour"
                    // Without it, WebKit on macOS leaves a button out of Tab (see button.tsx).
                    tabIndex={0}
                    aria-label={name}
                    aria-pressed={isChosen}
                    data-name={name}
                    data-venue-colour={key}
                    onClick={() => {
                      if (!isChosen) {
                        void choose({ colour: key });
                      }
                    }}
                  >
                    {isChosen ? <CheckIcon /> : null}
                  </button>
                );
              })}
            </div>
          </fieldset>
          <p className="venue-colours-said">{t("settings.venue.colourSaid")}</p>
        </div>
        {refusal === undefined ? null : (
          <p className="venue-logo-refusal" role="alert">
            {refusal}
          </p>
        )}
      </Popover>
    </span>
  );
}
