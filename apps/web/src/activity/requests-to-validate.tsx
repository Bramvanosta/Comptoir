import { List, RequestRow, Section, SectionHeader } from "@comptoir/ui";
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

/** One request, its sentence and its detail as the core writes them, and its two answers. */
function RequestLine({
  request,
  elementId,
  deciding,
  isDecided,
  refusal,
  onDecide,
}: {
  readonly request: ShownRequest;
  readonly elementId: string;
  readonly deciding: Deciding | undefined;
  readonly isDecided: boolean;
  readonly refusal: string | undefined;
  readonly onDecide: (decision: Decision) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { kind } = request.actor;
  const isThisOne = deciding?.id === request.id;
  const answer = (decision: Decision, label: string, busy: string) => {
    const isUnderWay = isThisOne && deciding.decision === decision;
    return {
      label,
      onPress: () => onDecide(decision),
      busy: isUnderWay ? busy : undefined,
      // One answer at a time: the other ones wait for it. A request decided keeps both its
      // answers disabled while the requests listed hold it.
      isDisabled: isDecided || (deciding !== undefined && !isUnderWay),
    };
  };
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
      refusal={refusal}
      refuse={answer(
        Decision.Refuse,
        t("activity.requests.refuse"),
        t("activity.requests.refusing"),
      )}
      accept={answer(
        Decision.Accept,
        t("activity.requests.accept"),
        t("activity.requests.accepting"),
      )}
    />
  );
}

/** Why the last answer to a request was refused, and whether it is said again. */
type Refusal = { readonly said: string; readonly isAgain: boolean };

/**
 * "À valider" and its count, then the requests waiting, the latest asked first, as the core lists
 * them, in a list drawn with the raspberry border. "Valider" accepts a request and "Refuser"
 * refuses it, one answer at a time; then `onDecided` reads again what the answer changed, given
 * the request, the answer and, once the core decided it, the write that journaled the decision,
 * which names its line of the journal. A request decided keeps its answers
 * disabled while the requests listed hold it, after a read again that failed too. A refusal of
 * the core is said on the row, which stays while the request waits, and said again when the same
 * refusal comes again. `elementIdOf` gives the identifier of the row of a request.
 */
export function RequestsToValidate({
  listed,
  elementIdOf,
  onDecided,
}: {
  readonly listed: ShownRequests;
  readonly elementIdOf: (id: string) => string;
  readonly onDecided: (id: string, decision: Decision, written: string | undefined) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [deciding, setDeciding] = useState<Deciding | undefined>(undefined);
  // The requests the core decided, which the requests listed may still hold.
  const [decided, setDecided] = useState<ReadonlySet<string>>(new Set());
  // Why the last answer to each request was refused, by its identifier.
  const [refusals, setRefusals] = useState<Readonly<Record<string, Refusal>>>({});

  async function answer(id: string, decision: Decision): Promise<void> {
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
      return {
        ...others,
        [id]: { said: refusal, isAgain: last?.said === refusal && !last.isAgain },
      };
    });
    if (refusal === undefined) {
      setDecided((kept) => new Set(kept).add(id));
    }
    setDeciding(undefined);
    onDecided(id, decision, "data" in outcome ? outcome.data.write : undefined);
  }

  const title = t("activity.requests.title");
  return (
    <Section>
      <SectionHeader title={title} meta={listed.waitingShown} />
      <List label={title} isAccent>
        {listed.requests.map((request) => {
          const refusal = refusals[request.id];
          return (
            <RequestLine
              key={request.id}
              request={request}
              elementId={elementIdOf(request.id)}
              deciding={deciding}
              isDecided={decided.has(request.id)}
              refusal={
                refusal === undefined ? undefined : `${refusal.said}${refusal.isAgain ? " " : ""}`
              }
              onDecide={(decision) => void answer(request.id, decision)}
            />
          );
        })}
      </List>
    </Section>
  );
}
