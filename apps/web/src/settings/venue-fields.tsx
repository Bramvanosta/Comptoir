import {
  Field,
  GlobeIcon,
  Segmented,
  SegmentedSize,
  Select,
  type SelectOption,
} from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, type SubmitEvent, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, ShownTimeZone, ShownVenue, VenueChange } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { type Sent, sent } from "../api/sent.ts";
import { type Listing, ListingStatus, useListing } from "../listing/listing.ts";
import { LONGEST_NAME } from "../typed-lengths.ts";
import { SettingsGroup, SettingsRow } from "./settings-parts.tsx";
import { VenueLogo } from "./venue-logo.tsx";

type NotDone = Exclude<Sent<ShownVenue, ErrorDto>, { data: ShownVenue }>;

/** The two ways of the VAT, as the segmented control names them. */
const Vat = { Subject: "subject", NotSubject: "not-subject" } as const;

/** What is said beside a change of the venue the core refused, or did not answer. */
export function refusalOf(t: TFunction, failed: NotDone): string {
  if ("isUnreachable" in failed) {
    return t("settings.venue.unreachable");
  }
  const { failure } = failed;
  if (failure.kind !== "invalid_input") {
    return t("settings.venue.changeFailed");
  }
  if (failure.data.field === "timeZone") {
    return t("settings.venue.timeZoneRefused");
  }
  if (failure.data.field === "logo") {
    return t("settings.venue.logoRefused");
  }
  if (failure.data.field === "colour") {
    return t("settings.venue.colourRefused");
  }
  return t(
    failure.data.reason === "empty" ? "settings.venue.nameMissing" : "settings.venue.nameRefused",
  );
}

async function listTheZones(): Promise<readonly ShownTimeZone[]> {
  return await desktopApi.listTimeZones();
}

/** The zones of the list, or the venue's own alone until the list is read. */
function zonesOf(listing: Listing<readonly ShownTimeZone[]>, venue: ShownVenue): SelectOption[] {
  const own = { value: venue.timeZone, label: venue.timeZoneShown };
  if (listing.status !== ListingStatus.Listed) {
    return [own];
  }
  const listed = listing.listed.map((zone) => ({ value: zone.name, label: zone.shown }));
  return listed.some((zone) => zone.value === venue.timeZone) ? listed : [own, ...listed];
}

/**
 * The name of the venue in its field, sent as typed once it is left or Return is pressed, when it
 * differs from the name the core holds. A name the core refuses is said on the field, which keeps
 * what was typed; the name the core answers is shown again once it changes.
 */
function VenueName({
  venue,
  onChanged,
}: {
  readonly venue: ShownVenue;
  readonly onChanged: (venue: ShownVenue) => void;
}): ReactElement {
  const { t } = useTranslation();
  const held = venue.name ?? "";
  const [typed, setTyped] = useState({ given: held, text: held });
  const [error, setError] = useState<string | undefined>(undefined);
  // The name read again takes the field only when it differs from the one it was given.
  if (typed.given !== held) {
    setTyped({ given: held, text: held });
  }

  // The name under way: Return then leaving the field sends it once.
  const underWay = useRef<string | undefined>(undefined);

  async function rename(): Promise<void> {
    const name = typed.text;
    if (name === held) {
      setError(undefined);
      return;
    }
    if (underWay.current === name) {
      return;
    }
    underWay.current = name;
    const changed = await sent(() => answerOrError(desktopApi.changeVenue({ name })));
    underWay.current = undefined;
    if ("data" in changed) {
      setError(undefined);
      onChanged(changed.data);
      return;
    }
    setError(refusalOf(t, changed));
  }

  return (
    <form
      noValidate
      onSubmit={(event: SubmitEvent<HTMLFormElement>) => {
        event.preventDefault();
        void rename();
      }}
    >
      <Field
        label={t("settings.venue.name")}
        isLabelHidden
        value={typed.text}
        placeholder={t("settings.venue.namePlaceholder")}
        maxLength={LONGEST_NAME}
        onValueChange={(text) => setTyped({ given: typed.given, text })}
        onBlur={() => void rename()}
        {...(error === undefined ? {} : { error })}
      />
    </form>
  );
}

/**
 * The venue as the tab Établissement of Réglages shows it (`Reglages-etablissement`), a row each:
 * its name in a text field, its logo and its colour with "Changer…" (`VenueLogo`), its time zone
 * in a pop-up button as wide as its value, and its VAT in a segmented control, each with what it
 * changes said under its name, each sent when it changes, the venue the core answers shown from
 * then on.
 */
export function VenueFields({
  venue,
  onChanged,
}: {
  readonly venue: ShownVenue;
  readonly onChanged: (venue: ShownVenue) => void;
}): ReactElement {
  const { t } = useTranslation();
  const zones = useListing(listTheZones);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);

  /** Sends a change: the venue the core answers is shown, or what to say of its refusal is given. */
  async function sendChange(sentChange: VenueChange): Promise<string | undefined> {
    const changed = await sent(() => answerOrError(desktopApi.changeVenue(sentChange)));
    if ("data" in changed) {
      onChanged(changed.data);
      return undefined;
    }
    return refusalOf(t, changed);
  }

  async function change(sentChange: VenueChange): Promise<void> {
    setRefusal(await sendChange(sentChange));
  }

  return (
    <SettingsGroup>
      <SettingsRow name={t("settings.venue.name")} said={t("settings.venue.nameSaid")}>
        <div className="venue-name">
          <VenueName venue={venue} onChanged={onChanged} />
        </div>
      </SettingsRow>
      <SettingsRow name={t("settings.venue.logo")} said={t("settings.venue.logoSaid")}>
        <VenueLogo venue={venue} onChange={sendChange} />
      </SettingsRow>
      <SettingsRow name={t("settings.venue.timeZone")} said={t("settings.venue.timeZoneHint")}>
        <Select
          label={t("settings.venue.timeZone")}
          isLabelHidden
          options={zonesOf(zones, venue)}
          value={venue.timeZone}
          icon={GlobeIcon}
          isFitted
          onValueChange={(timeZone) => void change({ timeZone })}
          {...(refusal === undefined ? {} : { error: refusal })}
        />
      </SettingsRow>
      <SettingsRow name={t("settings.venue.vat")}>
        <Segmented
          label={t("settings.venue.vat")}
          size={SegmentedSize.Small}
          options={[
            { value: Vat.Subject, label: t("settings.venue.subjectToVat") },
            { value: Vat.NotSubject, label: t("settings.venue.notSubjectToVat") },
          ]}
          value={venue.subjectToVat ? Vat.Subject : Vat.NotSubject}
          onValueChange={(chosen) => void change({ subjectToVat: chosen === Vat.Subject })}
        />
      </SettingsRow>
    </SettingsGroup>
  );
}
