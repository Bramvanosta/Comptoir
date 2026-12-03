import { describe, expectTypeOf, it } from "vitest";
import type { FilterChip } from "@comptoir/ui";
import type { commands } from "./bindings.ts";

// The command of the proposals of components, generated from the core. The route it replaced went
// with CPT-08.6; since CPT-23.9 the adder shows what the core writes: the unit price of an
// ingredient, the cost of a recipe with its at least, the counts of the chips and of the status,
// and the units a quantity of each proposal may be typed in.

/** What a command answers when it does not fail. */
type Answer<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "ok" }
>["data"];

type Proposals = Answer<typeof commands.listComponentProposals>;

type Written = {
  everyShown: string;
  recipesShown: string;
  ingredientsShown: string;
  proposalsShown: string;
};

describe("the command of the proposals of components", () => {
  it("CPT-23.9: answers the counts, prices and units written by the core", () => {
    expectTypeOf<Omit<Proposals, "proposals">>().toEqualTypeOf<Written>();
    type RecipeProposal = Extract<Proposals["proposals"][number], { kind: "recipe" }>;
    expectTypeOf<RecipeProposal["costPerUnitShown"]>().toEqualTypeOf<string>();
    type IngredientProposal = Extract<Proposals["proposals"][number], { kind: "ingredient" }>;
    expectTypeOf<IngredientProposal["unitPriceShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<IngredientProposal["units"]>().toEqualTypeOf<RecipeProposal["units"]>();
    // The chips of the adder count with what the core wrote, never a number of the screen.
    expectTypeOf<FilterChip["count"]>().toEqualTypeOf<Written["everyShown"] | undefined>();
  });
});
