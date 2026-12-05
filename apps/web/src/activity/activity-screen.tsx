import {
  Badge,
  BadgeColour,
  BotIcon,
  Button,
  ButtonVariant,
  type FilterChip,
  FilterChips,
  type Icon,
  Panel,
  TerminalIcon,
  UserIcon,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ShownJournalDay } from "../api/bindings.ts";
import { ListingStatus, useListing } from "../listing/listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import {
  type JournalActor,
  type ShownJournalChange,
  saidActor,
  saidSentence,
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

/** The badge of an actor: the person at a station, an assistant, or the system. */
const BADGE_OF: Record<
  JournalActor["kind"],
  { readonly colour: BadgeColour; readonly icon: Icon }
> = {
  person: { colour: BadgeColour.TypeFournisseur, icon: UserIcon },
  assistant: { colour: BadgeColour.TypeAssistant, icon: BotIcon },
  system: { colour: BadgeColour.TypeFournisseur, icon: TerminalIcon },
};

/** One change: the badge of its actor, who did what, what changed, and the time at the venue. */
function ChangeLine({
  change,
  elementId,
}: {
  readonly change: ShownJournalChange;
  readonly elementId: string;
}): ReactElement {
  const { t } = useTranslation();
  const badge = BADGE_OF[change.actor.kind];
  const detail = change.detailShown;
  return (
    <li id={elementId} tabIndex={-1} className="activity-change">
      <Badge
        colour={badge.colour}
        icon={badge.icon}
        label={t(`activity.actorKind.${change.actor.kind}`)}
      />
      <p className="activity-said">
        <strong>{saidActor(change.actor)}</strong> {saidSentence(t, change)}
        {detail === null ? null : <span className="activity-detail">{detail}</span>}
      </p>
      <time className="activity-time" dateTime={change.happenedAt}>
        {change.time}
      </time>
    </li>
  );
}

function DaySection({
  day,
  idOf,
}: {
  readonly day: ShownJournalDay;
  readonly idOf: (change: ShownJournalChange) => string;
}): ReactElement {
  const headingId = useId();
  return (
    <section className="activity-day" aria-labelledby={headingId}>
      <h2 id={headingId} className="activity-day-heading">
        {day.headingShown}
      </h2>
      <Panel>
        <ul className="activity-changes">
          {day.changes.map((change) => (
            <ChangeLine key={change.id} change={change} elementId={idOf(change)} />
          ))}
        </ul>
      </Panel>
    </section>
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
      <Button
        variant={ButtonVariant.Secondary}
        busy={more.isLoading ? t("activity.loadingMore") : undefined}
        onClick={onMore}
      >
        {t("activity.more")}
      </Button>
    </div>
  );
}

/** That nothing has changed yet. */
function NoChange(): ReactElement {
  const { t } = useTranslation();
  return (
    <Panel>
      <div className="activity-none">
        <p>
          <strong>{t("activity.none")}</strong>
        </p>
        <p>{t("activity.noneExplanation")}</p>
      </div>
    </Panel>
  );
}

function ActorChips({
  actors,
  chip,
  onChange,
}: {
  readonly actors: readonly JournalActor[];
  readonly chip: string;
  readonly onChange: (chip: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const chips: FilterChip[] = [
    { value: EVERY_ACTOR, label: t("activity.all") },
    ...actors.map((actor) => ({
      value: actor.key,
      label: saidActor(actor),
      badge: BADGE_OF[actor.kind],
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
      {read.days.map((day) => (
        // A day may come twice, apart, when entries recorded at once took their numbers out of
        // the order of their times: its first change, unique, names its section.
        <DaySection key={day.changes[0]?.id ?? day.headingShown} day={day} idOf={idOf} />
      ))}
      {read.next === null ? null : <MoreButton more={more} onMore={onMore} />}
    </>
  );
}

/** The screen once the actors are read: the chips, then the changes of the chip chosen. */
function ActivityOfActors({
  actors,
  activity,
}: {
  readonly actors: readonly JournalActor[];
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
      {actors.length === 0 ? null : <ActorChips actors={actors} chip={chip} onChange={choose} />}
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
  return actors.status === ListingStatus.Failed ? (
    <ListingFailure message={t("activity.loadFailed")} onRetry={onRetry} />
  ) : (
    <></>
  );
}

/**
 * The screen Activité: the journal of changes, read only, the latest first, grouped by the day at
 * the venue, each change with the badge of its actor, who did what, what changed and the time;
 * chips keep the changes of one actor, and a button at the end reads the next fifty.
 */
export function ActivityScreen(): ReactElement {
  const { t } = useTranslation();
  // Each try mounts the screen again, which asks the API again.
  const [tries, setTries] = useState(0);
  return (
    <div className="activity">
      <ScreenToolbar title={t("activity.title")} subtitle={t("activity.subtitle")} />
      <Activity key={tries} onRetry={() => setTries((count) => count + 1)} />
    </div>
  );
}
