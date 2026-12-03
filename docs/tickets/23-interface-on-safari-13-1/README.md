# 23 The interface on the WebKit of Safari 13.1

One interface for the Macs with Apple Silicon and the Intel Mac on macOS 10.13 High Sierra, built for the WebKit of Safari 13.1, the newest that Mac gets ([`../../decisions.md`](../../decisions.md), "The supported Macs", "The interface on the WebKit of Safari 13.1"); and the interface that only shows what the core answers ("The interface only shows"). The target is written once and held by mechanical checks; the screens stop computing and formatting, the commands answering what they show; Base UI, which does not run there, is replaced by components of `packages/ui` ("What replaces Base UI"); the built-ins and the CSS newer than Safari 13.1 are rewritten, the look unchanged on the recent Mac; and Bram checks each screen on the Intel Mac. It replaces CPT-18.11, canceled.

Milestone: M1, recipes and material cost.

## Notes

The order, and why:

- The checks first: CPT-23.1 (the target in one place, the build targets, the check of the stylesheets) and CPT-23.2 (the checks of the JavaScript and of the interface that only shows). Each lands with an allowlist of the findings of the day, a file of `packages/tooling` that names each finding by its file and its feature with its count. A check fails on a finding the allowlist does not hold, on a count that grows, and on an entry no longer found, so the allowlist only shrinks: every later ticket, of this epic or not, adds nothing to it, and each ticket of this epic removes its entries. `pnpm check` stays green from the first ticket. CPT-23.18 removes the empty allowlists.
- French as the core writes it, CPT-23.3, which the screens' tickets use.
- The screens stop computing, each after the ticket that switches it to the commands, so that one screen is not changed twice at once: Purchasing, CPT-23.4 (its lists, after CPT-06.19), CPT-23.5 (the page of an article), CPT-23.6 (its writes take what was typed); Recipes, CPT-23.7 (the list, after CPT-07.24), CPT-23.8 (the recipe page, after CPT-07.25), CPT-23.9 (its writes take what was typed, after CPT-07.26); the Activité page, CPT-23.10 (after CPT-09.6). Each formatting module of the interface has its ticket:

  | Module of `apps/web/src` | What it does today | Ticket |
  |---|---|---|
  | `purchasing/listed-articles.ts`, `listed-suppliers.ts`, `article-filter.ts` | French order, priced last, search and type | CPT-23.4 |
  | `formatting/shown-numbers.ts`, `shown-quantity.ts` | amounts, unit prices, quantities, percentages, shares, days in French, with `BigInt` | CPT-23.4 to CPT-23.10, each removing its uses; the files go in the last of them |
  | `purchasing/unit-price-shown.ts`, `shown-pack.ts`, `offer-difference.ts`, `price-curve.ts`, `said-names.ts` | unit price and its reason, pack, difference to the preferred offer, the curve's values and standings, the names of the recipes that use an article | CPT-23.5 |
  | `purchasing/typed-numbers.ts`, the checks of `Name` in the forms of Purchasing | reading what was typed | CPT-23.6 |
  | `recipes/listed-recipes.ts`, `recipe-filter.ts` | French order of the lines and categories, the cost joined to the recipe, search and chip, the batch of a tile | CPT-23.7 |
  | `recipes/component-line.tsx` (`STEP`, the shown quantity and cost), `recipe-cost-card.tsx` (shares), `names/names-in-french.ts`, `shown-batch.ts` | the steps of minus and plus, a line's cost, the shares of the card, the names of a refusal, the batch of the header | CPT-23.8 |
  | `recipes/typed-yield.ts`, the reading in `component-line.tsx`, `component-adder.tsx`, `component-adding.ts`, `category-writes.ts`, `use-recipe-creation.ts` | reading what was typed | CPT-23.9 |
  | `recipes/component-adder.tsx` (`saidOf`, with `shownUnitPrice` and `recipes.list.per.*`) | the unit price of an ingredient and the cost per unit of a recipe among the proposals | CPT-23.9 |
  | `recipes/component-adder.tsx` (`statusOf` and the counts of its chips), `FilterChip.count` of `packages/ui` | the counts of the proposals, every one and of each kind, and the polite count; the count of a chip narrowed to a written text | CPT-23.9 |
  | `activity/journaled-values.ts`, `said-change.ts` (its values and names), the days of `activity-screen.tsx` | the values of a change, the days of the groups | CPT-23.10 |

- Base UI replaced, any time after CPT-23.2 and beside the screens: CPT-23.11 (native button, radio group, tabs and field, and the two libraries), CPT-23.12 (dialog and popover), CPT-23.13 (menu and select), CPT-23.14 (autocomplete, then Base UI removed).
- CPT-23.15, once the screens are done: the kernel's TypeScript out of the interface and the last built-ins newer than Safari 13.1.
- The stylesheets once Base UI is gone, since its components bring their own: CPT-23.16 (`packages/ui`), CPT-23.17 (`apps/web`).
- CPT-23.18 last: the built bundle checked, the minimum system version, and Bram's check on the Intel Mac, which is the human test of the epic.

The tickets of M1 not merged that show something (CPT-06.19, CPT-07.7, CPT-07.9, CPT-07.12, CPT-07.24 to CPT-07.26, CPT-09.6) hold these rules from the day the checks land: they add nothing to the allowlists, and a value they show for the first time (a duration of a step, the figures of the technical sheet) comes from the core already written. Each says so in a note. The tickets of M2 are rewritten for the port before M2 starts, and hold them too.

What the epic leaves out: the native features of a newer macOS, which the shell adds behind a check of the version (window materials, for example); the print of the technical sheet (CPT-07.7), whose Tauri API needs macOS 11; the assistant, whose clients need macOS 13 or later.
