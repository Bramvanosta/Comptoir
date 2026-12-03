import type { SimpleSupportStatement, SupportBlock } from "@mdn/browser-compat-data";
import { describe, expect, it } from "vitest";
import { lackingIn } from "./support.ts";

const SAFARI = [{ name: "safari", version: "13.1" }] as const;

/** The support of a feature whose one statement for Safari is this one; an example. */
function aFeature(safari: SimpleSupportStatement): SupportBlock {
  return { safari };
}

describe("a member read against the data for Safari 13.1", () => {
  it.each<[string, SimpleSupportStatement]>([
    ["added before", { version_added: "12" }],
    ["added in that version", { version_added: "13.1" }],
    ["added at most in a version before", { version_added: "≤13" }],
    ["removed after", { version_added: "10", version_removed: "14" }],
  ])("has a member %s", (_, safari) => {
    expect(lackingIn(aFeature(safari), SAFARI)).toBeUndefined();
  });

  it.each<[string, SimpleSupportStatement]>([
    ["added after", { version_added: "14" }],
    ["never added", { version_added: false }],
    ["behind a flag", { version_added: "12", flags: [{ type: "preference", name: "Example" }] }],
    ["in part", { version_added: "12", partial_implementation: true }],
    ["behind a prefix", { version_added: "12", prefix: "webkit" }],
    ["by another name", { version_added: "12", alternative_name: "webkitExample" }],
    ["removed by then", { version_added: "10", version_removed: "13.1" }],
  ])("lacks a member %s", (_, safari) => {
    expect(lackingIn(aFeature(safari), SAFARI)).toEqual({ name: "safari", version: "13.1" });
  });

  it("lacks a member the data says nothing of for that browser", () => {
    const feature: SupportBlock = { chrome: { version_added: "1" } };
    expect(lackingIn(feature, SAFARI)).toEqual({ name: "safari", version: "13.1" });
  });
});
