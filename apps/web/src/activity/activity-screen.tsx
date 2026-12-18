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
  Tag,
  Text,
  TextSize,
  TextTone,
  UserIcon,
} from "@comptoir/ui";
import { type ReactElement, useCallback, useEffect, useId, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type {
  JournalActors,
  ShownJournalDay,
  ShownRequests,
  ShownWriteToUndo,
} from "../api/bindings.ts";
import { useAskedListing } from "../listing/asked-listing.ts";
import { ListingFailure } from "../listing/listing-failure.tsx";
import {
  BannerKeys,
  usePendingRemovals,
  useReadAfterARemoval,
} from "../removal/pending-removal.tsx";
import { Path } from "../routes/paths.ts";
import { ScreenSearchField } from "../shell/screen-search-field.tsx";
import { ScreenToolbar } from "../shell/screen-toolbar.tsx";
import { useReadTheSidebarAgain } from "../shell/sidebar-read.ts";
import { COLOUR_OF, ICON_OF } from "./actor-badge.ts";
import { type ChangeActions, ChangeInspector } from "./change-inspector.tsx";
import { RequestInspector } from "./request-inspector.tsx";
import { Decision, RequestsToValidate, useDecisions } from "./requests-to-validate.tsx";
import { type ShownJournalChange, saidActor, saidObject, saidVerb } from "./said-change.ts";
import { UndoSaid, undoneWriteOrSaid } from "./undo-write.ts";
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

/** What the inspector shows: a request, or a change of the journal. */
const Selected = { Request: "request", Change: "change" } as const;

/**
 * What is selected on the screen, opened in the inspector, one at a time: a request by its
 * identifier, or a change by its write.
 */
type SelectedOne =
  | { readonly kind: typeof Selected.Request; readonly id: string }
  | { readonly kind: typeof Selected.Change; readonly write: string };

/** What the lines of the journal select, and which of them is selected. */
type Selection = {
  readonly requestId: string | undefined;
  readonly write: string | undefined;
  readonly onSelectRequest: (id: string) => void;
  readonly onSelectChange: (write: string) => void;
};

/**
 * One change: the badge of its actor, who did what to what, what changed, "Annulé" while an undo
 * undid it, and the time at the venue. The line of a refusal opens its request in the inspector,
 * any other line its change.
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
        ? {
            isSelected: change.write === selection.write,
            onSelect: () => selection.onSelectChange(change.write),
          }
        : {
            isSelected: request === selection.requestId,
            onSelect: () => selection.onSelectRequest(request),
          })}
    >
      {change.undoneBy === null ? null : <Tag>{t("activity.undone")}</Tag>}
    </EventRow>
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

/** The change of a write the journal shows, once it is listed. */
function changeOfTheWrite(changes: Changes, write: string): ShownJournalChange | undefined {
  if (changes.status !== ChangesStatus.Listed) {
    return undefined;
  }
  for (const day of changes.read.days) {
    const found = day.changes.find((change) => change.write === write);
    if (found !== undefined) {
      return found;
    }
  }
  return undefined;
}

/**
 * An undo answered, or the undo of an undo, until the focus has moved after it: the write whose
 * line takes the selection and the focus (the undo, or the write back), the write it leaves, and
 * how many reads of the journal had been answered then.
 */
type AfterAnUndo = {
  readonly write: string;
  readonly from: string;
  readonly settledBefore: number;
};

/** What the core refused of the last undo sent from the inspector, and of which write. */
type Refused = { readonly write: string; readonly said: string };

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
 * the request refused, its line in the journal selected. A change selected, by its line, opens
 * its inspector instead (CPT-16.13), the undo that undid it for a change "Annulé": "Annuler ce
 * changement" asks in a sheet, then undoes it behind the banner of the removals, which offers
 * "Rétablir" and ⇧⌘Z while it shows; "Rétablir le changement" takes an undo back, through that
 * banner while it shows the same undo. Once the core answered, the journal, the requests, the
 * actors, the pill and the inspector are read again, the line of the undo (or of the change back)
 * selected unless another was meanwhile, and focused once read when the focus was nowhere, or,
 * while it is still selected, in the inspector, in the banner or on either line. While the core
 * has not answered an undo, the inspector of its change waits. A refusal of the core is said
 * under the banner, or in the inspector for "Rétablir le changement" sent without one.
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
  const [selected, setSelected] = useState<SelectedOne | undefined>(undefined);
  const selectedId = selected?.kind === Selected.Request ? selected.id : undefined;
  const selectedWrite = selected?.kind === Selected.Change ? selected.write : undefined;
  const selectRequest = useCallback(
    (id: string) => setSelected({ kind: Selected.Request, id }),
    [],
  );
  const selectChange = useCallback(
    (write: string) => setSelected({ kind: Selected.Change, write }),
    [],
  );
  const [afterAnUndo, setAfterAnUndo] = useState<AfterAnUndo | undefined>(undefined);
  // The writes whose undo, or the undo of their undo, the core has not answered: the inspector
  // of each waits, so that a second press sends nothing. The reference answers before a render.
  const [sending, setSending] = useState<ReadonlySet<string>>(new Set());
  const sendingNow = useRef(new Set<string>());
  const [refused, setRefused] = useState<Refused | undefined>(undefined);
  /** Marks the undo of a write as sent, and answers false when it already was. */
  const startSending = (write: string): boolean => {
    if (sendingNow.current.has(write)) {
      return false;
    }
    sendingNow.current.add(write);
    setSending(new Set(sendingNow.current));
    return true;
  };
  const stopSending = (write: string): void => {
    sendingNow.current.delete(write);
    setSending(new Set(sendingNow.current));
  };
  const pending = usePendingRemovals();
  // The request selected as the last render shows it, which the focus after an answer reads.
  const selectedNow = useRef(selectedId);
  selectedNow.current = selectedId;
  // The change selected as the last render shows it, which the focus after an undo reads.
  const selectedWriteNow = useRef(selectedWrite);
  selectedWriteNow.current = selectedWrite;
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
      setSelected((shown) =>
        shown?.kind === Selected.Request && shown.id === id ? undefined : shown,
      );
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

  // Everything an undo changes is read again once the core answered it, from the banner too.
  useReadAfterARemoval(() => {
    requests.readAgain();
    actors.readAgain();
    readTheSidebarAgain();
    setAnswers((count) => count + 1);
    activity.readAgain();
  });

  /**
   * An undo answered: the selection goes from the write it leaves to the one it names, unless
   * another was selected meanwhile, and the journal is read again, after which the focus moves.
   */
  function moved(from: string, write: string): void {
    setSelected((shown) =>
      shown?.kind === Selected.Change && (shown.write === from || shown.write === write)
        ? { kind: Selected.Change, write }
        : shown,
    );
    setAfterAnUndo({ write, from, settledBefore: now.current.settled });
    activity.readAgain();
  }

  /** Gives the focus to the line of a write, when the journal shows it. */
  const focusTheLineOf = (write: string): void => {
    const change = changeOfTheWrite(activity.changes, write);
    const line = change === undefined ? null : document.getElementById(changeIdOf(change.id));
    if (line !== null) {
      focusOn(line);
    }
  };

  const changeActions: ChangeActions = {
    undo: (read: ShownWriteToUndo) => {
      const write = read.write;
      if (!startSending(write)) {
        return;
      }
      setRefused(undefined);
      let undo: string | undefined;
      pending.removeLater({
        id: write,
        message: read.undoneShown,
        page: Path.Activity,
        action: t("activity.change.bannerAction"),
        icon: HistoryIcon,
        keys: BannerKeys.Redo,
        send: async () => {
          const undone = await undoneWriteOrSaid(t, write, UndoSaid.NotUndone);
          stopSending(write);
          if ("said" in undone) {
            return undone.said;
          }
          undo = undone.write;
          moved(write, undone.write);
          return undefined;
        },
        undo: async () => {
          if (undo === undefined) {
            return undefined;
          }
          // Marked already when "Rétablir le changement" acted the banner.
          startSending(undo);
          const back = await undoneWriteOrSaid(t, undo, UndoSaid.NotRestored);
          stopSending(undo);
          if ("said" in back) {
            return back.said;
          }
          moved(undo, write);
          return undefined;
        },
        focusWhenBack: () => focusTheLineOf(write),
      });
    },
    restore: (read: ShownWriteToUndo) => {
      const back = read.undoes;
      if (back === null || !startSending(read.write)) {
        return;
      }
      setRefused(undefined);
      // The banner of this very undo takes it back, and closes; its undo answers the inspector.
      if (pending.act(back)) {
        return;
      }
      void undoneWriteOrSaid(t, read.write, UndoSaid.NotRestored).then((answer) => {
        stopSending(read.write);
        if ("said" in answer) {
          setRefused({ write: read.write, said: answer.said });
        } else {
          moved(read.write, back);
        }
        requests.readAgain();
        actors.readAgain();
        readTheSidebarAgain();
        setAnswers((count) => count + 1);
      });
    },
    isSending: (write) => sending.has(write),
    refusalOf: (write) => (refused?.write === write ? refused.said : undefined),
  };

  // Once the journal is read again after an undo, the focus goes to the line of the write it
  // names when it was nowhere, or, while that write is still the one selected, in the inspector,
  // the banner or either line: another line selected meanwhile keeps it.
  const isReadAfterAnUndo =
    afterAnUndo !== undefined && activity.settled > afterAnUndo.settledBefore;
  useEffect(() => {
    if (afterAnUndo === undefined || !isReadAfterAnUndo) {
      return;
    }
    setAfterAnUndo(undefined);
    const lineOf = (write: string): HTMLElement | null => {
      const change = changeOfTheWrite(activity.changes, write);
      return change === undefined ? null : document.getElementById(changeIdOf(change.id));
    };
    const focused = document.activeElement;
    const isStillSelected = selectedWriteNow.current === afterAnUndo.write;
    const isFocusLeft =
      focused === null ||
      focused === document.body ||
      (isStillSelected &&
        (focused.closest(".ui-inspector, .pending-removal") !== null ||
          [afterAnUndo.write, afterAnUndo.from].some((write) => lineOf(write)?.contains(focused))));
    const line = lineOf(afterAnUndo.write);
    if (isFocusLeft && line !== null) {
      focusOn(line);
    }
  }, [afterAnUndo, isReadAfterAnUndo, activity.changes, changeIdOf]);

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

  const selection: Selection = {
    requestId: selectedId,
    write: selectedWrite,
    onSelectRequest: selectRequest,
    onSelectChange: selectChange,
  };
  // The write the inspector of a change reads: the undo that undid it, for a change "Annulé".
  const writeRead =
    selectedWrite === undefined
      ? undefined
      : (changeOfTheWrite(activity.changes, selectedWrite)?.undoneBy ?? selectedWrite);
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
            onSelect={selectRequest}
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
          {writeRead === undefined ? null : (
            <ChangeInspector write={writeRead} readAgain={answers} actions={changeActions} />
          )}
        </Split>
      )}
    </>
  );
}
