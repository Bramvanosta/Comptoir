import { afterEach, describe, expect, it } from "vitest";
import { aWorkspace, removeWorkspaces } from "../architecture/testing/workspace-builder.ts";
import { buildTargets, buildTargetsOf, compareVersions } from "./target.ts";

describe("the targets of the build", () => {
  afterEach(removeWorkspaces);

  it("AC3: are safari13.1 for the JavaScript and the CSS, from the query of the root package.json", async () => {
    const root = await aWorkspace()
      .withFile("package.json", JSON.stringify({ name: "example", browserslist: "safari >= 13.1" }))
      .write();
    expect(buildTargets(root)).toEqual({ target: ["safari13.1"], cssTarget: ["safari13.1"] });
  });

  it.each([
    ["a newer Safari", "safari >= 15.4", ["safari15.4"]],
    ["a Safari named by its major", "safari >= 14", ["safari14"]],
    ["Safari on the iPhone, from the first of its versions", "ios_saf >= 13.4", ["ios13.4"]],
    [
      "two browsers, in the order of their names",
      "safari >= 13.1, firefox >= 115",
      ["firefox115", "safari13.1"],
    ],
  ])("AC3: follow another query, %s", (_what, query, targets) => {
    expect(buildTargetsOf(query)).toEqual({ target: targets, cssTarget: targets });
  });

  it("AC3: refuse a query naming a browser the build cannot target", () => {
    expect(() => buildTargetsOf("ie 11")).toThrow(
      'the browserslist "ie 11" names ie, which the build cannot target',
    );
  });

  it.each([
    ["empty", ""],
    ["naming no version that exists", "safari > 1000"],
  ])("AC3: refuse a query %s, which names no browser", (_what, query) => {
    expect(() => buildTargetsOf(query)).toThrow(`the browserslist "${query}" names no browser`);
  });

  it("AC3: refuse a root package.json without a query", async () => {
    const root = await aWorkspace().withFile("package.json", "{}").write();
    expect(() => buildTargets(root)).toThrow("package.json: no browserslist");
  });
});

describe("two versions compared", () => {
  it.each([
    ["13.1", "13.1.0", 0],
    ["13.1.0", "13.1", 0],
    ["13", "13.1", -1],
    ["14", "13.1", 1],
    ["15.4", "15.10", -1],
  ])("AC3: %s against %s, a missing part being 0", (left, right, sign) => {
    expect(Math.sign(compareVersions(left, right))).toBe(sign);
  });
});
