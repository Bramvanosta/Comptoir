import { describe, expect, test } from "vitest";
import { pagesOf } from "./printed-pages.ts";

// The pages of a printed sheet (CPT-07.7), on heights given as examples, in pixels.

describe("pagesOf", () => {
  test("a sheet that fits makes one page holding every unit", () => {
    expect(pagesOf({ firstRoom: 600, nextRoom: 800, left: [100, 100], right: [200, 300] })).toEqual(
      [{ left: [0, 1], right: [0, 1] }],
    );
  });

  test("a sheet without a unit still makes its first page", () => {
    expect(pagesOf({ firstRoom: 600, nextRoom: 800, left: [], right: [] })).toEqual([
      { left: [], right: [] },
    ]);
  });

  test("a long method goes on to the next pages, each filled as far as its own room", () => {
    expect(
      pagesOf({
        firstRoom: 500,
        nextRoom: 700,
        left: [100],
        right: [200, 200, 200, 200, 200, 200],
      }),
    ).toEqual([
      { left: [0], right: [0, 1] },
      { left: [], right: [2, 3, 4] },
      { left: [], right: [5] },
    ]);
  });

  test("each column goes on by itself: the quantities may run past the first page too", () => {
    expect(pagesOf({ firstRoom: 250, nextRoom: 250, left: [100, 100, 100], right: [100] })).toEqual(
      [
        { left: [0, 1], right: [0] },
        { left: [2], right: [] },
      ],
    );
  });

  test("a unit taller than a page takes a page of its own, and the pages end", () => {
    expect(pagesOf({ firstRoom: 300, nextRoom: 300, left: [], right: [100, 900, 100] })).toEqual([
      { left: [], right: [0] },
      { left: [], right: [1] },
      { left: [], right: [2] },
    ]);
  });
});
