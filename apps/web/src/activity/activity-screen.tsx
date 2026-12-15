import {
  BadgeColour,
  BotIcon,
  Button,
  EmptyState,
  EventRow,
  HistoryIcon,
  List,
  SearchFieldWidth,
  Section,
  SectionHeader,
  Segmented,
  Text,
  TextSize,
  TextTone,
  UserIcon,
} from "@comptoir/ui";
import { type ReactElement, useEffect, useId } from "react";
import { useTranslation } from "react-i18next";
import type { JournalActors, ShownJournalDay, ShownRequests } from "../api/bindings.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { useReadTheSidebarAgain } from "../shell/sidebar-read.ts";
import { COLOUR_OF, ICON_OF } from "./actor-badge.ts";
import { RequestsToValidate } from "./requests-to-validate.tsx";
import { type ShownJournalChange, saidActor, saidObject, saidVerb } from "./said-change.ts";
import {
  askForActors,
  askForRequests,
  ChangesStatus,
  EVERY_ACTOR,
  type MoreChanges,
  type ReadChanges,
  useActivity,
} from "./use-activity.ts";
import "./activity.css";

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
        colour: COLOUR_OF[kind],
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

/**
 * The controls of the toolbar: "Qui", Tout then each actor the core lists, in its order, without a
 * count, and "Chercher" (⌘F), which searches the names of the journal.
 */
function WhoAndSearch({
  actors,
  activity,
}: {
  readonly actors: JournalActors;
  readonly activity: ReturnType<typeof useActivity>;
}): ReactElement {
  const { t } = useTranslation();
  const options = [
    { value: EVERY_ACTOR, label: t("activity.all") },
    ...actors.actors.map(({ actor }) => ({ value: actor.key, label: saidActor(actor) })),
  ];
  return (
    <>
      <Segmented
        label={t("activity.who")}
        options={options}
        value={activity.chip}
        onValueChange={activity.choose}
      />
      <ScreenSearchField
        label={t("activity.search")}
        value={activity.typed}
        onValueChange={activity.type}
        shortcut="⌘F"
        width={SearchFieldWidth.Narrow}
      />
    </>
  );
}

/**
 * The changes read, by day, and the button that reads the next ones while there are; the change
 * the reading says takes the focus once it shows.
 */
function ReadDays({
  read,
  more,
  toFocus,
  onMore,
}: {
  readonly read: ReadChanges;
  readonly more: MoreChanges;
  readonly toFocus: string | undefined;
  readonly onMore: () => void;
}): ReactElement {
  const prefix = useId();
  const idOf = (change: ShownJournalChange) => `${prefix}${change.id}`;
  useEffect(() => {
    if (toFocus !== undefined) {
      document.getElementById(`${prefix}${toFocus}`)?.focus();
    }
  }, [toFocus, prefix]);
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

/** The days of the journal, what a search found none of, or that it could not be read. */
function Journal({
  activity,
  hasNoChange,
}: {
  readonly activity: ReturnType<typeof useActivity>;
  readonly hasNoChange: boolean;
}): ReactElement | null {
  const { t } = useTranslation();
  const { changes, more, readMore, tryAgain, toFocus, isFiltered } = activity;
  if (changes.status === ChangesStatus.Failed) {
    return <ListingFailure message={t("activity.loadFailed")} onRetry={tryAgain} />;
  }
  if (changes.status !== ChangesStatus.Listed) {
    return null;
  }
  if (changes.read.days.length === 0) {
    if (hasNoChange) {
      return null;
    }
    return isFiltered ? (
      <Text tone={TextTone.Muted} size={TextSize.Small}>
        {t("activity.noMatch")}
      </Text>
    ) : null;
  }
  return <ReadDays read={changes.read} more={more} toFocus={toFocus} onMore={readMore} />;
}

/**
 * The screen Activité: the requests to validate on top, then the journal of changes, the latest
 * first, grouped by the day at the venue, each change with the badge of its actor, who did what,
 * what changed and the time. The toolbar says how many requests wait, as the core writes it, and
 * holds "Qui", which keeps the changes of one actor, and "Chercher" (⌘F), which keeps those that
 * name what is typed; a button at the end reads the next fifty. With no change and no request, the
 * empty state. The requests and the actors are read again once the database changed; once a
 * request is decided, the requests, the actors, the journal and the pill of the sidebar are read
 * again at once.
 */
export function ActivityScreen(): ReactElement {
  const { t } = useTranslation();
  // The actors, the requests and the first changes are asked at once.
  const actors = useAskedListing(askForActors);
  const requests = useAskedListing<ShownRequests>(askForRequests);
  const activity = useActivity();
  const readTheSidebarAgain = useReadTheSidebarAgain();
  const listedActors = actors.listed;
  const waiting = requests.listed?.requests ?? [];
  const hasNoChange =
    listedActors !== undefined &&
    listedActors.actors.length === 0 &&
    activity.changes.status === ChangesStatus.Listed &&
    activity.changes.read.days.length === 0 &&
    !activity.isFiltered;
  const added = activity.more.added?.shown ?? "";

  function afterADecision(isDecided: boolean): void {
    requests.readAgain();
    actors.readAgain();
    readTheSidebarAgain();
    if (isDecided) {
      // The line of the decision heads the journal: it takes the focus the row it leaves had.
      activity.readAgain();
    }
  }

  return (
    <>
      <ScreenToolbar title={t("activity.title")} subtitle={requests.listed?.countShown}>
        {listedActors === undefined || listedActors.actors.length === 0 ? null : (
          <WhoAndSearch actors={listedActors} activity={activity} />
        )}
      </ScreenToolbar>
      {listedActors === undefined && actors.hasFailed ? (
        <ListingFailure message={t("activity.loadFailed")} onRetry={actors.readAgain} />
      ) : (
        <div className="activity">
          {requests.listed === undefined && requests.hasFailed ? (
            <ListingFailure
              message={t("activity.requests.loadFailed")}
              onRetry={requests.readAgain}
            />
          ) : null}
          {waiting.length === 0 || requests.listed === undefined ? null : (
            <RequestsToValidate listed={requests.listed} onDecided={afterADecision} />
          )}
          {/* There before a reading, so that what it then says is announced; heard, not shown: the
              changes added show themselves, and the focus goes to the first. */}
          <p className="visually-hidden" role="status" aria-live="polite">
            {added}
          </p>
          {hasNoChange && waiting.length === 0 ? <NoChange /> : null}
          {listedActors === undefined ? null : (
            <Journal activity={activity} hasNoChange={hasNoChange} />
          )}
        </div>
      )}
    </>
  );
}
