import { BadgeColour, ClockIcon, HandIcon, type Icon, Tag, ZapIcon } from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownKwhPrice, ShownVenue, ShownWorkSettings } from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { SettingsGroup, SettingsPane, SettingsRow, SettingsSection } from "./settings-parts.tsx";
import { VenueFields } from "./venue-fields.tsx";
import { WorkSettingSheet } from "./work-setting-sheet.tsx";
import {
  KWH_PRICE,
  PRODUCTION_HOURS,
  type SettingValue,
  TARGET_HOURLY_RATE,
  type WorkSettingOf,
} from "./work-settings.ts";
import "./venue-pane.css";

/** The settings of the venue as the core answered them, read together. */
type VenueSettingsRead = {
  readonly venue: ShownVenue;
  readonly work: ShownWorkSettings;
  readonly kwh: ShownKwhPrice;
};

async function readTheVenueSettings(): Promise<VenueSettingsRead> {
  const [venue, work, kwh] = await Promise.all([
    desktopApi.readVenue(),
    desktopApi.readWorkSettings(),
    desktopApi.readKwhPrice(),
  ]);
  return { venue, work, kwh };
}

type SettingBadge = { readonly colour: BadgeColour; readonly icon: Icon };

const RATE_BADGE: SettingBadge = { colour: BadgeColour.Rose, icon: HandIcon };
const HOURS_BADGE: SettingBadge = { colour: BadgeColour.Slate, icon: ClockIcon };
const KWH_BADGE: SettingBadge = { colour: BadgeColour.Signal, icon: ZapIcon };

/** The value of today at the end of the row of its setting: its figure, then its unit, muted. */
function Today({ figure, unit }: { readonly figure: string; readonly unit: string }): ReactElement {
  return (
    <span className="venue-today">
      <b>{figure}</b> <span>{unit}</span>
    </span>
  );
}

/**
 * A line of the history under the setting: its value, "à venir" when it waits for its day, and
 * the days it holds, the past muted.
 */
function HistoryLine({ value }: { readonly value: SettingValue }): ReactElement {
  const { t } = useTranslation();
  return (
    <li className="venue-history-line" data-standing={value.standing}>
      <span className="venue-history-value">{value.label}</span>
      {value.standing === "waiting" ? (
        <Tag icon={ClockIcon}>{t("settings.venue.coming")}</Tag>
      ) : null}
      <span className="venue-history-held">{value.held}</span>
    </li>
  );
}

/**
 * A setting changed from a date (`Reglages-etablissement`): its label and "Changer à partir d'une
 * date", which opens its sheet, then its row, what it is and the value of today at its end, or
 * what the core says in its place, and its history under it.
 */
function DatedSetting<Read>({
  label,
  name,
  said,
  today,
  setting,
  badge,
  read,
  day,
  onAnswered,
}: {
  readonly label: string;
  readonly name: string;
  readonly said: string;
  /** The value of today, none while the setting is not given. */
  readonly today: ReactNode;
  readonly setting: WorkSettingOf<Read>;
  readonly badge: SettingBadge;
  readonly read: Read;
  /** Today at the venue, as a field of a day holds it. */
  readonly day: string;
  readonly onAnswered: (read: Read) => void;
}): ReactElement {
  const { t } = useTranslation();
  const values = setting.valuesOf(read, t);
  return (
    <SettingsSection
      label={label}
      end={
        <WorkSettingSheet
          setting={setting}
          badge={badge}
          read={read}
          today={day}
          onAnswered={onAnswered}
        />
      }
    >
      <SettingsGroup>
        <SettingsRow name={name} said={said}>
          {today}
        </SettingsRow>
        {values.length === 0 ? null : (
          <ul className="venue-history" aria-label={t("settings.venue.history", { name })}>
            {values.map((value) => (
              <HistoryLine key={value.id} value={value} />
            ))}
          </ul>
        )}
      </SettingsGroup>
    </SettingsSection>
  );
}

/** The settings of the venue as read, each write's answer shown from then on. */
function useTheVenueSettings() {
  const asked = useAskedListing(readTheVenueSettings);
  const [venue, setVenue] = useState<ShownVenue | undefined>(undefined);
  const [work, setWork] = useState<ShownWorkSettings | undefined>(undefined);
  const [kwh, setKwh] = useState<ShownKwhPrice | undefined>(undefined);
  useEffect(() => {
    if (asked.listed !== undefined) {
      setVenue(asked.listed.venue);
      setWork(asked.listed.work);
      setKwh(asked.listed.kwh);
    }
  }, [asked.listed]);
  return { asked, venue, work, kwh, setVenue, setWork, setKwh };
}

/** "Le travail", "Les heures de production" and "L'énergie", each with its value and history. */
function DatedSettings({
  work,
  kwh,
  onWork,
  onKwh,
}: {
  readonly work: ShownWorkSettings;
  readonly kwh: ShownKwhPrice;
  readonly onWork: (work: ShownWorkSettings) => void;
  readonly onKwh: (kwh: ShownKwhPrice) => void;
}): ReactElement {
  const { t } = useTranslation();
  const rate = work.targetHourlyRate;
  const hours = work.productionHours;
  const day = work.dayShown;
  return (
    <>
      <DatedSetting
        label={t("settings.venue.work")}
        name={t("settings.venue.rate")}
        said={rate.missing ?? t("settings.venue.rateSaid")}
        today={
          rate.amount === null ? null : (
            <Today figure={rate.amount} unit={t("settings.venue.perHour")} />
          )
        }
        setting={TARGET_HOURLY_RATE}
        badge={RATE_BADGE}
        read={work}
        day={day}
        onAnswered={onWork}
      />
      <DatedSetting
        label={t("settings.venue.productionHours")}
        name={t("settings.venue.hours")}
        said={hours.explanation ?? hours.missing ?? ""}
        today={
          hours.perMonth === null ? null : (
            <Today figure={hours.perMonth} unit={t("settings.venue.perMonth")} />
          )
        }
        setting={PRODUCTION_HOURS}
        badge={HOURS_BADGE}
        read={work}
        day={day}
        onAnswered={onWork}
      />
      <DatedSetting
        label={t("settings.venue.energy")}
        name={t("settings.venue.kwhPrice")}
        said={kwh.amount === null ? t("settings.venue.kwhMissing") : t("settings.venue.kwhSaid")}
        today={
          kwh.amount === null ? null : <Today figure={kwh.amount} unit={t("settings.venue.kwh")} />
        }
        setting={KWH_PRICE}
        badge={KWH_BADGE}
        read={kwh}
        day={day}
        onAnswered={onKwh}
      />
    </>
  );
}

/**
 * The pane Établissement of Réglages (`Reglages-etablissement`, acceptance of 0.3.0-rc.2, CPT-35):
 * the name of the venue, its time zone and its VAT, each saved as it changes; then the target
 * hourly rate, the production hours and the price of the kWh, each the value of today, its
 * history, a value to come marked, and "Changer à partir d'une date". Read again once the database
 * changed or the window takes the focus back, so that the main window and this pane follow each
 * other.
 */
export function VenuePane(): ReactElement {
  const { t } = useTranslation();
  const { asked, venue, work, kwh, setVenue, setWork, setKwh } = useTheVenueSettings();
  if (venue === undefined || work === undefined || kwh === undefined) {
    return (
      <SettingsPane>
        {asked.hasFailed ? (
          <ListingFailure message={t("settings.venue.loadFailed")} onRetry={asked.readAgain} />
        ) : null}
      </SettingsPane>
    );
  }
  return (
    <SettingsPane>
      <VenueFields venue={venue} onChanged={setVenue} />
      <DatedSettings work={work} kwh={kwh} onWork={setWork} onKwh={setKwh} />
    </SettingsPane>
  );
}
