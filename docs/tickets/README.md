# Tickets

The tickets of Comptoir, as files in this repository. The format is Paddock's, copied on 2026-11-30 with the prefix `CPT`, so that Paddock can read these tickets without conversion. What is kept exactly for that is marked below.

The folder is meant to be read and edited by hand, in any editor, like a small flat-file database: a few structured fields at the top of each file, free Markdown below.

The milestones and the list of epics are in [`milestones.md`](milestones.md). No ticket exists before the first milestone is split (framing lot 6). The tickets of the milestone in progress are written in full; those of a later milestone are only titled, in a list in the notes of their epic's README, and detailed when the milestone approaches.

A ticket file is the one place a ticket is written: an epic's README lists no ticket of its own milestone.

## Vocabulary

| Term | What it is | Where it lives |
|---|---|---|
| **Epic** | A coherent piece of the product, split into tickets (for example the recipe sheets). | A folder, `NN-short-title/`, with a `README.md` |
| **Ticket** | The unit an agent takes: one branch, squashed into one commit on `main`. | A file in its epic's folder, `NN.M-short-title.md` |
| **Milestone** | A delivery target that cuts across epics (for example the first usable version). | A field of each ticket; the list is in [`milestones.md`](milestones.md) |

## Layout

Kept exactly. The names below are an example.

```
docs/tickets/
  milestones.md
  12-recipe-sheets/
    README.md                  the epic: its goal, its milestone, its notes
    12.1-list-recipes.md
    12.2-add-ingredient.md
    assets/
      12.1/mockup-recipes-empty.png
    evidence/
      12.1.md                  what was checked, the outputs, dated
      recipes-empty-light-1280.png
```

## Rules

- **Numbering**: an epic takes the next free number `NN` (two digits or more, never reused); creating its folder on `main` reserves it. Tickets are numbered `NN.M` inside. The full id is `CPT-NN.M`.
- **One file per ticket**, so an agent loads its ticket only, and two tickets of one epic never conflict.
- **An epic is delivered ticket by ticket, or as a stack**: with `delivery: stack` in the front matter of its README, its tickets are stacked in the order of their numbers, one branch and one pull request each, and merged together at the end. A stack never crosses epics: a dependency on a ticket of another epic waits for its merge, so that two epics never wait for each other.
- **The remarks of Bram go in the milestone REVIEW**, which never closes: each series adds one epic or several, never a ticket to an epic of another milestone.
- **Front matter holds only what a tool reads**; everything else is Markdown. It is YAML: one `key: value` per line, a list on one line (`depends_on: [CPT-08.2, CPT-08.3]`) or one item per line. Lists in the body are written with `- ` at the start of the line.
- **Front matter fields**, and nothing else: `id` (required), `milestone` (required), `workflow` (`feature` when absent, `fix`, `docs`), `depends_on` (list, empty when absent), `human_test` (true or false, false when absent), `status: canceled` (only for a canceled ticket).
- **Short path for a fix or a docs ticket**: a ticket whose workflow is `fix` or `docs` may be created on its own branch. Its file is the first commit of the branch and the fix follows, squashed into one commit. A fix starts with a test seen failing. The review, the validation and the push stay.
- **Size guide**: one context or one screen, five acceptance criteria at most, a diff of a few hundred lines. A ticket beyond that is split.
- **State is derived from git when it can be, written only when it cannot**:

  | State | How it is known |
  |---|---|
  | Blocked | A ticket in `depends_on` is not merged |
  | Draft | The file is not on `main` yet and no branch carries the ticket |
  | Ready | The file is on `main` and its dependencies are merged |
  | In progress | A branch other than the default one has a name that holds the id, or holds a commit that `main` does not reach and whose subject starts with the id |
  | Merged | The subject of a commit on `main` starts with the id followed by `:` or a space |
  | Canceled | `status: canceled` in the front matter, the only state written by hand |

  When several hold, the first of this order wins: canceled, merged, in progress, draft, blocked, ready.

- **A commit cites its ticket**: a ticket reaches `main` as one squashed commit of one line, `CPT-NN.M: what changes`, through a pull request of that title merged by squash once CI passed (decisions of 2026-12-03, "Pushing to main"). A commit that only brings or fixes ticket files is titled `Tickets: what changes` instead, and never marks a ticket merged: only a commit whose subject starts with the id does. A commit that only changes documentation is titled `Docs: what changes`.
- **Sections**: Context, Scope, Out of scope, Mockup (interface tickets), Acceptance criteria, Automated tests, Evidence, Human test (when `human_test: true`), Steps. A section opens with its heading at the second level (`## Evidence`) or with its bold label at the very start of a line (`**Scope**:`), written exactly so: anything else (`### Evidence`, `## evidence:`, `**Scope:**`) opens no known section.
- **Criteria**: `- AC1. Given ..., when ..., then ...`, five at most, ids unique in the ticket.
- **A criterion of behaviour names at least one automated test**, at the lowest level that proves it. A test line is written `- AC1: level, \`path/of/the.test.ts\`` with one of the seven levels (unit, use case, contract, architecture, component, end to end, live), its file between backquotes, and `AC1 to AC3` or `AC1 and AC4` for several criteria; `same file` names the file of the line above. A line may list several tests, separated by `;`. **A criterion of configuration or wiring is checked once**, written `- AC2: checked once`, with the output of that check written in the ticket's evidence file. A criterion with neither a test nor that line makes the ticket invalid. The test of a `fix` ticket may be written `- AC1: to come` until the defect is reproduced; it is named before the merge.
- **A criterion only a live test can prove** (a real outside service) says so, and the ticket's Evidence section requires the dated output of that live run written in the ticket's evidence file, in those words: "live run".
- **Steps**: each step is a line `<number>. <title>` at the start of a line of the section Steps, numbered 1, 2, 3 in the order written. One commit per step; a ticket of three criteria or fewer has one step and one commit.
- **Mockups and evidence are files in the repository.** A mockup is stored as its source and a capture (PNG) under the epic's `assets/NN.M/`, named `mockup-<screen>-<state>-<theme>-<width>.png`. In a ticket's Mockup section, a text between backquotes that starts with `assets/` or `mockups/` is a listed file, which must exist. The evidence of a ticket is `evidence/NN.M.md` in its epic's folder, pushed in the ticket's commit: what was checked in a few lines, the table of the TypeScript cases and their Rust tests for a port, and the outputs of the checks done once and of the live runs, dated; its screenshots lie beside it in `evidence/`, named as the tests produce them. Where the mockup sources live is framed in lot 4.
- **Dependencies**: a dependency is a ticket that has a file, is never the ticket itself, is not canceled and leads to no cycle.
- **The README of an epic** has its title, its `Milestone:` line and, for a stack, its front matter; the rest of it, its notes included, is free Markdown. A ticket's `milestone` is the one its epic's README names.
- **A canceled ticket keeps its file.** No other ticket may depend on it.
- **Validation and push**: autonomy is `autonomous` (decision of 2026-11-30). Claude opens one pull request per ticket once every local check passes and merges it by squash once CI passes, and the human tests are collected for the acceptance of the milestone, listed in [`milestones.md`](milestones.md).
- **Writing rules**: the Scope fits in three sentences at most, without a list of edge cases; a criterion is "checked once" only for configuration or wiring, never for behaviour.

These rules are checked by reading. A ticket the check of Paddock would refuse is a ticket to convert later.

## Ticket template

The id, the titles and the paths are an example.

```markdown
---
id: CPT-12.1
milestone: M1
workflow: feature
depends_on: [CPT-08.2]
human_test: false
---

# 12.1 List the recipes

**Context**: why, with a link to the decision in docs/decisions.md.

**Scope**: what is done, in three sentences at most. **Out of scope**: what is not.

**Mockup**: `assets/12.1/mockup-<screen>-<state>-<theme>-<width>.png`
(interface tickets only; one capture per screen and state delivered; each file between backquotes).

## Acceptance criteria

- AC1. Given ..., when ..., then ...
- AC2. ...

## Automated tests

- AC1: level (unit, use case, contract, architecture, component, end to end, live), `planned/file.test.ts`.
- AC2: checked once, output in `evidence/12.1.md` (a criterion of configuration or wiring only).

## Evidence

`evidence/12.1.md`: what was checked, the outputs of the checks done once,
dated. Beside it in `evidence/`, the screenshots the end-to-end tests produce, each named
<screen>-<state>-<theme>-<width>.png (a component:
<component>-<state>-<theme>.png), compared with its mockup.

## Human test

Only when `human_test: true`: the steps Bram runs at the acceptance of the milestone.

## Steps

To write: one numbered line per step, from 1 in order, such as `1. The list.`; one commit per step.
```

## Epic template

```markdown
# 12 Recipe sheets

What this epic delivers and why, in one paragraph.

Milestone: M1, the first usable version.

## Notes

Notes on the order, and on what is left out of the epic. The tickets of a later milestone, only titled until they are written, as a list that no rule reads:

- **CPT-12.8 Archive a recipe.** What it delivers. Depends on CPT-12.3.
```
