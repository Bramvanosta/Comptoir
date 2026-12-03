# The product space

Analysis and documentation of the product, read and commented by Bram. It is kept small: a file holds what was decided or found, never an empty heading.

| File | What it holds | Rule |
|---|---|---|
| [`problem.md`](problem.md) | The problem as observed, the situations where it hurts, how people cope today | Facts first, each with its source; a hypothesis is marked as one |
| [`users.md`](users.md) | The people, by what they try to get done | For each: the trigger, the job, what makes it hard, what success looks like. No demographics |
| [`landscape.md`](landscape.md) | What exists | One line each: what it does well, what it misses for our users, what we take from it. No feature list copied |
| [`catalog.md`](catalog.md) | Every feature idea, beyond the roadmap | Grouped by area, each with its state: idea, framed, in a milestone, dropped with its reason. It never shrinks silently |
| [`glossary.md`](glossary.md) | The domain's words | One line per word, its definition and the words it is not. A new word enters here first; the code and the tickets use these words |
| [`screens.md`](screens.md) | The screens of a milestone and the rules they share | One line per screen: what it holds. The mockups are the detail |
| [`analyses/`](analyses/) | One dated file per analysis, `YYYY-MM-DD-topic.md` | Its question, its sources, its findings and what it changes in the other files. An analysis that changes a decision is cited in [`../decisions.md`](../decisions.md) |

The one-page vision is in [`../vision.md`](../vision.md).

Data drawn from real cases (interviews, exports, supplier invoices, customer files) stays in a folder outside the repository. The repository holds only its anonymised synthesis.
