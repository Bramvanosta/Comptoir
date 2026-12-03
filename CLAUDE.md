# Comptoir, notes for Claude Code

A management tool for a small tea room, starting with margins: recipe sheets, the full cost of each recipe (ingredients, labour, energy, rent and other charges) and supplier reports. Margins are the first feature, not the only one: the application is built to take on others. Start with README.md, then docs/vision.md, then docs/product/README.md.

## Phase

Development of D0, the desktop foundations: on 2026-12-02 Comptoir became a macOS
application built with Tauri and a Rust core (docs/decisions.md, "A desktop application").
Framing closed on 2026-11-30; the design lives in docs/, the
milestones, epics and tickets in docs/tickets/ (start with docs/tickets/milestones.md).
The screens of a slice are mocked up and validated by Bram before its tickets are
written.

- What Bram decided is in docs/decisions.md, the settled choices in docs/options.md,
  what is open in docs/questions.md.
- A choice that is Bram's is asked of him; the decision board stays private (docs/framing.md).
- Every decision Bram takes goes into docs/decisions.md with its date, and the docs it
  changes are updated in the same commit.
- Tickets follow the feature workflow (docs/engineering.md, "Working on this repository"):
  one branch and one pull request per ticket, merged by squash once CI passes. Autonomy:
  autonomous.

## Working agreements

- Language: Bram writes in French; answer him in French. Files are in English.
- Vocabulary: the domain's words are those of docs/product/glossary.md, in code too.
- Prose: no em dash and no middle dot in written text.
- Examples: neutral and marked as examples, on a fictional case. No client name, no real
  person, no real data in docs, tests or fixtures.
- Proportion: remove what serves nothing, take no shortcut on what ships.
- Product first: anything that can serve other projects is built as its own package
  from its first line, never extracted later. The project builds, tests and runs
  without Paddock.
- Dependencies: latest stable major, release notes read; a release published for two
  weeks is preferred, a newer one when compatibility or a bug that matters requires it,
  the PR saying why. Take an official or widely used package rather than rewrite it,
  after checking it. Claude adds a dependency it recommends without asking and presents
  it in the PR and its report (name, version, date, why, what else was considered).
- Commits: one line, `Area: what changes` or `CPT-NN.M: what changes`. No attribution
  line.
- Engineering: docs/engineering.md applies.
- Token budget: rules mechanical before textual, few and small skills. Tool output is
  written for an agent: nothing when everything passes, otherwise the file, the line and
  the message of what fails.
- Facts about Claude Code or a dependency are checked against the official docs before
  building on them.
