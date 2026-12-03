import type { ComponentProposal, ComponentProposals } from "../api/bindings.ts";
import { answerOrError, desktopApi, refusedArgument } from "../api/desktop-client.ts";
import { useAskedListing } from "../listing/asked-listing.ts";

export type { ComponentProposal, IngredientProposal, RecipeProposal } from "../api/bindings.ts";

/**
 * The most characters the field of the adder takes: the longest search the core reads, its
 * `LONGEST_NAME_READ`, counted as the core counts it (UTF-16 units).
 */
export const LONGEST_SEARCH = 200;

// The argument a refusal of the search names.
const SEARCH_ARGUMENT = "search";
/** What the core answers a search it makes no proposals for: too short once folded. */
const NOT_SEARCHED = "notSearched";
type Asked = ComponentProposals | typeof NOT_SEARCHED;

/** Where the proposals of the text typed are. */
export const ProposalsStatus = {
  /** Nothing proposed: nothing typed, or a text the core finds too short to search. */
  None: "none",
  /** Asked, not answered yet: what was shown before stays. */
  Asked: "asked",
  Answered: "answered",
  /** The core did not answer, or refused. */
  Failed: "failed",
} as const;
export type ProposalsStatus = (typeof ProposalsStatus)[keyof typeof ProposalsStatus];

/** How many proposals the last answer holds, as the core writes them for the chips and the status. */
export type ProposalsCounted = Omit<ComponentProposals, "proposals">;

export type Proposals = {
  readonly status: ProposalsStatus;
  /** The proposals of the last answer, for the text it was asked for. */
  readonly proposals: readonly ComponentProposal[];
  /** How many they are, written by the core; none before an answer or after a failure. */
  readonly counted?: ProposalsCounted;
  /** The text the proposals shown were asked for. */
  readonly askedFor: string;
};

/**
 * The proposals of components for the recipe and the text typed, trimmed, asked of the core once
 * the typing rests (`REST_BEFORE_ASKING`), nothing asked while nothing is typed. A text the core
 * refuses to search (too short once folded) proposes nothing and is no failure. An answer asked for
 * an earlier text that arrives after a later one is dropped.
 */
export function useComponentProposals(recipeId: string, typed: string): Proposals {
  return useProposalsOf(recipeId, typed, (search) =>
    desktopApi.listComponentProposals(recipeId, search),
  );
}

/**
 * The proposals of a line of the draft of a recipe read from a photo (CPT-24.9), asked as those of
 * a recipe are: every recipe may be nested in it, and none is in it yet.
 */
export function useDraftProposals(typed: string): Proposals {
  return useProposalsOf("draft", typed, (search) => desktopApi.listDraftProposals(search));
}

function useProposalsOf(
  atOnce: string,
  typed: string,
  list: (search: string) => Promise<ComponentProposals>,
): Proposals {
  const search = typed.trim();
  const skip = search === "";
  const asked = useAskedListing(() => askFor(list, search), {
    atOnce,
    resting: search,
    skip,
  });
  const isNotSearched = asked.listed === NOT_SEARCHED && !asked.hasFailed;
  if (skip || (isNotSearched && !asked.isAsking)) {
    return { status: ProposalsStatus.None, proposals: [], askedFor: "" };
  }
  const answer = asked.listed === NOT_SEARCHED || asked.hasFailed ? undefined : asked.listed;
  return {
    status: asked.isAsking
      ? ProposalsStatus.Asked
      : asked.hasFailed
        ? ProposalsStatus.Failed
        : ProposalsStatus.Answered,
    ...(answer === undefined
      ? { proposals: [] }
      : { proposals: answer.proposals, counted: countedIn(answer) }),
    askedFor: isNotSearched ? "" : (asked.answeredFor ?? ""),
  };
}

function countedIn({
  everyShown,
  recipesShown,
  ingredientsShown,
  proposalsShown,
}: ComponentProposals): ProposalsCounted {
  return { everyShown, recipesShown, ingredientsShown, proposalsShown };
}

/** The proposals of the search, `NOT_SEARCHED` when the core refuses the search, nothing on a failure. */
async function askFor(
  list: (search: string) => Promise<ComponentProposals>,
  search: string,
): Promise<Asked | undefined> {
  const answered = await answerOrError(list(search));
  if (answered.error === undefined) {
    return answered.data;
  }
  const { error } = answered;
  return error.kind === "invalid_input" && refusedArgument(error.data) === SEARCH_ARGUMENT
    ? NOT_SEARCHED
    : undefined;
}
