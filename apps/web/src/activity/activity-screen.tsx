import {
  BadgeColour,
  BotIcon,
  Button,
  EmptyState,
  EventRow,
  type FilterChip,
  FilterChips,
  HistoryIcon,
  type Icon,
  List,
  Section,
  SectionHeader,
  UserIcon,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ActorHue, JournalActors, ShownJournalDay } from "../api/bindings.ts";
import { ListingStatus, useListing } from "../listing/listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import {
  type JournalActor,
  type ShownJournalChange,
  saidActor,
  saidObject,
  saidVerb,
} from "./said-change.ts";
import {
  askForActors,
  ChangesStatus,
  EVERY_ACTOR,
  type MoreChanges,
  type ReadChanges,
  useActivity,
} from "./use-activity.ts";
import "./activity.css";

/** The icon of an actor: the person at a station, an assistant, or the system. */
const ICON_OF: Readonly<Record<JournalActor["kind"], Icon>> = {
  person: UserIcon,
  assistant: BotIcon,
  system: HistoryIcon,
};

/** The hue of a badge as the core gives it for an actor (CPT-25.11, P-20). */
const COLOUR_OF: Readonly<Record<ActorHue, BadgeColour>> = {
  slate: BadgeColour.Slate,
  blue: BadgeColour.Blue,
  grey: BadgeColour.Grey,
};

/**
 * The hue of the badge of an actor on the line of a change, which the core gives its chip: the
 * person of every station `slate`, an assistant `blue`, the system `grey`.
 */
const HUE_OF_A_KIND: Readonly<Record<JournalActor["kind"], ActorHue>> = {
  person: "slate",
  assistant: "blue",
  system: "grey",
};

/** One change: the badge of its actor, who did what to what, what changed, and the time at the venue. */
function ChangeLine({
  change,
  elementId,
}: {
  readonly change: ShownJournalChange;
  readonly elementId: string;
}): ReactElement {
  const { t } = useTranslation();
  const { kind } = change.actor;
  return (
    <EventRow
      id={elementId}
      badge={{
        colour: COLOUR_OF[HUE_OF_A_KIND[kind]],
        icon: ICON_OF[kind],
        label: t(`activity.actorKind.${kind}`),
      }}
      actor={saidActor(change.actor)}
      verb={saidVerb(t, change)}
      object={saidObject(change)}
      {...(change.detailShown === null ? {} : { detail: change.detailShown })}
      time={change.time}
      dateTime={change.happenedAt}
      isWrapped
    />
  );
}

/** The changes of a day under its heading, as the core writes it. */
function DaySection({
  day,
  idOf,
}: {
  readonly day: ShownJournalDay;
  readonly idOf: (change: ShownJournalChange) => string;
}): ReactElement {
  return (
    <Section>
      <SectionHeader title={day.headingShown} />
      <List label={day.headingShown}>
        {day.changes.map((change) => (
          <ChangeLine key={change.id} change={change} elementId={idOf(change)} />
        ))}
      </List>
    </Section>
  );
}

/** The button that reads the next changes, and what the last reading said. */
function MoreButton({
  more,
  onMore,
}: {
  readonly more: MoreChanges;
  readonly onMore: () => void;
}): ReactElement {
  const { t } = useTranslation();
  return (
    <div className="activity-more">
      {more.hasFailed ? <p role="alert">{t("activity.moreFailed")}</p> : null}
      <Button busy={more.isLoading ? t("activity.loadingMore") : undefined} onClick={onMore}>
        {t("activity.more")}
      </Button>
    </div>
  );
}

/** That nothing has changed yet: the badges of the actors and of the journal, and a sentence. */
function NoChange(): ReactElement {
  const { t } = useTranslation();
  return (
    <EmptyState
      marks={[
        { colour: BadgeColour.Slate, icon: UserIcon },
        { colour: BadgeColour.Blue, icon: BotIcon },
        { colour: BadgeColour.Grey, icon: HistoryIcon },
      ]}
      title={t("activity.none")}
      text={t("activity.noneExplanation")}
    />
  );
}

/** Tout and a chip per actor, each with its count and an actor's badge in the hue of its kind. */
function ActorChips({
  actors,
  chip,
  onChange,
}: {
  readonly actors: JournalActors;
  readonly chip: string;
  readonly onChange: (chip: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const chips: FilterChip[] = [
    { value: EVERY_ACTOR, label: t("activity.all"), count: actors.countShown },
    ...actors.actors.map(({ actor, countShown, hue }) => ({
      value: actor.key,
      label: saidActor(actor),
      count: countShown,
      badge: { colour: COLOUR_OF[hue], icon: ICON_OF[actor.kind] },
    })),
  ];
  return (
    <FilterChips label={t("activity.chips")} chips={chips} value={chip} onValueChange={onChange} />
  );
}

/** The changes read, by day, and the button that reads the next ones while there are. */
function ReadDays({
  read,
  more,
  onMore,
}: {
  readonly read: ReadChanges;
  readonly more: MoreChanges;
  readonly onMore: () => void;
}): ReactElement {
  const prefix = useId();
  const idOf = (change: ShownJournalChange) => `${prefix}${change.id}`;
  const firstAdded = more.added?.firstId;
  useEffect(() => {
    if (firstAdded !== undefined) {
      document.getElementById(`${prefix}${firstAdded}`)?.focus();
    }
  }, [firstAdded, prefix]);
  return (
    <>
      <div>
        {read.days.map((day) => (
          // A day may come twice, apart, when entries recorded at once took their numbers out of
          // the order of their times: its first change, unique, names its section.
          <DaySection key={day.changes[0]?.id ?? day.headingShown} day={day} idOf={idOf} />
        ))}
      </div>
      {read.next === null ? null : <MoreButton more={more} onMore={onMore} />}
    </>
  );
}

/**
 * The screen once the actors are read: the toolbar, then the chips and the changes of the chip
 * chosen; with no change at all, the empty state and no chip.
 */
function ActivityOfActors({
  actors,
  activity,
}: {
  readonly actors: JournalActors;
  readonly activity: ReturnType<typeof useActivity>;
}): ReactElement {
  const { t } = useTranslation();
  const { chip, choose, changes, more, readMore, tryAgain } = activity;
  const isEmpty =
    changes.status === ChangesStatus.Listed &&
    changes.read.days.length === 0 &&
    chip === EVERY_ACTOR;
  const added = more.added?.shown ?? "";
  return (
    <>
      <ScreenToolbar
        title={t("activity.title")}
        subtitle={isEmpty ? t("activity.noneSubtitle") : t("activity.subtitle")}
      />
      <div className="activity">
        {actors.actors.length === 0 ? null : (
          <ActorChips actors={actors} chip={chip} onChange={choose} />
        )}
        {/* There before a reading, so that what it then says is announced; heard, not shown: the
            changes added show themselves, and the focus goes to the first. */}
        <p className="visually-hidden" role="status" aria-live="polite">
          {added}
        </p>
        {isEmpty ? <NoChange /> : null}
        {changes.status === ChangesStatus.Failed ? (
          <ListingFailure message={t("activity.loadFailed")} onRetry={tryAgain} />
        ) : null}
        {changes.status === ChangesStatus.Listed ? (
          <ReadDays read={changes.read} more={more} onMore={readMore} />
        ) : null}
      </div>
    </>
  );
}

function Activity({ onRetry }: { readonly onRetry: () => void }): ReactElement {
  const { t } = useTranslation();
  // The actors and the first changes are asked at once.
  const actors = useListing(askForActors);
  const activity = useActivity();
  if (actors.status === ListingStatus.Listed) {
    return <ActivityOfActors actors={actors.listed} activity={activity} />;
  }
  return (
    <>
      <ScreenToolbar title={t("activity.title")} subtitle={t("activity.subtitle")} />
      {actors.status === ListingStatus.Failed ? (
        <ListingFailure message={t("activity.loadFailed")} onRetry={onRetry} />
      ) : null}
    </>
  );
}

/**
 * The screen Activité: the journal of changes, read only, the latest first, grouped by the day at
 * the venue, each change with the badge of its actor, who did what, what changed and the time;
 * chips with their counts keep the changes of one actor, and a button at the end reads the next
 * fifty.
 */
export function ActivityScreen(): ReactElement {
  // Each try mounts the screen again, which asks the API again.
  const [tries, setTries] = useState(0);
  return <Activity key={tries} onRetry={() => setTries((count) => count + 1)} />;
}
