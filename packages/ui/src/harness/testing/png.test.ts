import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";
import { REFERENCES_FOLDER } from "../../../component-references.ts";
import { decodePng, differenceBetween, encodePng, type Image } from "./png.ts";

// The background of the page of the gallery, the token --bg, which surrounds every view, and the
// green of the text of a tag, the token --good.
const BACKGROUND = [251, 244, 241, 255];
const GOOD = [25, 112, 77, 255];
const RED = [255, 0, 0, 255];

function pixelAt({ width, rgba }: Image, x: number, y: number): number[] {
  return [...rgba.subarray((y * width + x) * 4, (y * width + x + 1) * 4)];
}

function referenceOfTheGoodTag(): Image {
  return decodePng(readFileSync(join(REFERENCES_FOLDER, "tag-good-light.png")));
}

test("a reference is read as its pixels, the same once written and read again", () => {
  const reference = referenceOfTheGoodTag();

  expect(pixelAt(reference, 0, 0)).toEqual(BACKGROUND);
  expect(pixelAt(reference, reference.width - 1, reference.height - 1)).toEqual(BACKGROUND);
  expect(Buffer.from(reference.rgba).includes(Buffer.from(GOOD))).toBe(true);
  expect(decodePng(encodePng(reference))).toEqual(reference);
});

test("two images that differ by one level of one channel of one pixel differ by that pixel", () => {
  const reference = referenceOfTheGoodTag();
  const changed = { ...reference, rgba: Uint8Array.from(reference.rgba) };
  changed.rgba[6] = (changed.rgba[6] ?? 0) - 1;

  const { pixels, drawn } = differenceBetween(reference, changed);

  expect(differenceBetween(reference, reference).pixels).toBe(0);
  expect(pixels).toBe(1);
  expect(pixelAt(drawn, 1, 0)).toEqual(RED);
});
