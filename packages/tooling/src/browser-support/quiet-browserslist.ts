// browserslist warns on the error output when its data (caniuse-lite) is older than six months,
// whatever the query, which would break the silence of a check that passes. The data is pinned
// with the lockfile and the target is a fixed version, so the warning says nothing here. Every
// tool that calls browserslist imports this file first: the targets of the build (target.ts) and
// the configuration of ESLint for the Web APIs (CPT-23.2), through `@comptoir/tooling/quiet-browserslist`.
process.env.BROWSERSLIST_IGNORE_OLD_DATA = "1";
