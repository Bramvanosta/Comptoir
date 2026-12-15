import { List, RequestRow, Section, SectionHeader } from "@comptoir/ui";
import { type ReactElement, useState } from "react";
import { useTranslation } from "react-i18next";
import type { ErrorDto, ShownRequest, ShownRequests } from "../api/bindings.ts";
import { answerOrError, desktopApi } from "../api/desktop-client.ts";
import { sent } from "../api/sent.ts";
import { COLOUR_OF, ICON_OF } from "./actor-badge.ts";
import { saidActor } from "./said-change.ts";

/** The two answers to a request. */
const Decision = { Accept: "accept", Refuse: "refuse" } as const;
type Decision = (typeof Decision)[keyof typeof Decision];

/** The answer under way: which request, and which answer. */
type Deciding = { readonly id: string; readonly decision: Decision };

/**
 * Why the core refused an answer, as it writes it: the sentence of a request that is unknown,
 * decided already or changed since (`said`), the sentence of its operation's refusal otherwise.
 */
function refusalSaid(error: ErrorDto): string {
  switch (error.kind) {
    case "unknown_request":
    case "no_longer_waiting":
    case "changed_since":
      return error.data.said;
    default:
      return error.message;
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
  deciding,
  refusal,
  onDecide,
}: {
  readonly request: ShownRequest;
  readonly deciding: Deciding | undefined;
  readonly refusal: string | undefined;
  readonly onDecide: (decision: Decision) => void;
}): ReactElement {
  const { t } = useTranslation();
  const { kind } = request.actor;
  const isThisOne = deciding?.id === request.id;
  const answer = (decision: Decision, label: string, busy: string) => ({
    label,
    onPress: () => onDecide(decision),
    busy: isThisOne && deciding.decision === decision ? busy : undefined,
    // One answer at a time: the other ones wait for it.
    isDisabled: deciding !== undefined && !(isThisOne && deciding.decision === decision),
  });
  return (
    <RequestRow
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

/**
 * "À valider" and its count, then the requests waiting, the latest asked first, as the core lists
 * them, in a list drawn with the raspberry border. "Valider" accepts a request and "Refuser"
 * refuses it, one answer at a time; then `onDecided` reads again what the answer changed, saying
 * whether the core decided it. A refusal of the core is said on the row, which stays while the
 * request waits.
 */
export function RequestsToValidate({
  listed,
  onDecided,
}: {
  readonly listed: ShownRequests;
  readonly onDecided: (isDecided: boolean) => void;
}): ReactElement {
  const { t } = useTranslation();
  const [deciding, setDeciding] = useState<Deciding | undefined>(undefined);
  // Why the last answer to each request was refused, by its identifier.
  const [refusals, setRefusals] = useState<Readonly<Record<string, string>>>({});

  async function answer(id: string, decision: Decision): Promise<void> {
    setDeciding({ id, decision });
    const outcome = await decide(id, decision);
    const refusal =
      "data" in outcome
        ? undefined
        : "failure" in outcome
          ? refusalSaid(outcome.failure)
          : t("activity.requests.notSent");
    setRefusals((said) => {
      const { [id]: _, ...others } = said;
      return refusal === undefined ? others : { ...others, [id]: refusal };
    });
    setDeciding(undefined);
    onDecided(refusal === undefined);
  }

  const title = t("activity.requests.title");
  return (
    <Section>
      <SectionHeader title={title} meta={listed.waitingShown} />
      <List label={title} isAccent>
        {listed.requests.map((request) => (
          <RequestLine
            key={request.id}
            request={request}
            deciding={deciding}
            refusal={refusals[request.id]}
            onDecide={(decision) => void answer(request.id, decision)}
          />
        ))}
      </List>
    </Section>
  );
}
