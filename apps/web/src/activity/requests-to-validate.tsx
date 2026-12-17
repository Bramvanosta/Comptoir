import { List, type RequestAnswer, RequestRow, Section, SectionHeader } from "@comptoir/ui";
import type { TFunction } from "i18next";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, ShownRequest, ShownRequests } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { COLOUR_OF, ICON_OF } from "./actor-badge.ts";
import { saidActor } from "./said-change.ts";

/** The two answers to a request. */
export const Decision = { Accept: "accept", Refuse: "refuse" } as const;
export type Decision = (typeof Decision)[keyof typeof Decision];

/** Where a request is answered from: its row in "À valider", or its inspector. */
export const AnsweredFrom = { Row: "row", Inspector: "inspector" } as const;
export type AnsweredFrom = (typeof AnsweredFrom)[keyof typeof AnsweredFrom];

/** The answer under way: which request, and which answer. */
type Deciding = { readonly id: string; readonly decision: Decision };

/**
 * Why the core refused an answer, as it writes it (`said`): a request unknown, decided already or
 * changed since, an answer the core takes from a person only, or an operation its own rules refuse
 * now. Any other failure is not a refusal of the answer: the row says it was not sent.
 */
function refusalSaid(error: ErrorDto): string | undefined {
  switch (error.kind) {
    case "unknown_request":
    case "no_longer_waiting":
    case "changed_since":
    case "not_an_assistant":
    case "not_a_person":
    case "operation_refused":
      return error.data.said;
    default:
      return undefined;
  }
}

/** Sends the answer to the request; what the core refused it with, or that it was not reached. */
function decide(id: string, decision: Decision) {
  return sent(() =>
    answerOrError(
      decision === Decision.Accept ? desktopApi.acceptRequest(id) : desktopApi.refuseRequest(id),
    ),
  );
}

/** Why the last answer to a request was refused, where it was given, and whether it is said again. */
type Refusal = { readonly said: string; readonly from: AnsweredFrom; readonly isAgain: boolean };

/**
 * The answers to the requests, given from their rows or from the inspector, one at a time: the
 * one under way, the requests the core decided, which the requests listed may still hold, and why
 * the last answer to each was refused. `onDecided` reads again what an answer changed, given the
 * request, the answer and, once the core decided it, the write that journaled the decision.
 */
export function useDecisions(
  onDecided: (id: string, decision: Decision, written: string | undefined) => void,
) {
  const { t } = useTranslation();
  const [deciding, setDeciding] = useState<Deciding | undefined>(undefined);
  const [decided, setDecided] = useState<ReadonlySet<string>>(new Set());
  const [refusals, setRefusals] = useState<Readonly<Record<string, Refusal>>>({});

  async function answer(id: string, decision: Decision, from: AnsweredFrom): Promise<void> {
    setDeciding({ id, decision });
    const outcome = await decide(id, decision);
    const refusal =
      "data" in outcome
        ? undefined
        : (("failure" in outcome ? refusalSaid(outcome.failure) : undefined) ??
          t("activity.requests.notSent"));
    setRefusals((kept) => {
      const { [id]: last, ...others } = kept;
      if (refusal === undefined) {
        return others;
      }
      // The same refusal again ends on a no-break space every other time, so that the alert
      // changes and a screen reader says it again.
      const isAgain = last?.said === refusal && last.from === from && !last.isAgain;
      return { ...others, [id]: { said: refusal, from, isAgain } };
    });
    if (refusal === undefined) {
      setDecided((kept) => new Set(kept).add(id));
    }
    setDeciding(undefined);
    onDecided(id, decision, "data" in outcome ? outcome.data.write : undefined);
  }

  return {
    /**
     * The answer of a request as its button gives it: its words, what it does, what it says while
     * under way; one answer at a time, the other ones waiting for it, and a request decided keeps
     * both its answers disabled while the requests listed hold it.
     */
    answerOf(id: string, decision: Decision, from: AnsweredFrom, label: string): RequestAnswer {
      const isUnderWay = deciding?.id === id && deciding.decision === decision;
      return {
        label,
        onPress: () => void answer(id, decision, from),
        busy: isUnderWay
          ? t(
              decision === Decision.Refuse
                ? "activity.requests.refusing"
                : "activity.requests.accepting",
            )
          : undefined,
        isDisabled: decided.has(id) || (deciding !== undefined && !isUnderWay),
      };
    },
    /** Why the last answer given from there to the request was refused; none when it was not. */
    refusalOf(id: string, from: AnsweredFrom): string | undefined {
      const refusal = refusals[id];
      if (refusal === undefined || refusal.from !== from) {
        return undefined;
      }
      return `${refusal.said}${refusal.isAgain ? "\u00A0" : ""}`;
    },
  };
}

export type Decisions = ReturnType<typeof useDecisions>;

/** "Refuser" then "Valider" of a request, from its row. */
function answersOfARow(t: TFunction, decisions: Decisions, id: string) {
  return {
    refuse: decisions.answerOf(
      id,
      Decision.Refuse,
      AnsweredFrom.Row,
      t("activity.requests.refuse"),
    ),
    accept: decisions.answerOf(
      id,
      Decision.Accept,
      AnsweredFrom.Row,
      t("activity.requests.accept"),
    ),
  };
}

/** One request, its sentence and its detail as the core writes them, and its two answers. */
function RequestLine({
  request,
  elementId,
  decisions,
  isSelected,
  onSelect,
}: {
  readonly request: ShownRequest;
  readonly elementId: string;
  readonly decisions: Decisions;
  readonly isSelected: boolean;
  readonly onSelect: () => void;
}): ReactElement {
  const { t } = useTranslation();
  const { kind } = request.actor;
  return (
    <RequestRow
      id={elementId}
      badge={{
        colour: COLOUR_OF[kind],
        icon: ICON_OF[kind],
        label: t(`activity.actorKind.${kind}`),
      }}
      actor={saidActor(request.actor)}
      verb={request.verbShown}
      object={request.objectShown}
      detail={request.detailShown}
      refusal={decisions.refusalOf(request.id, AnsweredFrom.Row)}
      {...answersOfARow(t, decisions, request.id)}
      isSelected={isSelected}
      onSelect={onSelect}
    />
  );
}

/**
 * "À valider" and its count, then the requests waiting, the earliest asked first, as the core lists
 * them, in a list drawn with the raspberry border. "Valider" accepts a request and "Refuser"
 * refuses it, one answer at a time, through `decisions`, which the inspector shares. A refusal of
 * the core is said on the row, which stays while the request waits, and said again when the same
 * refusal comes again. A request is selected by its sentence, or a click on its row, which opens
 * it in the inspector. `elementIdOf` gives the identifier of the row of a request.
 */
export function RequestsToValidate({
  listed,
  elementIdOf,
  decisions,
  selectedId,
  onSelect,
}: {
  readonly listed: ShownRequests;
  readonly elementIdOf: (id: string) => string;
  readonly decisions: Decisions;
  readonly selectedId: string | undefined;
  readonly onSelect: (id: string) => void;
}): ReactElement {
  const { t } = useTranslation();
  const title = t("activity.requests.title");
  return (
    <Section>
      <SectionHeader title={title} meta={listed.waitingShown} />
      <List label={title} isAccent>
        {listed.requests.map((request) => (
          <RequestLine
            key={request.id}
            request={request}
            elementId={elementIdOf(request.id)}
            decisions={decisions}
            isSelected={request.id === selectedId}
            onSelect={() => onSelect(request.id)}
          />
        ))}
      </List>
    </Section>
  );
}
