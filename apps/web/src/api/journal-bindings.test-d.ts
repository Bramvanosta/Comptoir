import { describe, expectTypeOf, it } from "vitest";
import type { commands } from "./bindings.ts";

// The command of the journal, generated from the core. Since CPT-16.16 it answers one change per
// write, told by one of its entries and named by its write, its detail written whole by the core,
// the other objects of the write counted in it: the screen says it as it says one entry.

/** What a command answers when it does not fail. */
type Answer<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "ok" }
>["data"];

type Page = Answer<typeof commands.listChanges>;
type Change = Page["days"][number]["changes"][number];

describe("the command of the journal", () => {
  it("CPT-16.16 AC1: answers a change per write, named by its write, its detail written whole", () => {
    expectTypeOf<Change["write"]>().toEqualTypeOf<string>();
    expectTypeOf<Change["id"]>().toEqualTypeOf<string>();
    expectTypeOf<Change["detailShown"]>().toEqualTypeOf<string | null>();
    expectTypeOf<Page["next"]>().toEqualTypeOf<string | null>();
  });

  it("CPT-16.16 AC2: says a write of one entry by the fields an entry was said by", () => {
    expectTypeOf<keyof Change>().toEqualTypeOf<
      | "id"
      | "write"
      | "happenedAt"
      | "time"
      | "actor"
      | "action"
      | "said"
      | "namesShown"
      | "detailShown"
      | "verbShown"
      | "request"
      | "undoes"
      | "undoneBy"
    >();
  });

  it("CPT-16.19 AC1: asks a page searched by a text beside the actor and the mark", () => {
    type Query = Parameters<typeof commands.listChanges>[0];
    expectTypeOf<Query>().toEqualTypeOf<{ actor?: string; after?: string; search?: string }>();
  });

  it("CPT-16.16: counts the writes of each actor, written by the core", () => {
    type Actors = Answer<typeof commands.listActors>;
    expectTypeOf<Actors["countShown"]>().toEqualTypeOf<string>();
    expectTypeOf<Actors["actors"][number]["countShown"]>().toEqualTypeOf<string>();
  });
});
