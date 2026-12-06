import {
  Badge,
  BadgeColour,
  BadgeSize,
  Callout,
  CalloutTone,
  ClockIcon,
  Content,
  Figure,
  HandIcon,
  type Icon,
  Inspector,
  Line,
  Lines,
  Panel,
  RowTone,
  Section,
  SectionHeader,
  Split,
  Text,
  TextSize,
  TextTone,
} from "@comptoir/ui";
import { type ReactElement, type ReactNode, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  ShownFixedCharges,
  ShownVenue,
  ShownWorkSettings,
  ShownWorkshopHourlyCost,
} from "../api/bindings.ts";
import { desktopApi } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { useReadAfterARemoval } from "../removal/pending-removal.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { ProfitabilityEntry, useProfitabilityInTheSidebar } from "./profitability-entries.tsx";
import { FixedCharges } from "./fixed-charges.tsx";
import { VenueFields } from "./venue-fields.tsx";
import { WorkSettingSheet } from "./work-setting-sheet.tsx";
import { PRODUCTION_HOURS, TARGET_HOURLY_RATE, type WorkSettingOf } from "./work-settings.ts";
import { WorkshopHourlyCost } from "./workshop-hourly-cost.tsx";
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

const RATE_BADGE = { colour: BadgeColour.Rose, icon: HandIcon } as const;
const HOURS_BADGE = { colour: BadgeColour.Slate, icon: ClockIcon } as const;

/**
 * The head of a setting's panel: its label and the figure of today, or the core's sentence in its
 * place while the setting is not given, and its badge at the end.
 */
function FigureHead({
  label,
  figure,
  unit,
  missing,
  badge,
}: {
  readonly label: string;
  readonly figure: string | null;
  readonly unit: string;
  readonly missing: string | null;
  readonly badge: { readonly colour: BadgeColour; readonly icon: Icon };
}): ReactElement {
  return (
    <div className="venue-figure-head">
      <div className="venue-figure">
        <span className="ui-label">{label}</span>
        {figure === null ? (
          <Text tone={TextTone.Muted}>{missing}</Text>
        ) : (
          <Figure value={figure} unit={unit} />
        )}
      </div>
      <Badge colour={badge.colour} icon={badge.icon} size={BadgeSize.Head} />
    </div>
  );
}

/** The history of a setting under its figure: each value and the days it holds, the past muted. */
function HistoryLines({
  setting,
  work,
}: {
  readonly setting: WorkSettingOf;
  readonly work: ShownWorkSettings;
}): ReactElement | null {
  const values = setting.valuesOf(work);
  if (values.length === 0) {
    return null;
  }
  return (
    <div className="venue-history">
      <Lines>
        {values.map((value) => (
          <Line
            key={value.id}
            label={value.label}
            value={value.held}
            valueTone={value.standing === "past" ? RowTone.Muted : RowTone.Plain}
          />
        ))}
      </Lines>
    </div>
  );
}

/** A setting of the work: its section, its button that opens its sheet, and its panel. */
function SettingSection({
  title,
  setting,
  badge,
  work,
  onAnswered,
  children,
}: {
  readonly title: string;
  readonly setting: WorkSettingOf;
  readonly badge: { readonly colour: BadgeColour; readonly icon: Icon };
  readonly work: ShownWorkSettings;
  readonly onAnswered: (work: ShownWorkSettings) => void;
  readonly children: ReactNode;
}): ReactElement {
  return (
    <Section>
      <SectionHeader
        title={title}
        actions={
          <WorkSettingSheet setting={setting} badge={badge} work={work} onAnswered={onAnswered} />
        }
      />
      <Panel>
        {/* One child of the panel, whose own gaps are those of the mockup. */}
        <div>{children}</div>
      </Panel>
    </Section>
  );
}

/** "Le travail": the target hourly rate of today, its history and what it is. */
function TheWork({
  work,
  onAnswered,
}: {
  readonly work: ShownWorkSettings;
  readonly onAnswered: (work: ShownWorkSettings) => void;
}): ReactElement {
  const { t } = useTranslation();
  const rate = work.targetHourlyRate;
  return (
    <SettingSection
      title={t("profitability.venue.work")}
      setting={TARGET_HOURLY_RATE}
      badge={RATE_BADGE}
      work={work}
      onAnswered={onAnswered}
    >
      <FigureHead
        label={t("profitability.venue.rate")}
        figure={rate.amount}
        unit={t("profitability.venue.perHour")}
        missing={rate.missing}
        badge={RATE_BADGE}
      />
      <HistoryLines setting={TARGET_HOURLY_RATE} work={work} />
      <div className="venue-said">
        <Text tone={TextTone.Muted} size={TextSize.Small}>
          {t("profitability.venue.rateSaid")}
        </Text>
      </div>
    </SettingSection>
  );
}

/** "Les heures de production": the hours of a month today, how they are counted, their history. */
function TheProductionHours({
  work,
  onAnswered,
}: {
  readonly work: ShownWorkSettings;
  readonly onAnswered: (work: ShownWorkSettings) => void;
}): ReactElement {
  const { t } = useTranslation();
  const hours = work.productionHours;
  return (
    <SettingSection
      title={t("profitability.venue.productionHours")}
      setting={PRODUCTION_HOURS}
      badge={HOURS_BADGE}
      work={work}
      onAnswered={onAnswered}
    >
      <FigureHead
        label={t("profitability.venue.hours")}
        figure={hours.perMonth}
        unit={t("profitability.venue.perMonth")}
        missing={hours.missing}
        badge={HOURS_BADGE}
      />
      {hours.explanation === null ? null : (
        <div className="venue-explanation">
          <Callout tone={CalloutTone.Info} isCompact>
            <p>{hours.explanation}</p>
          </Callout>
        </div>
      )}
      <HistoryLines setting={PRODUCTION_HOURS} work={work} />
    </SettingSection>
  );
}

/**
 * The venue, its work and its charges as read, each write's answer shown from then on, the hourly
 * cost of the workshop that of the last answer that carries it; read again once the database
 * changed, the window takes the focus back, or a charge deleted is sent.
 */
function useTheVenue() {
  const asked = useAskedListing(readTheVenue);
  useReadAfterARemoval(asked.readAgain);
  const [venue, setVenue] = useState<ShownVenue | undefined>(undefined);
  const [work, setWork] = useState<ShownWorkSettings | undefined>(undefined);
  const [charges, setCharges] = useState<ShownFixedCharges | undefined>(undefined);
  const [workshop, setWorkshop] = useState<ShownWorkshopHourlyCost | undefined>(undefined);
  useEffect(() => {
    if (asked.listed !== undefined) {
      setVenue(asked.listed.venue);
      setWork(asked.listed.work);
      setCharges(asked.listed.charges);
      setWorkshop(asked.listed.charges.workshopHourlyCost);
    }
  }, [asked.listed]);
  const workAnswered = (answered: ShownWorkSettings): void => {
    setWork(answered);
    setWorkshop(answered.workshopHourlyCost);
  };
  const chargesAnswered = (answered: ShownFixedCharges): void => {
    setCharges(answered);
    setWorkshop(answered.workshopHourlyCost);
  };
  return { asked, venue, work, charges, workshop, setVenue, workAnswered, chargesAnswered };
}

/**
 * Établissement, the second entry of Rentabilité (`Etablissement`): its toolbar, then the venue,
 * its name, its time zone and its VAT, each saved when it changes; the work, the target hourly
 * rate; and the production hours, each the value of today with its history and its sentence, and
 * its sheet that changes it from a date; beside them, its inspector, the hourly cost of the
 * workshop and the fixed charges. Every figure and sentence of them is the core's.
 */
export function VenueScreen(): ReactElement {
  const { t } = useTranslation();
  useProfitabilityInTheSidebar(ProfitabilityEntry.Venue);
  const { asked, venue, work, charges, workshop, setVenue, workAnswered, chargesAnswered } =
    useTheVenue();
  const toolbar = (
    <ScreenToolbar
      title={t("profitability.entries.venue.title")}
      subtitle={t("profitability.venue.subtitle")}
    />
  );
  if (
    venue === undefined ||
    work === undefined ||
    charges === undefined ||
    workshop === undefined
  ) {
    return (
      <>
        {toolbar}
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
  return (
    <>
      {toolbar}
      <Split>
        <Content>
          <Section>
            <SectionHeader title={t("profitability.venue.theVenue")} />
            <Panel>
              <VenueFields venue={venue} onChanged={setVenue} />
            </Panel>
          </Section>
          <TheWork work={work} onAnswered={workAnswered} />
          <TheProductionHours work={work} onAnswered={workAnswered} />
        </Content>
        <Inspector label={t("profitability.venue.inspector")}>
          <div className="venue-inspector">
            <WorkshopHourlyCost cost={workshop} />
            <FixedCharges charges={charges} onAnswered={chargesAnswered} />
          </div>
        </Inspector>
      </Split>
    </>
  );
}
