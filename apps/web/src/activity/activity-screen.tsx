import {
  BadgeColour,
  BotIcon,
  Button,
  Content,
  EmptyState,
  EventRow,
  HistoryIcon,
  List,
  SearchFieldWidth,
  Section,
  SectionHeader,
  Segmented,
  Split,
  Text,
  TextSize,
  TextTone,
  UserIcon,
} from "@comptoir/ui";
import { type ReactElement, useCallback, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { JournalActors, ShownJournalDay, ShownRequests } from "../api/bindings.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { useReadTheSidebarAgain } from "../shell/sidebar-read.ts";
import { COLOUR_OF, ICON_OF } from "./actor-badge.ts";
import { RequestInspector } from "./request-inspector.tsx";
import { Decision, RequestsToValidate, useDecisions } from "./requests-to-validate.tsx";
import { type ShownJournalChange, saidActor, saidObject, saidVerb } from "./said-change.ts";
import {
  askForActors,
  askForRequests,
  type Changes,
  ChangesStatus,
  EVERY_ACTOR,
  type MoreChanges,
  type ReadChanges,
  useActivity,
} from "./use-activity.ts";
import "./activity.css";

/** What is selected on the screen, opened in the inspector: a request, by its identifier. */
type Selection = {
  readonly selectedId: string | undefined;
  readonly onSelect: (id: string) => void;
};

/**
 * One change: the badge of its actor, who did what to what, what changed, and the time at the
 * venue. The line of a refusal opens its request in the inspector.
 */
function ChangeLine({
  change,
  elementId,
  selection,
}: {
  readonly change: ShownJournalChange;
  readonly elementId: string;
  readonly selection: Selection;
}): ReactElement {
  const { t } = useTranslation();
  const { kind } = change.actor;
  const { request } = change;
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
      {...(request === null
        ? {}
        : {
            isSelected: request === selection.selectedId,
            onSelect: () => selection.onSelect(request),
          })}
    />
  );
}

/** The changes of a day under its heading, as the core writes it. */
function DaySection({
  day,
  idOf,
  selection,
}: {
  readonly day: ShownJournalDay;
  readonly idOf: (change: ShownJournalChange) => string;
  readonly selection: Selection;
}): ReactElement {
  return (
    <Section>
      <SectionHeader title={day.headingShown} />
      <List label={day.headingShown}>
        {day.changes.map((change) => (
          <ChangeLine
            key={change.id}
            change={change}
            elementId={idOf(change)}
            selection={selection}
          />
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
        value={activity.actor}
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
 * The changes read, by day, and the button that reads the next ones while there are; the first
 * change the last reading of the next ones added takes the focus once it shows.
 */
function ReadDays({
  read,
  more,
  toFocus,
  idOf,
  selection,
  onMore,
}: {
  readonly read: ReadChanges;
  readonly more: MoreChanges;
  readonly toFocus: string | undefined;
  readonly idOf: (id: string) => string;
  readonly selection: Selection;
  readonly onMore: () => void;
}): ReactElement {
  useEffect(() => {
    if (toFocus !== undefined) {
      document.getElementById(idOf(toFocus))?.focus();
    }
  }, [toFocus, idOf]);
  return (
    <>
      <div>
        {read.days.map((day) => (
          // A day may come twice, apart, when entries recorded at once took their numbers out of
          // the order of their times: its first change, unique, names its section.
          <DaySection
            key={day.changes[0]?.id ?? day.headingShown}
            day={day}
            idOf={(change) => idOf(change.id)}
            selection={selection}
          />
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
  idOf,
  selection,
}: {
  readonly activity: ReturnType<typeof useActivity>;
  readonly hasNoChange: boolean;
  readonly idOf: (id: string) => string;
  readonly selection: Selection;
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
  return (
    <ReadDays
      read={changes.read}
      more={more}
      toFocus={toFocus}
      idOf={idOf}
      selection={selection}
      onMore={readMore}
    />
  );
}

/**
 * A request decided, until the focus has moved after it: the request and its answer, the write
 * that journaled the decision, the request listed after it (else before it) when it was decided,
 * and how many reads of the journal had been answered then.
 */
type AfterADecision = {
  readonly id: string;
  readonly decision: Decision;
  readonly written: string;
  readonly nextId: string | undefined;
  readonly settledBefore: number;
};

/** The first change the journal shows, once it is listed. */
function firstChange(changes: Changes): ShownJournalChange | undefined {
  return changes.status === ChangesStatus.Listed ? changes.read.days[0]?.changes[0] : undefined;
}

/** Gives the focus to an element, made focusable by script alone when it is not already. */
function focusOn(element: HTMLElement): void {
  if (!element.hasAttribute("tabindex")) {
    element.setAttribute("tabindex", "-1");
  }
  element.focus();
}

/**
 * The screen Activité: the requests to validate on top, then the journal of changes, the latest
 * first, grouped by the day at the venue, each change with the badge of its actor, who did what,
 * what changed and the time. The toolbar says how many requests wait, as the core writes it, else
 * what the journal is, or that it is empty; it holds "Qui", which keeps the changes of one actor,
 * and "Chercher" (⌘F), which keeps those that name what is typed; a button at the end reads the
 * next fifty. With no change and no request, the empty state. The requests, the actors and the
 * journal are read again once the database changed; once a request is answered, the requests, the
 * actors and the pill of the sidebar are read again at once, and the journal too once the request
 * is decided. Once both are read, and while the focus is still on the decided row, in the
 * inspector that shows it, or nowhere, it goes to the line of the decision when it heads the
 * journal (its write the one the core answered), else to the same answer of the request listed
 * after it (else before it), else to "À valider", else to the first day of the journal, else to
 * the screen; another request opened meanwhile keeps the focus. A request selected,
 * by its row or by the line of its refusal, opens its inspector at the right (CPT-16.21), which
 * answers it as its row does; once accepted, the inspector closes, and once refused, it shows
 * the request refused, its line in the journal selected.
 */
export function ActivityScreen(): ReactElement {
  const { t } = useTranslation();
  // The actors, the requests and the first changes are asked at once.
  const actors = useAskedListing(askForActors);
  const requests = useAskedListing<ShownRequests>(askForRequests);
  const activity = useActivity();
  const readTheSidebarAgain = useReadTheSidebarAgain();
  const prefix = useId();
  const changeIdOf = useCallback((id: string) => `${prefix}change-${id}`, [prefix]);
  const requestIdOf = useCallback((id: string) => `${prefix}request-${id}`, [prefix]);
  const screen = useRef<HTMLDivElement>(null);
  const requestsPart = useRef<HTMLDivElement>(null);
  const [afterADecision, setAfterADecision] = useState<AfterADecision | undefined>(undefined);
  const [selectedId, setSelectedId] = useState<string | undefined>(undefined);
  // The request selected as the last render shows it, which the focus after an answer reads.
  const selectedNow = useRef(selectedId);
  selectedNow.current = selectedId;
  // How many answers were given: the inspector reads its request again after each.
  const [answers, setAnswers] = useState(0);
  const listedActors = actors.listed;
  const waiting = requests.listed?.requests ?? [];
  // What an answer reads once the core answered it, which may be renders after it was given.
  const now = useRef({ waiting, settled: activity.settled });
  now.current = { waiting, settled: activity.settled };
  const hasNoChange =
    listedActors !== undefined &&
    listedActors.actors.length === 0 &&
    activity.changes.status === ChangesStatus.Listed &&
    activity.changes.read.days.length === 0 &&
    !activity.isFiltered;
  const added = activity.more.added?.shown ?? "";

  function answered(id: string, decision: Decision, written: string | undefined): void {
    requests.readAgain();
    actors.readAgain();
    readTheSidebarAgain();
    setAnswers((count) => count + 1);
    if (written === undefined) {
      return;
    }
    // A request accepted is told by the lines of its operation: its inspector closes.
    if (decision === Decision.Accept) {
      setSelectedId((selected) => (selected === id ? undefined : selected));
    }
    const listed = now.current.waiting;
    const place = listed.findIndex((request) => request.id === id);
    setAfterADecision({
      id,
      decision,
      written,
      nextId: place === -1 ? undefined : (listed[place + 1] ?? listed[place - 1])?.id,
      settledBefore: now.current.settled,
    });
    activity.readAgain();
  }

  const decisions = useDecisions(answered);

  // Once the journal is read again and the requests no longer hold the one decided, or could not
  // be read again, the focus moves, unless the person took it elsewhere: to the line of the
  // decision when it heads the journal, else to a place that stays whatever "Qui" and "Chercher"
  // keep and whatever failed to be read.
  const isJournalRead =
    afterADecision !== undefined && activity.settled > afterADecision.settledBefore;
  const areRequestsRead =
    afterADecision !== undefined &&
    !requests.isAsking &&
    (requests.hasFailed || !waiting.some((request) => request.id === afterADecision.id));
  useEffect(() => {
    if (afterADecision === undefined || !isJournalRead || !areRequestsRead) {
      return;
    }
    setAfterADecision(undefined);
    // The focus was left behind by the answer only when it is nowhere, in the row of the request
    // decided, or in the inspector while it still shows that request: another request the person
    // opened meanwhile keeps it.
    const focused = document.activeElement;
    const isFocusLeft =
      focused === null ||
      focused === document.body ||
      document.getElementById(requestIdOf(afterADecision.id))?.contains(focused) === true ||
      (focused.closest(".ui-inspector") !== null && selectedNow.current === afterADecision.id);
    if (!isFocusLeft) {
      return;
    }
    const first = firstChange(activity.changes);
    const line =
      first?.write === afterADecision.written
        ? document.getElementById(changeIdOf(first.id))
        : null;
    const answers =
      afterADecision.nextId === undefined
        ? undefined
        : document
            .getElementById(requestIdOf(afterADecision.nextId))
            ?.querySelectorAll<HTMLButtonElement>("button:not(.ui-row-open)");
    const sameAnswer = answers?.[afterADecision.decision === Decision.Refuse ? 0 : 1];
    const toValidate = requestsPart.current?.querySelector<HTMLElement>(".ui-section-title");
    const firstDay = [
      ...(screen.current?.querySelectorAll<HTMLElement>(".ui-section-title") ?? []),
    ].find((heading) => requestsPart.current?.contains(heading) !== true);
    const target = line ?? sameAnswer ?? toValidate ?? firstDay ?? screen.current;
    if (target !== null) {
      focusOn(target);
    }
  }, [afterADecision, isJournalRead, areRequestsRead, activity.changes, changeIdOf, requestIdOf]);

  const selection: Selection = { selectedId, onSelect: setSelectedId };
  const screenShown = (
    <div ref={screen} className="activity">
      {requests.listed === undefined && requests.hasFailed ? (
        <ListingFailure message={t("activity.requests.loadFailed")} onRetry={requests.readAgain} />
      ) : null}
      {waiting.length === 0 || requests.listed === undefined ? null : (
        <div ref={requestsPart}>
          <RequestsToValidate
            listed={requests.listed}
            elementIdOf={requestIdOf}
            decisions={decisions}
            selectedId={selectedId}
            onSelect={setSelectedId}
          />
        </div>
      )}
      {/* There before a reading, so that what it then says is announced; heard, not shown: the
          changes added show themselves, and the focus goes to the first. */}
      <p className="visually-hidden" role="status" aria-live="polite">
        {added}
      </p>
      {/* Nothing changed and no request waits: said once the requests are read, never beside
          a failure to read them. */}
      {hasNoChange && requests.listed !== undefined && waiting.length === 0 ? <NoChange /> : null}
      {listedActors === undefined ? null : (
        <Journal
          activity={activity}
          hasNoChange={hasNoChange}
          idOf={changeIdOf}
          selection={selection}
        />
      )}
    </div>
  );

  const subtitle =
    requests.listed === undefined
      ? undefined
      : waiting.length > 0
        ? requests.listed.countShown
        : hasNoChange
          ? t("activity.noneSubtitle")
          : listedActors !== undefined && listedActors.actors.length > 0
            ? t("activity.subtitle")
            : undefined;

  return (
    <>
      <ScreenToolbar title={t("activity.title")} subtitle={subtitle}>
        {listedActors === undefined || listedActors.actors.length === 0 ? null : (
          <WhoAndSearch actors={listedActors} activity={activity} />
        )}
      </ScreenToolbar>
      {listedActors === undefined && actors.hasFailed ? (
        <Content>
          <ListingFailure message={t("activity.loadFailed")} onRetry={actors.readAgain} />
        </Content>
      ) : (
        // The content stays where it is whether a request is selected or not: what it holds keeps
        // its state and its focus.
        <Split>
          <Content>{screenShown}</Content>
          {selectedId === undefined ? null : (
            <RequestInspector id={selectedId} readAgain={answers} decisions={decisions} />
          )}
        </Split>
      )}
    </>
  );
}
