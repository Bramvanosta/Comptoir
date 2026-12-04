# Framing: from the idea to the first ticket

Framing closed on 2026-11-30: the seven lots are decided and the tickets of M0 are written, so the first ticket can start. A new lot opens the same way when a later milestone raises choices; lots 8 to 14 are the first.

How the framing phase is run, so any session can pick it up. The goal: every choice of product and of technique discussed with Bram, the features up to the first usable version decided, split and written as tickets, each with acceptance criteria and named tests. The phase stops when the first ticket can start. No ticket is written before the first milestone is split.

## The decision board

Decisions are taken in lots on a private Claude artifact, in French. The board, its page and the questions and answers of each lot (`framing/`, `framing/lot-N.json` below) are not in this repository: they stay in the old private repository, `Bram-van-Osta/Comptoir`, with the link of the board, and go with it to its archive. What each lot decided is in [`decisions.md`](decisions.md). A new lot, if any, goes there or in a private place Bram chooses.

## The loop for one lot

1. Claude writes the questions of the lot: for each, its context in two lines, the options, Claude's recommendation and its reason. Bram never has to read a specification to answer.
2. Claude seeds the questions on the board. Bram answers there, ticks "to discuss" when needed, and says so in the conversation. Points to discuss are settled in the conversation.
3. Claude reads the answers, writes each decision in [`decisions.md`](decisions.md) with its date, updates the docs it changes in the same commit, marks the questions decided and the lot closed.
4. The next lot is written only then, since its questions depend on the answers.

## The lots

To adapt as the answers come.

| # | Lot | Covers | State |
|---|---|---|---|
| 1 | Course, scope and method | What the first usable version is, for whom, on which device, how labour, charges and energy reach a recipe, channels, invoice reading, the AI connector, what the product is not (`framing/lot-1.json`) | Closed on 2026-11-30 |
| 2 | Technical base | Hosting, processes, storage, data access, shape of the interface, sign-in, the connector's sign-in and writes, offline, monorepo, styles, remote, CI and deployment (`framing/lot-2.json`); the stack is already chosen | Closed on 2026-11-30 |
| 3 | Domain | The bounded contexts, recipes and preparations, steps and times, losses, purchase offers and price history, rates, channel costs, VAT, the word for the margin, resold articles, units, the language of the code, the supplier report (`framing/lot-3.json`) | Closed on 2026-11-30 |
| 4 | Screens and mockups | The screens of M1, navigation, home, the recipe page, how cost, channels and incomplete recipes show, recipe entry, printing, where mockups live and who validates them, visual direction, theme, components, texts, the Activity page (`framing/lot-4.json`) | Closed on 2026-11-30 |
| 5 | Tests, evidence and definition of done | How the cost computation is proven, PostgreSQL adapters, end-to-end journeys, screenshots, the connector, what CI blocks, security level, accessibility, example data, backups, definition of done (`framing/lot-5.json`) | Closed on 2026-11-30 |
| 6 | Split into tickets | Whether M1 is delivered in slices, what follows M1, when screens are mocked up, the GitHub repository and the address, where backups go (`framing/lot-6.json`); then the milestones, epics and tickets are written. At the end, the first ticket can start | Closed on 2026-11-30; the tickets of M0 are written |
| 7 | After the critique | The points of the independent critique that are a choice: account control in M1 or M3, the assistant's authorisation screen, what the assistant reads in M3, navigation entries without a screen; and the `main` branch of the repository (`framing/lot-7.json`) | Closed on 2026-11-30 |
| 8 | After the critique of M1 | Six choices raised by the independent critique of the tickets of M1: what the assistant's writes show before the Activity page, a quantity whose unit does not convert, how a category is created, correcting a typing error, whether a recovered password removes the assistants, what follows a new password (`framing/lot-8.json`) | Closed on 2026-11-30 |
| 9 | The look of the base components | Nine choices that do not block development: the select redrawn, the states of the buttons the mockup does not draw, the invalid field, how a required field shows, the contrast of the field's border, the text of a wide button, a number written with a point before three digits, a purchase price dated tomorrow, and the texts of the sign-in screen (`framing/lot-9.json`) | Closed on 2026-12-01 |
| 10 | The screens of M2 | Ten choices the mockup of M2 had to make and the framing left open: how rated power becomes energy, which time carries the share of the workshop, the time of nested recipes, where the target margin rate is set, how VAT is typed, the labour switch, weeks of closure in the production hours, a recipe without working time, the colours of the margin rate, dated charges and kWh price (`framing/lot-10.json`). Answered with the validation of `mockups/m2.html`, before the tickets of M2 are written | Closed on 2026-12-01 |
| 11 | After the critique of the tickets of M2 | Seven choices raised by the independent critique of the tickets of M2, none blocking: what a base is on the list of recipes, selling only what counts in pieces, the screens of a venue without VAT, the channel the list opens on, how a product stops being sold, a missing hourly rate without labour, whether a duplicate keeps its selling prices (`framing/lot-11.json`). The tickets are written with Claude's recommendations; Bram followed six, and a duplicate keeps its selling prices (CPT-13.6) | Closed on 2026-12-01 |
| 12 | The redesign on Prune A | The open points of the redesign's specification ([`design/prune-a/redesign.md`](design/prune-a/redesign.md), section 7): the M1 versions of the mockups first, the dark appearance, the Réglages window and IA1, the menus, context menus, the command palette, windows, the minimum size, the phone layout, deletion, the new article's sheet, the day typed on High Sierra, the drafted copy, icons (on the decision board, private) | Closed on 2026-12-04: Bram answered every point, the recommendations kept but P-6 ("Aller à…" in the milestone); the tickets of UI are written on them (epic 25) |
| 13 | The milestones that follow | The choices the mockups of M3, M4, AL, M5, S and Mobile had to make (on the decision board, private). The AI choices B to F of [`product/analyses/2026-12-03-ai-in-app.md`](product/analyses/2026-12-03-ai-in-app.md), first asked here, were decided on 2026-12-03 ([`decisions.md`](decisions.md), "AI in the application, choices B to F") | Open since 2026-12-03, none blocking; each milestone's answers before its tickets |
| 14 | The future ideas | The choices the drawings of the catalogue's ideas that no milestone carries had to make (on the decision board, private) | Open since 2026-12-03; answered when an idea becomes a milestone |

The questions still open, with the lot each one waits for, are in [`questions.md`](questions.md).

## After the split

An independent critique of the tickets by agents that did not write them: fidelity to the decisions, criteria and tests, coherence across epics. The points where fixing a ticket is a choice become a lot of their own.

Run on 2026-11-30 on the milestones, the 17 epics and the tickets of M0. Its mechanical findings were fixed the same day; its choices are lot 7. It is run again on the tickets of each slice when they are written. Run on the 36 tickets of M1 the same day: 40 findings, the choices in lot 8, the rest fixed in the tickets.
