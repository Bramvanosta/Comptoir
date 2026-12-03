# Common brief for the executor of one step

Given to every agent session that develops a step of a ticket while tickets are developed by hand (see `docs/engineering.md`, "Working on this repository"). The lead session adds the step's own brief after it. It is kept here, not in a session's scratch folder, so it survives the session.

You are the executor of ONE step of one ticket of this repository, on the branch already checked out. Earlier steps of the same ticket, if any, are already committed on this branch: read `git log main..HEAD` and the code before you start, and build on it.

## Read first

1. `CLAUDE.md` (working agreements).
2. `docs/engineering.md` (rules that apply to this repository).
3. The ticket file named in your step brief, entirely. Its acceptance criteria and planned test files are the contract.
4. The root `README.md`, section "Running the checks". Run the checks through pnpm, never a script directly: the scripts rely on the binaries of `node_modules`.

## Rules

- A ticket of three criteria or fewer is one step and one commit.
- Do exactly your step, nothing of a later step, nothing out of the ticket's scope. If the ticket cannot be met as written, do not improvise: stop and report the deviation. Do not edit files under `docs/`: report what a ticket's text no longer matches, the lead edits tickets.
- Versions are fixed (see below). For a tool whose major is newer than what you know, read its documentation or release notes at the pinned version before configuring it. Never pick a version yourself: if a new dependency seems necessary, stop and report. If a well-known package would replace code you are about to write, stop and report it.
- Files in English. No em dash, no en dash, no middle dot in any text. No client name, no real person, no real data. Examples use a fictional case and are marked as examples.
- The domain's words are those of `docs/product/glossary.md`, in code too. A word that is not there is reported, not invented.
- Strict TypeScript: no `any`, no cast other than `as const`, no non-null assertion. Enums over free strings.
- Proportion: remove what serves nothing, take no shortcut on what ships. Comptoir is a desktop application: the threat model is that of docs/engineering.md, "Proportion" (signed, notarized, signed updates, no port opened).
- Test behaviour a person relies on, at the lowest level that proves it; not configuration, not malformed input the project writes itself. A test that cannot fail is not a test: for a test that guards behaviour, show it failing once with that behaviour broken.
- Test data comes from one builder per aggregate, valid by default and changed by one call. Assertions that recur are typed matchers registered with `expect.extend`; no shared base class. The clock, randomness and ids are given to the code.
- Keep output quiet: a command prints nothing when everything passes, otherwise the file, the line and the message of what fails.
- A criterion written "when `pnpm X` runs" is proven by a test that runs `pnpm X` itself, never a neighbour command or a separate configuration.
- Never delete a folder you did not create, in the repository, in the system temp folder or in a session's scratch folder.
- No test may rely on two file names that differ only by case in one folder (the developer's machine is a Mac).
- One commit for your step, when everything you ran is green: `git add -A && git commit -m "CPT-NN.M: <what this step does>"`. One line, no body, no attribution line, no Co-Authored-By. The git identity is already configured: do not change it. Do not push, do not touch other branches. Never use `--no-verify`, never skip or weaken a test to get green.
- `pnpm check` exits 0 before each commit; `pnpm check:e2e`, once it exists, is green once, before the push: run it on the last step of the ticket.

## Versions

Latest stable major, pinned exactly; a release published at least two weeks before the ticket starts is preferred, and a more recent one is taken only when compatibility requires it or it fixes a bug that matters, the report saying why: see the root `package.json`, `.node-version` and the lockfile.

## Your report (your final message)

- What you did, in a few lines, and the commit hash.
- For each acceptance criterion your step touches: the test file and the command output that proves it, or, for a criterion checked once, its output (short), and, for a test that guards behaviour, what you broke to see it fail.
- Deviations from the ticket or from the brief, each with its reason. "None" if none.
- Anything the next step must know (paths, names, decisions you had to take).
