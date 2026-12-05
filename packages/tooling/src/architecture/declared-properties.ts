import type { Finding } from "./tokens-only.ts";

// A custom property read by a stylesheet, and one declared by a stylesheet.
const READ = /var\(\s*(--[A-Za-z0-9_-]+)/g;
const DECLARED_IN_A_STYLESHEET = /(--[A-Za-z0-9_-]+)\s*:/g;
// A custom property a script sets on an element: its name written whole, as a string (a name in
// backquotes is one a comment speaks of).
const DECLARED_IN_A_SCRIPT = /["'](--[A-Za-z0-9_-]+)["']/g;

function namesIn(text: string, pattern: RegExp): Set<string> {
  return new Set([...text.matchAll(pattern)].map((match) => match[1] ?? ""));
}

/**
 * Every custom property a stylesheet reads that no stylesheet declares and no script sets, with
 * its file and line: a name the tokens do not declare reads nothing, and the browser falls back
 * without a word.
 */
export function findUndeclaredProperties(
  stylesheets: ReadonlyMap<string, string>,
  scripts: ReadonlyMap<string, string>,
): readonly Finding[] {
  const declared = new Set<string>();
  for (const css of stylesheets.values()) {
    for (const name of namesIn(css, DECLARED_IN_A_STYLESHEET)) declared.add(name);
  }
  for (const script of scripts.values()) {
    for (const name of namesIn(script, DECLARED_IN_A_SCRIPT)) declared.add(name);
  }
  return [...stylesheets].flatMap(([file, css]) =>
    css.split("\n").flatMap((text, index) =>
      [...namesIn(text, READ)]
        .filter((name) => !declared.has(name))
        .map((name) => ({
          file,
          line: index + 1,
          message: `${name} is read but declared nowhere: name a token of packages/ui/src/tokens.css`,
        })),
    ),
  );
}
