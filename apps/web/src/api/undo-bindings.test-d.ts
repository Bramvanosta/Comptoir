import { describe, expectTypeOf, it } from "vitest";
import type {
  commands,
  ErrorDto,
  JournalAction,
  JournalNamesShown,
  JournalSaid,
  RecipeOfAnUndo,
  ShownObjectOfAWrite,
  ShownValueOfAWrite,
  ShownWriteToUndo,
  UndoReason,
  WriteNotUndoneShown,
  WriteUndone,
} from "./bindings.ts";

// CPT-16.9 AC4: the undo of a write, generated from the core. A screen sends the identifier of the
// write, shows what the core writes of it before it is undone, then undoes it; each reason it does
// not undo is a member of `UndoReason`, the one the banner of a deletion answers too.

/** What a command answers when it does not fail. */
type Answer<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "ok" }
>["data"];

/** What a command answers when it fails. */
type Failure<Command extends (...args: never[]) => Promise<unknown>> = Extract<
  Awaited<ReturnType<Command>>,
  { status: "error" }
>["error"];

/** The data of a kind of the typed error. */
type DataOf<Kind extends ErrorDto["kind"]> =
  Extract<ErrorDto, { kind: Kind }> extends {
    data: infer Data;
  }
    ? Data
    : never;

describe("the commands of the undo of a write", () => {
  it("CPT-16.9 AC4: a write is read to undo by its identifier, nothing kept", () => {
    expectTypeOf<Parameters<typeof commands.readWriteToUndo>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.readWriteToUndo>>().toEqualTypeOf<ShownWriteToUndo>();
    expectTypeOf<Failure<typeof commands.readWriteToUndo>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<ShownWriteToUndo["said"]>().toEqualTypeOf<string | null>();
    expectTypeOf<ShownWriteToUndo["notUndone"]>().toEqualTypeOf<WriteNotUndoneShown | null>();
    expectTypeOf<ShownWriteToUndo["recipesShown"]>().toEqualTypeOf<string>();
    expectTypeOf<ShownWriteToUndo["objects"][number]>().toEqualTypeOf<ShownObjectOfAWrite>();
    expectTypeOf<ShownWriteToUndo["recipes"][number]>().toEqualTypeOf<RecipeOfAnUndo>();
  });

  it("CPT-16.9 AC4: each object with its sentences, its names and its values before and after", () => {
    expectTypeOf<ShownObjectOfAWrite["said"]>().toEqualTypeOf<JournalSaid>();
    expectTypeOf<ShownObjectOfAWrite["action"]>().toEqualTypeOf<JournalAction>();
    expectTypeOf<ShownObjectOfAWrite["namesShown"]>().toEqualTypeOf<JournalNamesShown>();
    expectTypeOf<ShownObjectOfAWrite["values"][number]>().toEqualTypeOf<ShownValueOfAWrite>();
    expectTypeOf<ShownValueOfAWrite["before"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RecipeOfAnUndo["now"]>().toEqualTypeOf<string | null>();
    expectTypeOf<RecipeOfAnUndo["after"]>().toEqualTypeOf<string | null>();
  });

  it("CPT-16.9 AC4: a write is undone by its identifier, a refusal with its reason and its sentence", () => {
    expectTypeOf<Parameters<typeof commands.undoWrite>[0]>().toEqualTypeOf<string>();
    expectTypeOf<Answer<typeof commands.undoWrite>>().toEqualTypeOf<WriteUndone>();
    expectTypeOf<Failure<typeof commands.undoWrite>>().toEqualTypeOf<ErrorDto>();
    expectTypeOf<DataOf<"write_not_undone">>().toEqualTypeOf<{
      reason: UndoReason;
      said: string;
    }>();
    expectTypeOf<WriteNotUndoneShown["reason"]>().toEqualTypeOf<UndoReason>();
  });

  it("CPT-16.9 AC4: each reason is a member of UndoReason, the banner's reasons among them", () => {
    expectTypeOf<UndoReason>().toEqualTypeOf<
      | "nothing_to_undo"
      | "name_taken"
      | "gone"
      | "place_taken"
      | "unreadable"
      | "changed_since"
      | "not_undoable"
      | "refused_since"
    >();
    expectTypeOf<DataOf<"deletion_not_undone">>().toEqualTypeOf<{
      reason: UndoReason;
      said: string;
    }>();
  });
});
