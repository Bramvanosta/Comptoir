# Engineering rules

The default is Paddock's. Lot 2 and lot 3 may change any line, the change written in [`decisions.md`](decisions.md).

## Architecture

Since 2026-12-02 Comptoir is a macOS application built with Tauri 2, on the model of
Bram's application Ranch (its `docs/architecture.md` is the reference to read; decided in
[`decisions.md`](decisions.md), "A desktop application"). Since CPT-05.9 the core is Rust alone
("Core") and the interface React ("Interface"): the TypeScript of the contexts, of the kernel and
of the Node server, which was the specification of the port, is gone.

- Bounded contexts as before (Purchasing, Recipes, Profitability, the journal, the kernel
  they share), each a Rust crate with its domain (pure, no I/O, no framework) and its
  application (use cases as commands and queries, the ports it needs). Anything that can
  serve another project is a crate of its own.
- Adapters reach the outside world through the ports alone, each a crate: SQLite through
  sqlx, the clock, later the synchronisation. A port has a contract test run against the
  real adapter and an in-memory one beside it. The domain never names a vendor.
- The app crate holds the operations and the shells around them: the Tauri commands for
  the interface, the local MCP server (stdio) for an assistant, later the server mode for
  the synchronisation. Each shell converts its input and calls the same operation, so
  every shell answers the same shape and the same refusals.
- A crate names only what its manifest lists and never a crate that depends on it, so a
  forbidden dependency does not compile; a test checks each manifest for what it must not
  list, as Ranch's `tests/dependency_rules.rs` does.
- The wire types are generated for the interface (tauri-specta), never written twice.
- Identifiers are made by the core (UUID v7). Every write goes with its entry of the change
  journal in one transaction; an entry names its actor, its station and its time, so a
  later synchronisation can replay it. Migrations never change once shipped.
- The interface only shows what the core answers ([`decisions.md`](decisions.md), "The
  interface only shows"). The core computes (amounts, quantities, ratios, costs, shares,
  differences, sorting, comparisons, search) and writes every value shown that derives
  from the data (numbers, amounts, percentages and days in French, units and their
  plurals, lists of names); the interface keeps the layout, the interaction and the static
  texts of its catalog, and a write sends what was typed, as text, for the core to read
  and refuse on its field. The production code of `apps/web` and `packages/ui` imports
  nothing of `@comptoir/kernel` and names neither `BigInt` nor `Intl`, which Biome
  refuses. The screens reach the core through the generated commands alone.
- The interface runs on the WebKit of Safari 13.1, the newest of the Intel Mac on High
  Sierra ([`decisions.md`](decisions.md), "The interface on the WebKit of Safari 13.1"):
  the browserslist `safari >= 13.1` of the root `package.json` is the one target, from
  which the build derives its own. `pnpm check` refuses what Safari 13.1 lacks: in the
  stylesheets, by the check of `packages/tooling` on `@mdn/browser-compat-data`; in the
  production code of the interface, the built-ins by a TypeScript project whose `lib` holds
  only what Safari 13.1 has, the Web APIs by `eslint-plugin-compat`; `pnpm check:bundle`
  reads the built bundle with `es-check`. A feature without an equivalent there is not used, and a dependency whose
  bundle breaks the check is replaced. Bram checks each screen on the Intel Mac at each
  release that changes the interface.
- One composition root per binary, where the adapters meet the ports.

## Core

The Rust core is a Cargo workspace at `src-tauri/` (see "Toolchain", since CPT-19.1). Its crates
under `src-tauri/crates/`: the kernel `comptoir-kernel` (the values, their French writing, the
ports `Clock`, `IdGenerator` and `StationTime`), the journal `comptoir-journal` (the actors, the
entries, the ports `WriteUnit`, `ChangeJournalReading`, `DeletionReading`, `WriteReading` and `WriteToUndoReading`), the contexts `comptoir-purchasing`,
`comptoir-recipes`, `comptoir-profitability`, `comptoir-assistant` and `comptoir-requests`, the adapter `comptoir-sqlite` (the database, its
migrations, the stores of the contexts, the write and read units, the export and the import), and
the test crate `comptoir-example-data`. The app crate `comptoir` composes them
(`src/purchasing.rs`, `src/recipes.rs`, `src/profitability.rs`, `src/journal.rs`). An operation is
an `*_inner` function of `src/commands/`, its wire types in `src/contract/`, called by three
shells: the Tauri commands of the window (feature `desktop`), the tools of the local MCP server
`comptoir-mcp` (`src/shells/mcp/`, described in [`mcp-tools.md`](mcp-tools.md)), and the routes of
the journeys' shell `comptoir-journeys` (`src/journeys/`, never shipped). How an operation is added
is under "Since CPT-18.3".

The change journal and the write unit (CPT-09.1, CPT-19.6). Every write of an object a person
edits goes with its entry of the change journal in one unit: both are kept, or neither. The one write
kept without an entry is an invoice before its recording (CPT-29.1, decisions.md, "The choices of the
tickets of M5", 2): its work marks it with `Entries::keep_invoice_outside_the_journal`, which keeps the
invoice alone (its store masks it in memory and counts its rows on SQLite, with
`SqliteStores::changed_invoice_rows`); any other write without an entry, beside it too, fails
`WriteFailure::Unrecorded`. A use case
reads and writes inside its unit through the unit's stores alone, never through a port beside it,
and records each change with `Entries::record`; the actor comes from the composition of the shell,
never from the use case. On SQLite (`SqliteWriteUnit` of `comptoir-sqlite`) a unit begins with
`BEGIN IMMEDIATE` under a busy timeout, so the units of the application and of the MCP server
follow each other whole, a unit reads what the one before it committed, and the value before a
change, read inside the unit, is never journaled twice nor lost. An entry holds the actor, the
station, the time, the kind of the object (the glossary's word in lower case, hyphenated, chosen
by the owning context), its identifier, the action (`created`, `changed`, `deleted`) and the
fields changed with their JSON values before and after; the domain refuses a change that names no
field, values that do not fit the action, a text empty, too long or holding a control or format
character, and a value nested deeper than 32 levels, with a message that never repeats a value.
The order of two entries is their `recording_number`, which SQLite numbers at the insertion. Since
CPT-16.6 each entry keeps its write, `write_id`, the identifier of the first entry its write unit
recorded, or since CPT-16.16 of the entry the use case names the lead of the write
(`Entries::record_lead`), and the write an undo undoes, `undoes_write_id`, null for every other write (migration
0030); an entry written before holds neither, and its write is read as the entries that share its
time, its station and its actor with consecutive recording numbers (`JournalWrite::of_the_entry`,
the port `WriteReading`). A deletion is undone from the journal (`undo_deletion`, decisions.md,
"A deletion written at once, undone from the journal"): the port `DeletionReading` of the journal
reads the write of the last deletion of an object (`UnitOfADeletion`), and each context writes
back what its values before hold, with the same identifiers, in a unit of its own that journals
each row as created and names the deletion's write as the write it undoes (`Entries::undoing`);
what holds since is refused with an `UndoOutcome` (`nothing_to_undo`, `name_taken`, `gone`,
`place_taken`, `unreadable`), which the screens say by an `UndoReason` of the contract, with
`changed_since`, `not_undoable` (also for `across_contexts`) and `refused_since` (a context's own
rule no longer met) since CPT-16.9. Any write of the journal is undone the same way (CPT-16.1,
decisions.md, "The undo of a write"): the port `WriteToUndoReading` reads, inside the unit, the
write of an identifier and the later writes about its objects, each whole, an entry also being
about an object the write created when it names it as its owner by a field of `OwnedBy` (a price
by `offerId`, a variant by `articleId`); `WriteToUndo::undoable` nets out each later write with
its undo, and refuses `changed_since` naming the latest later write still in effect (`LaterChange`),
`not_undoable` for a write of the system, `nothing_to_undo` for a write undone; an undo that would
record no entry is refused `nothing_to_undo` too (`unless_it_wrote_nothing`, on `Entries::is_empty`). Purchasing undoes
its writes with `undo_purchasing_write`: a deletion as `undo_deletion` does, otherwise each entry
the latest first, what it created deleted and what it changed changed back through the rules of
each use case, then the offers of each article checked against its variants; a move, a merge and
a write of another context are refused `across_contexts` until the undo across contexts
(CPT-16.18). Recipes undoes its writes with `undo_recipes_write` (CPT-16.7): a deletion as
`undo_recipes_deletion` does, a category back at its place, otherwise each entry the latest first,
what it created deleted through `delete_recipe`, `remove_component`, `remove_step` or the deletion
of a category no recipe is in, what it changed changed back through the change of its kind, the
order of the steps and of the categories put back; a component or a step added since to a recipe
it created, a recipe put since in a category it created, a step added to or removed from a recipe
whose order of the steps it changed, is a later change (`OwnedBy` on `recipeId` and `categoryId`,
with `or_changing` on `stepOrder`). Profitability undoes its writes with
`undo_profitability_write` (CPT-16.8): a deletion as `undo_profitability_deletion` does, which also
restores an amount, a dated value and a packaging removed on its date or after its sale's packaging;
otherwise each entry the latest first, what it created deleted through the use case that deletes
it (a dated value removed, a charge deleted, a sale stopped, a packaging removed) or, for a channel
and an appliance, removed by the stores (`remove_channel`, `remove_appliance`, which reads no table
of Recipes), what it changed changed back through the change of its kind (the `..._with_its_entry`
work of each use case), then what it deleted restored in its order, a channel at its position
(`restore_channel`). The undo of a deletion whose write did more than delete the object with what
it carries undoes the whole write, in Profitability and, since CPT-16.9, in Purchasing through the
app crate's `undo_purchasing_deletion` (a merge, a variant deleted beside a change of the others); an amount added since to a charge it created, a packaging to
a sale, a sale to a channel and a step to an appliance are later changes (`OwnedBy` on `chargeId`,
`saleId`, `channelId` and `applianceId`). The app crate undoes a write whatever the contexts its
entries belong to with `undo_write` (`src-tauri/src/undo.rs`, CPT-16.18): it reads the write with
the `OwnedBy` of the three contexts (`PURCHASING_OWNED`, `RECIPES_OWNED`, `PROFITABILITY_OWNED`) and
a component pinned on an offer the write moved, cuts its entries into runs of one context in their
order and has each context undo its runs the latest first (`undo_purchasing_entries`,
`undo_recipes_entries`, `undo_profitability_entries`, each the work of its context's undo without
the reading of the write). A move or a merge takes its
offers back as they were through `ArticleOffers::taken_back`, a merge's article restored first and
its components pointed back by their identifiers (`RecipeRepository::point_component_at_article`).
The operations and commands of the undo of a write are in `src-tauri/src/commands/undo.rs`
(CPT-16.9): `read_write_to_undo` reads the write with the names its objects had then
(`read_listed_write`), asks `whether_it_undoes` (the undo run in a write unit that ends in `Undo`,
so that its answer is the one `undo_write` would give, each context's refusal included), then
says what comes back: a write of prices through Purchasing's `read_prices_undone` (the prices of
each offer now and after the undo, a correction's offer read from its price as it is now, as an
`OfferPricesNowAndAfter`, which `read_prices_added` answers too for prices asked on a day,
CPT-16.17) and the
costs at those prices, a choice of preferred offer through the cost of the offer made preferred
again, else the recipes the write reaches, named without a figure; an offer left without a unit
price names its recipes without a figure too. `undo_write` undoes it, a refusal answered
`write_not_undone` with its `UndoReason` and the core's sentence (`reason_said`; the banners of
a deletion show `DeletionNotUndone::said` the same way, the web keeps no text of a reason). The
journal marks undos and undone writes: `ChangeJournalReading::undos_of` reads the undos of the
writes of a page and of their undos (a recursive read on the index `change_entry_by_undone_write`,
migration 0031), `UndoneWrites::undone_by` keeps the undo still in effect, and `ShownJournalChange`
carries `undoes` (the page says `a annulé un changement de` its object) and `undoneBy`. A write
that has nothing left to undo says whether an undo undid it or what it did is no longer there.
In tests, `InMemoryJournal` is the journal an
`InMemoryWriteUnit::on` records into and that `InMemoryPurchasing::reading`,
`InMemoryRecipes::reading` and `InMemoryVenueSettings::reading` read inside the unit. The
product only adds entries: the triggers of `change_entry` refuse an update, a deletion, an
emptying and a replacement, which stops a bug and a careless hand, not whoever holds the file. Who
may erase an entry, and how long entries are kept, is an open question
([`questions.md`](questions.md)); an erasure would go through a migration that replaces the
triggers and journals the erasure itself.

The requests to validate (CPT-16.2, Q-209, Q-416). The context `comptoir-requests` keeps a
request: the assistant that asked it with the name it declared, its station, its time, the write
that journaled its asking (`asked_in`), the last entry of the journal when it was checked
(`asked_after`), what it asks as data (`Asked`: the deletion or removal of one object by its kind
and identifier, the prices of offers of one supplier from one day, a recipe written whole as the
JSON value its tool sends, the merge of two articles with the offer the kept article prefers when
the assistant chose one), what it is about (`objects` by kind and identifier, `named` and
`referenced` by identifier alone) and its state (waiting, accepted at a time with the write it made, refused at a
time). Its ports are `RequestRepository` (in a unit; `decide_request` keeps a decision only while
the request waits), `RequestReading` (outside a unit, the waiting ones latest first) and
`LaterEntriesReading` (inside a unit, the last recording number and the entries recorded after
one), with the contract suite `requests_contract!`, run in memory by `tests/requests_in_memory.rs`
and on SQLite by `comptoir-sqlite`'s `tests/requests.rs` (CPT-16.10). On SQLite a request is a
row of the table `request` (migration 0032, its indexes of the journal in 0033): what it asks is a word (`asks`) and a JSON object the
adapter reads back field by field (`asked`), what it is about three JSON lists, its state with the
time and the write of its decision, and a `position` for the order of those kept at one time;
triggers refuse that a decided request changes, so it never waits again, that what a request asks
changes, that a request is removed, so none is kept again waiting, and that a request is replaced;
the import drops them and creates them again inside its unit, as it does those of the journal. `entries_after` reads, on the unit's connection and from the number of the check on,
the entries of the request's identifiers whatever their kinds (index `change_entry_by_object_id`),
those of each kind of `OwnedBy` that name one of its objects or named identifiers (index
`change_entry_by_kind`), and those of every write an undo joins to theirs, whichever way and in
turn, the undos of a write and the write an undo undoes, also about other objects (indexes
`change_entry_by_undone_write` and `change_entry_by_write`): each a seek, never a scan of the journal, which a unit test of
the adapter holds with `EXPLAIN QUERY PLAN`. The operation a request asks runs through the port
`RequestedOperations`, inside the unit of the request, which the app crate composes from the use
cases of the contexts (CPT-16.11, `src/commands/requested.rs`): `OperationsOfTheRequests` runs each
operation through the use case of its context, the stores and the entries of the request's unit
lent to it as a write unit of its own (`WithinTheUnit`), so that the operation and the request are
one write and no context gains a second entry point; a refusal of the operation is the typed error
its command answers, written by the same function as the command's (`article_not_deleted`,
`merge_refused`, `draft_refused`, and the others). The kinds a deletion may ask are
`DELETABLE_KINDS`; the prices of a supplier go through Purchasing's `add_purchase_prices`, a recipe
written whole through the draft kept (`draft_created_in`). Asking (`ask_request`, an assistant only) runs the
operation in a write unit that ends in `Undo`, so that a request is checked against exactly the
rules of its operation, each context's refusal by its own rules, and refused at once with that
refusal, nothing kept; otherwise a unit of its own keeps it waiting, journaled as a `request`
created by the assistant. What it is about is read from that check (`what_it_is_about`): the
object of a deletion and the objects the operation changed or deleted, by kind and identifier;
the identifiers what it asks names (`named`: the supplier and each offer of prices, both
articles of a merge and its preferred offer); and the identifiers the operation named by a field
ending in `Id`, the value of an object it created or the value after of one it changed (a
recipe's `categoryId`, a component switched to another `articleId`), whatever their kinds
(`referenced`), the objects it created left out since their identifiers are made again at the
acceptance. Accepting (`accept_request`,
the person only) runs the operation and keeps the request accepted in one unit of the person, one
write whose first entries are the operation's and whose last, the request's, holds `askedBy` and
`askedAt`; it is refused, nothing written and the request still waiting, when an entry recorded
after `asked_after`, read in the unit of the check so that a write between the check and the
keeping counts, is of one of its objects, or names one of `objects` or `named` by a field of
the `OwnedBy` the app crate gives (only the object itself of a `referenced` identifier counts,
so a recipe created since in the same category does not), its write still in effect once each write is netted with its undo
as `WriteToUndo::undoable` nets them (`changed_since`, `Request::changed_since`), or when the
operation refuses; a request decided already is refused `no_longer_waiting`, so two acceptances,
or an acceptance and a refusal, decide it once. Refusing (`refuse_request`, the person only)
writes its state and its entry alone. A unit reads what it keeps beside its entries from them:
`Entries::time`, `station`, `write` and `made`. A request is decided, never undone (CPT-16.11,
`src/undo.rs`): the undo of an acceptance's write undoes its operation and skips the entries of
the request, which stays accepted; a write that holds a request alone, its asking or its refusal,
is refused `not_undoable` (`UndoWriteOutcome::Request`), with a sentence of its own.

The app crate's operations of the requests are in `src/commands/requests.rs` (CPT-16.11). Its
commands are `list_requests` (the requests of the states asked, the waiting ones by default, the
latest first, each with its sentences, `verbShown`, `objectShown` and `detailShown`, and the count
`countShown`, "3 demandes à valider"), `accept_request` and `refuse_request`, for the person;
`ask_request_inner`, which the tools of the connector call (CPT-16.3, CPT-16.12, CPT-15.14), has
no command and no binding. `read_request` (CPT-16.17, `src/commands/request_reading.rs`) answers
a request as its inspector shows it (`ShownRequestToDecide`): for a request waiting, what it would
change, every figure the core's and nothing kept (what a deletion takes with it, the prices of a
supplier before and after on their day with the recipes whose cost changes, a recipe written whole
with its full cost, a merge as `preview_article_merge` says it), and whether it would be accepted
now, read by `whether_it_accepts` (`notAccepted`, else `acceptShown`); for a request decided, what
was decided alone. `list_requests` takes the ports of the full costs (`FullCostsPorts`) and asks
as many statements whatever the number of requests (`tests/requests_read_statements.rs`): the
writes of every asking in one read (`WriteReading::writes_of_the_ids`, `read_listed_writes`)
named in one pass of `names_at_their_entries`, the articles of every offer of prices in two, and
the figures of the lines of the requests waiting (CPT-16.17): the recipes with their components
once, the channels with their sales once, and the articles once, which a recipe written whole
does not create again. The sidebar counts the
requests waiting beside Activité (`read_sidebar`, `activity.requestsShown`). The journal tells a
change of a request by a verb the core writes (`ShownJournalChange.verbShown`, `null` for any other
change) and the member `request` of `JournalSaid`; an asking is never a line of the day (a request
waiting shows only under "À valider"), its decision says it: a refusal by its own line, "a refusé
de supprimer", an acceptance by its operation, its detail opened by "Demandé par Assistant exemple
à 15:40.", an example. The journal's read leaves the askings out (`ChangeEntry::is_an_asking`, the journal's
`ASKED_OBJECT_KIND` created): `latest_writes` walks past them and `entry_actors` counts none, in
memory and on SQLite, so the pages, their marks and the day they continue, the search and the
actors' chips all read the same writes (the contract case
`leaves_the_askings_out_of_the_writes_and_of_the_actors`).

Example data (CPT-05.5, CPT-05.8). One fictional set, the pastry shop of the mockups, lives in
the crate `comptoir-example-data` (`src-tauri/crates/example-data/`), `example_data()`, as plain
data with the kernel's values (no float), its identifiers fixed and readable (the first digit
says the kind: `article_id`, `recipe_id` and the others write them), its figures those of the
mockups on the set's `today` (2026-11-30), which is the clock of its load and of its reading
(`load-example-data`, CPT-05.2, and any development use), so that its figures are the mockups'
whatever the day and its price dated 2026-12-01 keeps waiting, a recipe listed after every
recipe it nests, its keys of types, colours, icons and kinds equal to the domain's. Beside its
sources, `reference-cases.md` writes by hand, for each recipe of the set, its lines (quantity,
loss, quantity bought, converted quantity, unit price, cost) and its total, exact, the cost per
unit rounded to the cent; `reference_cases()` reads it through `parse_reference_cases`, which
refuses a case it cannot read whole naming its line. Since CPT-14.9 the set also holds the data of
M2 (the settings of the venue, its appliances, its channels and what they sell, with their
packaging), and the file a second part after the heading `# Reference cases of the full cost and
the margin`: for each product sold, its working time and energy lines with their bases pro rata,
its parts, its full cost per unit and for the batch with and without labour, and on each channel
its price, VAT rate, channel costs, margin, margin rate, target and minimum price; a figure that
no decimal writes is a fraction (`7/120 €`), a bound of an incomplete cost is `at least` or `at
most`. `parse_reference_file` reads both parts, `full_cost_cases()` the second; the tests prove
every figure of a case from its lines and from the set, as `reference_cases.rs` does. Since
CPT-15.5 the set holds the earlier prices the supplier report draws, appended after the others so
that every identifier keeps its own and no current price changes, and the file holds a third part
after the heading `# Reference cases of a price that changes`: for a unit price of an article that
goes from one price to another, the two prices with their offer and their day, the recipes that
hold the article at any depth with what their batch takes of it, the change, the full cost of the
batch before and after, exact, and per unit, and the margin rate of each of their products on each
channel before and after with its state; `price_change_cases()` reads it, and the tests prove each
line from the set. Since CPT-29.11 the set holds, appended after its other data, the supplier
invoices recorded (`invoices`), each line at the price the set has for its offer on the
invoice's day and linked to that price, which it gives when the price is dated that day and
matches otherwise, or left, with each invoice's VAT at each rate rounded to the cent; and the
invoice to read (`invoice_to_read`), as a reading answers it, each figure as written. The crate
writes the PDF of each (`invoice_files()`, one page in PDF 1.4, an uncompressed stream, Helvetica
in WinAnsiEncoding, nothing embedded, no date), committed in `invoices/` and checked equal to what
it writes, written again by `COMPTOIR_UPDATE_SNAPSHOTS=1`; the third part holds the case of the
price that invoice gives. Since CPT-27.19 the set holds the recipe "Formule brunch" (in the
category "Formules"), the formula of its brunch, and, appended after its other data, its forecast
(`forecast`): settings, calendar, four sales, one of each way, charges, staff, investments,
financing and scenarios, every object with an identifier of the kind `d` and a second digit for
its sub-kind (`forecast_id`); the fourth part of `reference-cases.md` works it out line by line,
its five cases read by `forecast_cases()` as figures, `Label: value`, and tables known by the
first cell of their header, each cell read for what it writes (a figure with its unit and the
decimals it is rounded to, a bound, a month, a text); its tests work the forecast out again from
the set (`tests/forecast_model`) and hold each figure to the exact value rounded as it is written.
The crate is a test crate (`TEST_CRATES` of
`tests/dependency_rules.rs`): it lists only what a context may list, and is listed only among
`dev-dependencies`, or by the app crate as an optional dependency behind the feature
`example-data` that no feature of the release turns on. Its tests hold the set, one object a
line, to a literal of the set as the TypeScript wrote it, and every rule of the domain the
loader meets to accept it. The loader opens a folder as the application does, the core making
its venue, and names that venue as the set does ("Pâtisserie exemple", decided on 2026-12-18),
its zone left as the core made it. Every e-mail of the set ends in `exemple.test`, the venue and
every supplier are named as examples, the channels, appliances and fixed charges bear common
names (`fictional_only.rs`), the articles and recipes being ordinary products of a fictional
shop. What the mockups do not show is an example of the set: the compositions of the recipes
other than the tart are invented to land on the mockups' figures, and the price that waits sits
on an offer that is not preferred (the butter at Grossiste exemple), so it changes no cost. The
history the mockup's Activity screen shows (the Financier's 8 components and 5 steps, the Flan's
step 4) is not part of the set. The tart's appliance is "Four ventilé", the name of the
appliances of M2 (CPT-11.5), where the mockup of M1 writes "Four".

Articles (CPT-06.2, CPT-06.9, CPT-06.14, CPT-06.16). The Purchasing context, the crate
`comptoir-purchasing` (`src-tauri/crates/purchasing/`), keeps the articles in the SQLite table
`article` (migration `0003_create_article.sql` of `comptoir-sqlite`). An article (`Article`,
`domain/article.rs`) has a name (the kernel's `Name`), a type (`ArticleType`: an ingredient,
packaging, or an article resold as it is), the unit it is dosed in, and the weight of a piece and
of a litre when they are known, each a mass above zero in grams or kilograms. The name of an
article belongs to one article whatever the case of its letters: the domain folds it, the
application writes the folded name in a column of its own, `folded_name`, and the unique
constraint `article_folded_name_unique` decides, never `lower()` of SQLite, which folds only the
letters of ASCII. In a table, a ratio is two `TEXT` columns of 1 to 40 digits,
`<what>_numerator` and `<what>_denominator`, the denominator above zero; a quantity adds
`<what>_unit`, checked against the closed list of units; a quantity that may be unknown has its
three columns null together. The table refuses what the domain refuses: the type and the unit
are checked against the closed lists, and a weight is a mass above zero, its numerator checked
above zero and its unit checked to be the gram or the kilogram. In an argument, an answer and an
entry of the journal, a ratio is `{ numerator, denominator }`, two whole numbers in base ten as
texts of at most 40 digits, the sign apart, which is what the columns keep, and a quantity is
`{ value, unit }`. The bound is on what is read from outside and stored; a computed ratio (a unit
price, a cost) has none, since it may be longer than what a table keeps. Every row is read back
through the domain, and a row the domain refuses fails its read as corrupted, never a value half
read: a ticket that tightens a rule of the domain ships with a migration that brings the existing
rows inside the rule, and a ticket that changes how a name is folded ships with a migration that
rewrites the folded column, since the unique constraint compares what the column holds. The
commands are `list_articles` (see "The list of articles"), `read_article` (the article as its page
shows it, `ArticleOnItsPage`), `read_article_uses`, `create_article`, `change_article` and
`delete_article` (`src/commands/articles.rs`); an unknown article is `unknown_article`, a name
already used `article_name_already_used` with `article: { id, name }`, a value the core cannot read
the refusal `invalid_input` on its field. Journaled: object kind `article`, fields `name`, `type`,
`unit`, `pieceWeight`, `litreWeight`.

What uses an article. The deletion of an article reads it for a change
(`find_article_for_change`) and asks what uses it through the port `ArticleUses<S>` of Purchasing
(`application/article_ports.rs`), on the stores of the same unit: the app crate fulfils it with
`WhatUsesAnArticle` (`src/purchasing.rs`), the offers of the article, then the recipes it is a
component of, so Purchasing never lists Recipes ("Writes of the recipes and their order"). An
article a recipe uses is refused, `article_in_use`, with `uses: [{ kind, id, name }]`, every one of
them, the identifier the recipe's, the name the one the message says; the message, like the one of
`supplier_in_use`, names the first three and says how many more there are (`said_in_use` of the
kernel). Its offers do not keep it (CPT-10, decisions.md, "An article deleted with its offers"):
the deletion removes them in its unit, each with its prices from the latest, the preferred offers
last, then its variants, then the article, the lead of the write, so that the undo of the write,
which brings back the latest deleted first, adds each preferred offer before the others. Only the
undo of the creation of an article still counts its offers as uses (`ItsOffers::KeepIt`), an offer
added since refusing it as `article_in_use`, an offer named by `Pack::said`. The same port
answers `uses_as_an_ingredient`: what uses the article as an ingredient, where packaging has no
place, the offers answering none. A change that would turn an article into packaging asks it in its
unit, and an article used as an ingredient is refused, `article_used_as_an_ingredient`, with the
same `uses`; its offers do not prevent the change. `read_article_uses` answers the same outside any
unit, the article and its uses read at one time (`ArticleUsesReading`), so an article deleted in
between is answered as unknown, with how many recipes and how many offers it has as French writes
them (`recipesShown`, `offersShown`): the question before the deletion of an article with offers
says they go too.

Suppliers and offers (CPT-06.3, CPT-06.10, CPT-06.12, CPT-06.15). Purchasing keeps the suppliers
in the table `supplier` and the offers in the table `offer` (migrations `0004_create_supplier.sql`
and `0005_create_offer.sql`). The name of a supplier is the kernel's `Name`, folded and unique as
the name of an article is (`supplier_folded_name_unique`); `domain/named.rs` holds the labels of
what Purchasing names. The note of a supplier is a text of at most 2000 characters once trimmed,
with line breaks (the kernel's `optional_text_of`); it refuses a tab, every other control character
and every format character but the zero width joiner, so an emoji sequence passes; empty, it is no
note, and the table refuses an empty one. An offer (`Offer`, `domain/offer.rs`) ties one article to
one supplier, which never change, with a pack (`Pack`, `domain/pack.rs`: a pack size, a quantity
above zero in any unit, whether or not it converts to the unit of the article, and an optional name
of 1 to 60 characters on one line) and whether it is the preferred offer of its article. The table
holds two foreign keys without cascade and a partial unique index, one preferred offer per article
(`offer_one_preferred_per_article`). The rules of the preferred offer live in one object of the
domain, `ArticleOffers`, built over the offers of one article and tested without a store: the first
offer added is the preferred one; choosing another clears the earlier one, then sets the new one, in
that order so the index is never violated, and choosing the preferred offer changes nothing; the
preferred offer is not removed while its article has other offers, and the only offer of an article
is removed. Each of `add`, `choose` and `remove` answers a refusal as a value or what is to be
written (`OffersToWrite`: the replacements in the order to write, the additions, the removals);
nothing else sets the preference of an offer. The use cases `add_offer`, `choose_preferred_offer`
and `delete_offer` write what it answers with one entry of the journal per offer written
(`write_with_their_entries`); a store that answers it replaced or removed nothing that the unit had
just read is a fault of the code (`OfferFault`), never a refusal, and the unit keeps nothing, never
half a choice. `change_offer` changes the pack size and the name of the pack of one offer, with one
entry. The removal of the preferred offer among others is `offer_is_preferred`. `Pack::said` is how
a pack is said in a refusal or a use: its name when it has one, then its size in the unit as
written (`plaque, 1 kg`), the number with a comma before its decimals, never rounded. The commands
are `list_suppliers` (see "The suppliers screen"), `read_supplier`, `create_supplier`,
`change_supplier` and `delete_supplier` (`src/commands/suppliers.rs`), `list_offers_of_article`,
`add_offer`, `choose_preferred_offer`, `change_offer` and `delete_offer`
(`src/commands/offers.rs`). `choose_preferred_offer` takes the article and one of its offers and
answers the offers of the article, since choosing one changes two: `unknown_offer` for an offer that
is not one of that article, nothing written for the offer that is preferred already.
`change_offer` takes the pack alone, never whether it is preferred. An unknown supplier is
`unknown_supplier`, a name already used `supplier_name_already_used`, a supplier that has offers
`supplier_in_use`, which names each offer as its article's line says it. Journaled: object kind
`supplier` (fields `name`, `note`) and `offer` (fields `articleId`, `supplierId`, `packSize`,
`packName`, `isPreferred`); an entry of an offer holds identifiers, not names.

Writes of the offers and their order. A write unit of SQLite takes the lock of writing as it begins
(`BEGIN IMMEDIATE`), so two units follow each other whole and a unit reads what the unit before it
committed. Every use case that adds, changes, chooses or deletes an offer first reads its article
for a change, then the offers of the article, through one place, `offers_for_change_of`
(`application/offer_writes.rs`); a change and a deletion read the offer first to learn its article,
then go through the same place (`offers_for_change_of_the_article_of`), which reads the offer again
among the offers of the article. Adding an offer then reads the supplier for a change. The order of
the context is the article, then the supplier. The deletion of a supplier reads it for a change,
then asks its offers through the stores of its unit (`offers_of_supplier`); the deletion of an
article asks its uses the same way. So an offer added while its supplier is deleted either exists,
and the deletion is refused with the offer, or meets no supplier and is answered
`unknown_supplier`: a foreign key never fails in front of a caller, and the foreign keys without
cascade refuse what the core would have refused, whatever it checked before. The offers of an
article are shown the preferred one first, then by the name of the supplier, then by the pack as it
is said, which is a text (`10 g` comes before `2 g`), then by their identifier
(`in_the_order_shown`); the offers of a supplier are named by the name of their article, then by
their pack, then by their identifier (`in_the_order_named`, the order `supplier_in_use` names them
in): an order is total, so two offers named alike never swap, the texts compared by UTF-16 code unit
(`compare_texts` of the kernel).

Purchase prices (CPT-06.4, CPT-06.13, CPT-06.15). Purchasing keeps the purchase prices in the table
`purchase_price` (migration `0006_create_purchase_price.sql`): the dated price of one offer, the
amount of its pack excluding tax. The date is the kernel's `CalendarDay`, a day with no time and no
time zone, read from the text `YYYY-MM-DD` by `CalendarDay::parse` alone, refused when the calendar
does not have that day, kept as that text (checked by `date(date) IS date`) and travelling as it
in the commands and the journal; the command reads a `String` and gives it to `CalendarDay::parse`,
whose refusal is `invalid_input` on the date. A price is dated 2000-01-01 or later and, when it is
entered (`PurchasePrice::entered_on`), the day after today at the latest. Today is the day at the
station, read once by a use case from `StationTime::today()`, before its unit, never from the clock
or the machine. A price is entered once it applies, or the day before, so that a change of tariff
announced for tomorrow is entered today and waits. The amount is the kernel's `Amount`, zero or
more (a free sample), kept as two `TEXT` columns and travelling as a ratio. An offer has one price
per day: the unique constraint `purchase_price_one_per_offer_and_date` decides between two
additions, and the second is `date_already_priced`, which names the date. Correcting a price
changes its amount alone; removing deletes it. A price counts from its date only: the current price
of an offer is the one with the latest date up to today (`current_price_among`), a price dated
tomorrow waiting and becoming current at midnight by itself, with no write; on SQLite a read as of a
day binds that day, never `date('now')`. The prices of an offer are listed from the latest to the
earliest, a price that waits included, so a person sees it. Every use case that adds, corrects or
removes a price first reads the article of its offer for a change, through the one place the offers
use (`offer_for_change_of_its_prices`, `price_for_change`). Deleting an offer removes its prices in
the same unit, the latest first, each with its entry, before the entry of the offer; the foreign
key of a price on its offer has no cascade. The commands are `list_purchase_prices_of_offer` (with
`today`, which a screen takes its default date from, never from the clock of the window),
`add_purchase_price`, `correct_purchase_price` and `remove_purchase_price`
(`src/commands/purchase_prices.rs`); `add_purchase_prices` (CPT-16.11), which no command calls but
the prices of a request accepted, adds the prices of several offers of one supplier from one day in
one unit, refused whole on the place of the price refused in the list (`price_of_the_list_refused`, its reason, an offer given twice among them, and the path of its offer, `prices.N.offerId`); an unknown price is `unknown_purchase_price`. Journaled:
object kind `purchase-price`, fields `offerId`, `date`, `amount`.

The unit price of an article is a pure function of the domain, `unit_price_of`
(`domain/offer_price.rs`), given the article, its preferred offer if any and the current price of
that offer if any. It answers the exact amount, never rounded, of the reference quantity of the
article (`reference_quantity_of`, the kernel's `Unit::reference_quantity`: one kilogram for an
article dosed in grams or kilograms, one litre for millilitres or litres, one piece for pieces),
with the offer and the price it comes from, or the reason it has none (`NoUnitPriceReason`:
`no_offer`, `no_price`, `pack_does_not_convert`). The pack size is brought to the dimension of the
article: directly inside a dimension; across two with the conversion the article itself holds, in
either direction. Without it the answer names the missing conversion, from the dimension of the
pack to the dimension of the article. Between a volume and pieces an article holds no conversion
and none is chained through the mass, even with both weights, until a real article needs it. A
price of zero is a unit price of zero. Only the preferred offer counts, whatever the other offers
cost. A missing unit price is a normal answer, not an error: the cost of a recipe says which
ingredient has none and why. `read_unit_price_of_article` (`src/commands/unit_prices.rs`) answers
it as a union told apart by `outcome`, then by `reason`, an unknown article being
`unknown_article`; the offers of an article carry each its current price and the unit price it
gives the article (`list_offers_of_article`: two reads whatever the number of offers, the article
then its offers, each with its current price), and the list of the articles the unit price of each
(`list_articles_with_their_unit_prices`: two reads whatever the number of articles, the articles
then the preferred offers, not one unit).

Recipes (CPT-07.1, CPT-07.14, CPT-07.16, CPT-07.19, CPT-07.21). The Recipes context, the crate
`comptoir-recipes` (`src-tauri/crates/recipes/`), keeps the recipes in the SQLite table `recipe`
and their components in `recipe_component` (migrations `0007_create_recipe.sql` and
`0008_create_recipe_component.sql` of `comptoir-sqlite`). A recipe is one aggregate, `Recipe`
(`domain/recipe.rs`): a name (the kernel's `Name`, unique once folded, the table's unique
constraint `recipe_folded_name_unique` deciding between two writes), a yield and its ordered
components. The yield (`Yield`, `domain/recipe_yield.rs`) is a quantity above zero of any
dimension; in pieces it carries the noun of a piece, one line of 1 to 40 characters, required
for pieces and refused for a mass or a volume. A component (`Component`, `domain/component.rs`)
is a line of its own identifier: an ingredient (an article, by its `ArticleId`, which never
changes), a quantity above zero in any unit, whether or not it converts to the unit of the
article, and an optional note of one line of 1 to 120 characters. The note keeps an emoji
sequence, as the note of a supplier does: it is read by the kernel's `optional_note_line_of`,
which refuses every control character and every format character but the zero width joiner; the
noun of a piece is held to the rule of a name (`optional_line_of`), which refuses the joiner
too. The domain counts the characters in UTF-16 units (`length_of` of the kernel); the table
bounds them in code points and is the looser of the two, so a row written past the core between
the two bounds is kept and fails when it is read. The same ingredient may appear twice. An
ingredient is any article that is not packaging, an article resold as it is included; packaging
is refused with `article_is_packaging`, since it belongs to the channels. The rules of the
components live in the aggregate: adding, changing and removing answer a refusal as a value or
what is to be written. The position of a component is a stable key, never answered: a new
component takes the last position plus one, a removal writes and records nothing else, and the
order answered is the order of the positions. The commands are `list_recipes` (see "The list of
recipes"), `read_recipe` (the recipe as its page shows it, `RecipeOnItsPage`, every value
written by the core), `create_recipe`, `change_recipe` (a yield taken whole, with its noun),
`add_component`, `change_component`, `nudge_component_quantity`, `check_component_quantity` and
`remove_component` (`src/commands/recipes.rs` and `components.rs`); a component of another
recipe is `unknown_component`, a name already used `recipe_name_already_used` with the recipe
that has it, a value the core cannot read the refusal `invalid_input` on its field. Journaled:
object kind `recipe` (fields `name`, `yield`, `yieldNoun`) and `recipe-component` (fields
`recipeId`, `articleId`, `quantity`, `note`, `position`), as before the port, so the Activity
page reads an entry of either alike.

Writes of the recipes and their order. A write unit of SQLite takes the lock of writing as it
begins (`BEGIN IMMEDIATE`, `comptoir-sqlite`'s `SqliteWriteUnit`), so two units follow each other
whole and a unit reads what the unit before it committed. Every use case that writes a recipe or a
component first reads the recipe whole (`find_recipe_for_change`); adding or changing a
component then reads the article through the port `Ingredients<S>` of Recipes
(`find_article_kept_from_deletion`), which the app crate fulfils with Purchasing's stores of the
same unit (`IngredientsOfPurchasing`, `src/recipes.rs`), so Recipes never lists Purchasing. The
deletion of an article asks what uses it inside its own unit: `WhatUsesAnArticle`
(`src/purchasing.rs`) composes the offers, then each recipe once that has the article among its
components (`recipes_using_article`), in the order of their names; `read_article_uses` answers the
same outside any unit (`WhereAnArticleIsUsed`). So a component added while its article is deleted
either exists, and the deletion is refused with the recipe (`article_in_use`), or meets no article
and is answered `unknown_article`; the change of an article into packaging meets the component
and is refused with the recipe (`article_used_as_an_ingredient`), and an addition after it reads
an article that is packaging (`article_is_packaging`). The foreign keys of `recipe_component` have
no cascade and refuse what the core would have refused, whatever it checked before.
`tests/recipes_and_purchasing_on_sqlite.rs` runs both orders on two connections, the first unit
holding the lock until the second asks for it (`comptoir_sqlite::testing`), and fails when the
addition no longer keeps its article.

A context reads another through a port of its own, for a read too: Recipes describes no table of
Purchasing, and the foreign key of a component on its article lives in the migration alone. A
recipe is read with the name, the type and the unit of each ingredient through
`IngredientReading`, fulfilled outside any unit by `IngredientsReadFromPurchasing`, one call for
every identifier (`ingredients_of_components`), the nested recipes one call too
(`nested_recipes_of_components`). What two contexts share lives in the kernel from its second
use: `Name`, `optional_line_of` and `optional_note_line_of`, `said_in_use` and `said_used_by`
(how a refusal names what uses an object), and the journal's `Journaled` for the entries.

Nested recipes (CPT-07.2, CPT-07.17, CPT-07.30). A component is an ingredient or a nested
recipe, exactly one of the two: a closed union in the aggregate (`ComponentContent`), two
columns of `recipe_component` with a constraint that exactly one is set (`article_id` or
`nested_recipe_id`, each a foreign key without cascade) and another that a component never nests
its own recipe (`recipe_component_nests_another_recipe`). The quantity of a nested recipe is
above zero and of the dimension of that recipe's yield as it is when the component is added or
its quantity changed, in any unit of that dimension; another dimension is a refusal on
`quantity` that names the yield. So that this stays true, the yield of a recipe that other
recipes hold does not change dimension: `recipe_used_as_a_component`, naming them
(`recipes_holding_for_change`). Changing the note alone of a nested component does not judge its
quantity.

Cycles. Whether recipe B may be added to recipe A is a pure function of the domain, `nesting_of`
(`domain/nesting.rs`), given A, B and every nesting below B: refused when A is B or when B
contains A at any depth, with the shortest path, from A through B back to A, as the `path` of
`recipe_would_contain_itself`. The cases (`tests/nesting.rs` of the crate) and three properties
(`tests/nesting_properties.rs`, proptest) hold that no sequence of accepted additions makes a
cycle, that a refusal comes only when keeping the addition would make one, and that the path is
a real path; the walk is level by level, so the path is the shortest. The nestings below B are
read inside the unit (`nestings_below`), on SQLite one recursive query (`WITH RECURSIVE`), the
in-memory twin walking the same graph.

Writes of the nested recipes. Two additions that share no row could close a cycle between them
(A into B while B into A, or longer). The lock of writing makes them follow each other: the second
reads the nestings the first committed, then decides, so no lock of its own is needed. An
addition reads the recipe for change, then the nestings, then the nested recipe kept from
deletion (`find_nested_recipe_kept_from_deletion`); a change of the quantity of a nested
component reads that recipe (`nested_recipe_of_component_for_change`), whose yield no other unit
changes meanwhile. The order of the context is the recipe, then the article, or the nested recipe
of an addition.

Reading. A component is answered as a union told apart by `kind`: an ingredient with its
article's identifier, name and unit, a nested recipe with its identifier, name, yield and noun;
on its page (`RecipeOnItsPage`, CPT-23.9) an ingredient also carries the type of its article and
a nested recipe its category, which the line says and draws its badge by. `read_expanded_recipe`
answers each recipe once: the recipe read first, then every recipe it contains at any depth,
each once, in the order they are first met going down level by level (breadth first, through the
components of each in the order of their positions), a nested component holding only the
identifier of its recipe, found among the recipes answered. The answer is bounded by the number
of recipes below the one read, never by the number of paths (a chain where each recipe holds the
next twice answers each once), and Profitability computes the cost of each recipe once on it.
The port answers the set its recursive query gives (`find_recipe_and_every_recipe_below`), and
the use case walks it, so the order never depends on the adapter's. Where things are used:
`recipes_holding` (the recipes that hold a recipe, each once, in the order of their names)
answers `read_recipe_uses`, and `recipes_using_article` the recipes of `read_article_uses`, the
items of the refusals of a deletion. An ingredient component is answered with its `loss` (a
ratio or `null`), in the expanded read too. Journaled: an entry of `recipe-component` gains
`nestedRecipeId`; the other of the two is null.

Loss (CPT-07.3). The loss of an ingredient is the value object `Loss` (`domain/loss.rs`): an
exact percentage, at least 0 and below 100. The quantity bought is the quantity divided by one
minus the loss (`Loss::quantity_bought_for`, `Component::quantity_bought`), exact and in the unit
of the quantity; a nested recipe has no loss and no quantity bought, what a recipe loses being in
its yield. A loss of 0 is no loss: answered and journaled as none, as an empty note is no note, so
a screen has one state for "no loss". A loss is typed with the line (`add_component`) or changed
and removed (`change_component`); a loss out of its bounds or on a nested recipe is the refusal
on `loss`. The body of `add_component` is judged whole before the work: a loss given with a
recipe, then both an article and a recipe or neither (`invalid_input`), are refused before an
unknown recipe, an unknown article or the quantity. The table keeps it as two columns, both set or both null, below 100 compared on the
digits (a ratio of 40 digits is beyond the integers of SQLite), null for a nested recipe; SQLite
tests the CHECK constraints of a row in the order they are written, their names alphabetical, so
each refusal is told by its own. An entry of `recipe-component` gains the field `loss`.

Categories (CPT-07.4, CPT-07.15, CPT-07.20, CPT-07.22, CPT-07.28). The categories of recipes are
the aggregate `Category` of Recipes (`domain/category.rs`), in the table `category` (migration
`0010_create_category.sql`): a name (the kernel's `Name`, unique once folded), a colour and an
icon each from a set of the domain (`CategoryColour`, `CategoryIcon`), and a place in a total
order. Since CPT-25.8 the colours are eight hues of the palette, named by their hue
(`--hue-gold`, `--hue-amber`, `--hue-copper`, `--hue-rose`, `--hue-lavender`, `--hue-green`,
`--hue-blue`, `--hue-slate`), the domain's keys matching the badge's and checked by the table
too; the icon is a key of the catalogue of `packages/icons` or `layers`, the icon of the bases
outside it (`CategoryIcon::of`), checked by the application and no longer by the table, and the
interface draws a key it does not know as the layers. The places are dense from 1 (`CategoryOrder`,
`domain/category_order.rs`, holds their rules): a new category is placed last, and a move writes
every place that changes. SQLite checks a unique constraint at each row a statement writes, so a
move first lifts the categories it moves above every place, then sets each at its new place; the
lock of writing makes two moves, or two creations, follow each other; a rename, a colour or an
icon never writes the place. A move journals one entry per category whose place changed (field
`position`), nothing when it moves to its own place. A recipe has one category or none
(`recipe.category_id`, a foreign key without cascade); putting it in or out is a change of the
recipe (`change_recipe` with `categoryId` or `null`), which reads the category kept from
deletion: the order of the context becomes the recipe, then the article, the nested recipe or
the category. Journaled: object kind `category` (fields `name`, `colour`, `icon`, `position`);
the entry of a recipe gains `categoryId`. The commands are `list_categories` (in their order),
`create_category`, `change_category` and `move_category` (to a position, answering the new
order), and `list_recipes` reads the recipes by category (`list_recipes_by_category` of the
crate, the categories in their order, the recipes without one last); a category is answered
without its place, the order of the list being the order; an unknown category is
`unknown_category`, a name already used `category_name_already_used`.

Steps (CPT-07.8, CPT-07.18, CPT-07.20, CPT-07.22). The steps of a recipe belong to its aggregate
(`Step`, `domain/step.rs`), in the table `recipe_step` (migration
`0011_create_recipe_step.sql`), written in the unit of the recipe: a text (required, 1 to 2000
characters, line breaks kept: the kernel's `optional_text_of`, the rule of the note of a
supplier), and three optional times, the working time, the time of an appliance with the
appliance's name (both or neither; the refusal names the one missing), and the resting time. A
time is the kernel's `Duration`, whole minutes, typed from 1 to 43 200 (thirty days), its sums
unbounded. The appliance is an appliance of the venue or a free name (the rules of a name), as
CPT-11.5 describes below. The positions follow each other from 1: a new step comes last, a move
and a removal renumber the others, lifting the steps moved above every position first as the
categories do, and `Recipe::of` checks the positions again on every read. Journaled: object kind
`recipe-step` (fields `recipeId`, `text`, `workingTime`, `appliance`, `applianceId`,
`applianceTime`, `restingTime`, `position`) for an addition, a change and a removal; a move is one entry of the
recipe with the field `stepOrder`, the identifiers of the steps before and after; the steps a
removal shifts get no entry. A move to the step's own place and a change that changes nothing
write and record nothing. The totals are a pure function, `step_totals_of`
(`domain/step_totals.rs`): the working time, the time of each appliance (grouped by the folded
name, answered as first written, in the order first met) and the resting time. The commands are
`add_step`, `change_step`, `move_step` (answering the steps) and `remove_step`
(`src/commands/steps.rs`); a step of another recipe or of none is `unknown_step`; the read of a
recipe (`read_recipe_inner`) answers the steps in order, without their place, and their totals,
which the page's answer carries once CPT-07.9 writes them. Since CPT-11.3 the expanded read
carries the steps of each recipe too.

Duplicating and deleting a recipe (CPT-07.10, CPT-07.29). `duplicate_recipe` copies a recipe
under new identifiers: its category, its yield, its components (positions, notes, losses) and
its steps, named after the original by `name_of_a_copy` (`domain/name_of_a_copy.rs`), "
(copie)", then " (copie 2)" and so on, the first name no recipe has once folded; a name that
would pass 120 characters is shortened first, at whole characters as a person sees them. The
original is read for a change in the unit, so no other unit removes what it nests or changes
their yield meanwhile. The copy's entries are the recipe, then each component, then each step;
the command answers the copy as `read_recipe` does. `delete_recipe` reads the recipe for a
change and asks the recipes that hold it (`recipes_holding_for_change`) in the same unit:
holders give `recipe_in_use`, naming them; otherwise it removes the components, the steps from
the last, then the recipe, each with a deletion entry, the foreign keys having no cascade. An
addition of the recipe as a nested recipe in another unit is either committed first, and the
deletion refused, or meets no recipe.

Material cost (CPT-08.1, CPT-08.4). The Profitability context, the crate
`comptoir-profitability`, computes the material cost of recipes with one pure function of its
domain, `material_costs_of(recipes, articles)`, over inputs in its own words (`RecipeToCost`,
`ComponentToCost`, `ArticleToCost`, its own identifiers): an ingredient brings its quantity
bought as Recipes computes it (the loss is Recipes' rule, applied there), an article its unit
price from Purchasing or why it has none (`NoUnitPriceReason`), and its conversions. Each recipe
given is computed once (the expanded read of Recipes gives each recipe once), every nested line
holding the one `Arc<MaterialCost>` of its recipe, exact, never rounded. An ingredient's line is
its quantity bought converted to the unit of the price (through the article's conversion between
two dimensions) times the unit price; a nested recipe's line is the quantity used, converted to
the unit of that recipe's cost per unit, times it, and carries that recipe's cost. A line is
priced, or missing with its reason (no unit price, a quantity that does not convert); the total
adds the priced lines, so an incomplete recipe has an "at least" cost, reported with what is
missing and its path. The cost per unit is per the reference quantity of the yield (one
kilogram, one litre, one piece: `Unit::reference_quantity` of the kernel, which Purchasing's
unit price uses too). Inputs that Recipes and Purchasing never give (an article or a nested
recipe not given, recipes that hold one another, a nested quantity of another dimension than its
recipe's yield, a yield of zero) are a `CostFault` naming the recipe, never a refusal and never
a panic. The reference cases of the example data are computed line by line by
`tests/material_cost.rs` of the crate, on inputs made by the rules of `reference-cases.md`, and
through the composed contexts by `tests/costs_reference_cases.rs` of the app crate; properties
(`tests/material_cost_properties.rs`, proptest) hold that doubling every quantity doubles the
cost and that the total is linear in the prices.

Incomplete cost (CPT-08.2, CPT-08.5). A material cost carries `missing`: one `MissingItem` per
article and reason (`MissingItemReason`: `NoOffer`, `NoPrice`, `PackDoesNotConvert` and
`QuantityDoesNotConvert`, the last two with the dimensions `from` and `to`); a price reason
appears at most once per article. Each item comes with every distinct path of named recipes from
the recipe costed to the recipe holding the line, both included, in the order first met; empty
means complete, and there is no other flag that could disagree. The inputs of the computation
carry names; a nested line is always priced. The use cases of the crate, `read_recipe_cost` (or
`ReadRecipeCostOutcome::UnknownRecipe` as a value, the articles then not read) and
`list_recipe_costs`, read through the ports of Profitability, `RecipesToCost` and
`ArticlesToCost`, which the app crate implements in `src/profitability.rs` (`CostsPorts::of`
the ports of Purchasing and of Recipes) on the use cases of the two contexts, never their
stores: Recipes' expanded reads (`read_expanded_recipe`, one recipe and every recipe below it,
or `list_expanded_recipes`, every recipe) and Purchasing's
`list_articles_with_their_unit_prices` (names, conversions, the unit price of today at the
venue). The commands answer it: `read_recipe_cost` as the page of its recipe shows it
(`RecipeCostOnItsPage`, every value written by the core), `list_recipes_by_category` the cost
per unit of each recipe of the list, and the MCP tool `read_recipe` every amount as an exact
ratio beside its rounding (`read_recipe_cost_inner`); a missing price is a cost, never a
refusal, a recipe no recipe has the refusal `unknown_recipe`. Each read asks as many reads of
the stores whatever the number of recipes and articles, proven in memory by
`tests/costs_operations.rs`, each context counted apart. The reads of the two contexts are not
one transaction: a rename between them shows the later name.

Adding a component (CPT-07.11, CPT-07.23). The command `list_component_proposals` (the operation
`list_component_proposals_inner` of `src/commands/component_proposals.rs`, where Recipes,
Purchasing and Profitability meet in the app crate) proposes, from `SHORTEST_SEARCH` characters
at least once folded (as the searches of the lists fold, `folded_for_a_search` of the kernel),
the articles that are not packaging with their unit price of today, then the recipes
`recipes_nestable_in` allows (never the recipe nor one that holds it), each with its cost per
unit and whether it is complete, each kind in the French collation (`in_french_order`),
`PROPOSALS_PER_KIND` at most, each marked when already in the recipe; a search too long or too
short is the refusal `invalid_input` on `search`, an unknown recipe `unknown_recipe`. It asks
four reads whatever the number of articles and recipes (every recipe expanded, then, the recipe
known, every article with its unit price), counted in memory by `tests/component_proposals.rs`,
its cases on SQLite in `tests/component_proposals_on_sqlite.rs`. On the recipe page the field under
the components (`apps/web/src/recipes/component-adder.tsx`) is `ProposalField` of
`packages/ui`, the combobox with a list of the Authoring Practices on the layer of `packages/ui`
since CPT-23.14 (Base UI's Autocomplete until then): the list is rendered in place after the
field, the one popup of the layer not portaled, so that Tab reaches the chips next. The focus stays in the field while the
arrows walk the proposals, the one they are on scrolled into view; the down arrow opens a closed
list, Escape closes it and then empties the field; the chips of the kinds are inside what drops,
reached with Tab, and Escape there gives the focus back to the field; a polite region says how
many proposals there are and that the chips follow. What drops lies over the page. The proposals are asked once the typing rests (the screen's `REST_BEFORE_ASKING`, 250 ms, in `apps/web/src/listing/asked-listing.ts`), a late
answer dropped, and while those of the text now typed are awaited, Enter creates that text and
never chooses a proposal of an earlier one. The texts are the mockup's ("Créer l'article « X »",
the chips Tout, Mes recettes, Ingrédients); the proposals come ingredients first, then recipes,
each kind in the French collation, Claude's call where the mockup follows no order; an option
holds no "+" button, which the mockup draws, since an option of a list cannot hold a control; a name, Enter, a quantity, Enter adds the line last and gives
the field back empty; an unknown name creates the article in grams unless another unit is
chosen, then adds it, the two calls one after the other.

The category of a recipe (CPT-07.13, CPT-07.25). The chip of the category on the recipe page
opens a popover (`apps/web/src/recipes/`: `category-picker.tsx`, `category-row.tsx`,
`category-creation.tsx`, `category-writes.ts`, `use-category-picker.ts`) on the commands of the
categories and `change_recipe`, without a command of its own. Every write of a category (a
choice, a creation, a rename, a move) goes through `useInTurn` and is sent once the one before it
has ended; a keyboard move works out its place from the last order the core answered, and each
answer of `move_category` replaces the whole order. A creation is the category, the order read
again (`list_categories`), then the recipe's `categoryId`, in one turn, the category and the
recipe being two aggregates; a choice clicked while another is under way is dropped. The popover
opens on the recipe's choice (`initialFocus` of `Popover`), and the chip is named by
`ChipTrigger`'s `name`. A category is moved by its handle with the pointer or with the Up and
Down arrows, one place per press, the new place announced. `RecipeHeader` takes the categories,
in their order, with `onCategoriesChanged`. The colours and icons offered come from records keyed
by the generated types of the bindings (`CategoryColour`, `CategoryIcon`, in `category-shown.ts`),
so a set the core changes fails the type check. Until CPT-23.12, Escape inside a field of the
Base UI popover holding text was stopped by the screen, or the popover closed; the popover of the
layer leaves an Escape already taken (`defaultPrevented`).

The list of recipes (CPT-07.5, CPT-07.24). The home, `/`, is the screen of the area Recipes: one
command whatever the number of recipes, `list_recipes` (`list_shown_recipes_inner` of
`src/commands/recipe_list.rs`, where Recipes and Profitability meet), which takes the filter the
screen sends (the search, À compléter, a category) and answers the lines the core keeps, every
value written: one line per category in their order, "Sans catégorie" last, a category without a
recipe hidden, the tiles of a line in the French collation (`in_french_order` of the kernel), the
search folded as the kernel folds it (`folded_for_a_search`, `holds_the_search`). Since CPT-25.16
the screen draws them on Prune A: "À compléter" first, the incomplete recipes of every category,
then a section per line; each recipe a `RecipeCard` that links to its page (`/recettes/:id`) with
its icon, the batch with its noun, and the cost per unit ("/ pièce", "/ kg", "/ l"), an incomplete
one saying "incomplet" and at its foot "au moins" and what it misses. The categories and their
counts are sub-entries of Recettes in the sidebar, read with `read_sidebar` by the list once it
answered and given to the shell (`shell/sidebar-sub-entries.tsx`); a sub-entry keeps its group
through the address (`/?categorie=<id>`, `/?a-completer=`). A recipe is created in a `Sheet` by
its name and its yield (and the noun of a piece), in the category shown, opening its page. What the screens share lives
in `apps/web` from its second use: `listing/` (`useListing`, `ListingFailure`, `ListInvitation`),
`creation/` (`useCreation`, sent once, and its stylesheet). The category icons are exported by
`@comptoir/ui`; `recipes/category-shown.ts` maps a category's colour and icon keys to a
`BadgeColour` and an `Icon`. A test that lands on `/` answers the commands (`answerTheRecipes`,
`answerNoRecipe` of `testing/recipes-answered.ts`, which answer the sidebar too); a test that needs a screen of no area uses
the page introuvable.

The recipe page (CPT-07.6, CPT-07.25, CPT-23.9). `/recettes/:id` reads at load the recipe
(`read_recipe`, the type of each ingredient and the category of each nested recipe on its
lines), its cost (`read_recipe_cost`) and the categories (`list_categories`), three calls
whatever the number of lines; after a change it keeps what the core answered and reads only the
cost again, a cost read that arrives after a later one being dropped. A write sends what was
typed, and the core reads it and refuses it on its field. The name and every value of a line are
edited in place with `InlineField` (`packages/ui`): Enter or leaving commits once, Escape
reverts, a title is a text area so it wraps, a refusal is said beside the field in a polite live
region. The quantity of a line also changes by minus and plus (`nudge_component_quantity`: a step of
the size of the quantity, 1, 10 or 100 g or ml, 0,01 or 0,1 kg or l, one piece; with Option held,
the finest of its unit). The bin removes a line at once until CPT-07.12 brings the banner.
The cost beside reads the batch and the cost per unit ("au moins" both when incomplete), the bar
of each priced line's share (an SVG whose widths are attributes, so the page's policy accepts it,
named by each share as text, every share written by the core), and, when incomplete, each
missing article as a link to its page with its reason and the recipe it is in. The mode switch
comes with the technical sheet (CPT-07.7). A control of the gallery may be a `textarea`.

The list of articles (CPT-06.5, CPT-23.4). The screen is `/achats` (area Purchasing), the first
screen of the frame, on one command whatever the number of articles: `list_articles`
(`list_shown_articles_inner` of `src/commands/articles.rs`) takes the filter the screen sends (the
search as typed, a type or `null`) and answers `ShownArticles`, every value written: the articles
without a unit price first with their reason, then each group in the French collation
(`in_french_order` of the kernel), the search folded as the kernel folds it, the counts with their
plurals. The filter by type is a select as the mockup draws it; the creation of an article is in a
panel of the screen, opening its page (`/achats/articles/:id`, see "The page of an article"). A tab
shows with the screen of its panel, as an entry of the navigation does (see "The suppliers
screen"). What the interface still formats itself is one module,
`apps/web/src/formatting/shown-numbers.ts`: an amount rounded half away from zero to the cent from
its exact ratio, a quantity to three decimals, a day as "12 nov. 2026"; a screen never rounds
elsewhere. A unit price under one cent is written with the decimals that show its first two
significant digits, rounded half away from zero ("0,003 € / pièce" for a lot of 1000 at 3 €,
"0,0045 €"), so that it never reads as nothing; every other amount keeps the cent. The stage's
option `withoutScreensOfAreas` drops every screen that has an area, fixtures and real ones.

The suppliers screen (CPT-06.6). Achats has two screens, each a path and a sub-entry of the
sidebar with its count (CPT-25.20, `purchasing-in-the-sidebar.ts`): Articles (`ArticlesScreen`),
one element at `/achats` and at `/achats/articles/:id`, whose address selects the row of the
article and opens it in the inspector, the first article selected at `/achats`; and Fournisseurs
(`SuppliersScreen`) at `/achats/fournisseurs`, its head (title, count) the screen's, the list
reporting its count through `onSummary`. A change in the inspector that the row of the article
shows reads the list again. `list_suppliers`
(`list_shown_suppliers_inner`) answers the suppliers in the French collation, each with its note
and the number of its offers written (`offersShown`), in two reads whatever the number of
suppliers (the suppliers, then `offer_count_of_each_supplier`, a count grouped by supplier). The
selected one (`aria-current`, the first on opening, the new one after a creation) has its panel
beside the list, where its name and its note are edited in place (`InlineField`; `isMultiline` for
the note: Enter writes a line, Ctrl or Cmd with Enter or leaving the field commits). A deletion
goes through a confirmation; `supplier_in_use` gives each offer (`offerId`, `articleId`,
`articleName`, its pack as said and as shown, `packSize`, `packName`), so the screen names it as
its article's line says it and links to the article. A link listed on its own needs a target of
24 px (axe `target-size`), unlike a link inside a sentence.

The page of an article (CPT-06.7, CPT-06.19, CPT-23.5). `/achats/articles/:id` reads the article
(`read_article`) and its offers (`list_offers_of_article`), two calls; each offer comes with its
current price and the unit price it gives the article, the preferred offer's being the article's,
and with its difference from the preferred one (`way`, `percent`), every value written by the core,
so the page computes no business rule. A choice of the preferred offer, a conversion, an addition
or a deletion reads the offers again. The name is edited with `InlineField`, the type and the unit
from their chips (the unit opening the conversions the core says the article can hold,
`conversions`), an offer is added by its supplier, its pack and the pack's name, and the deletions
of an offer and of the article go through a confirmation dialog, a refusal naming what uses them.
How a change is sent and its refusal read is one function, `apps/web/src/api/sent.ts`, used by the
pages that edit. The screens' bin icon is `Trash2Icon`. A test opens the page with
`Screen.ArticleOffers` and `answerTheArticle`. A refusal names an offer as its line says it, from
the offers the page holds by the identifier of the use, and a recipe by its name; what changed (a
choice, an addition, a deletion, the conversions saved) is said by one status region of the page;
a read of the offers that answers after one asked later is dropped. The core stays the judge of
what is typed: its `invalid_input` on a field is said on that field.

The prices of an article (CPT-06.8). `list_purchase_prices_of_offer` also answers `today` at the
station: a screen takes a default date from it, never from the clock of the window. The page of an
article has a panel of the prices of its preferred offer, read in one call and read again after
each change, the offers read again only when the current price moved, its changes sent one after
the other, a removal confirmed and the focus sent to the panel's heading. The curve is SVG with its
geometry in attributes (the policy forbids inline styles), its points placed by the `drawn*`
numbers the core answers: its points are buttons (`TriggerLook.Point`, past, current or waiting)
in a `foreignObject` over a second SVG of lines and labels hidden from assistive technology, and a
visually hidden figcaption lists every price as its text alternative. Points are at least 46 units
apart, the drawing widening and scrolling sideways when they do not fit; the current price is
marked on its own point and a waiting price is an open mark on a dashed step. `FieldType.Date` is
the native date input. A component test that clicks a button by its name scopes it to its dialog
or region once a page holds more than one form.

## Interface

`apps/web` is the interface, built by `pnpm build:web` (Vite, output `apps/web/dist`, ignored
by git), which the desktop application bundles (`frontendDist` of `src-tauri/tauri.conf.json`).
Every text of the interface is in `apps/web/src/texts/catalog.ts`, in French, read with `useTranslation`; a key absent
from the catalog fails the type check, also with a default text, and a text written
between the tags of a component fails the lint (Biome's `noJsxLiterals`, on
`apps/web/src`). A text in an attribute or as a string in braces is refused by no tool:
the rule's option that covers them also refuses the keys given to `t` and every other
attribute, so the review looks for it. The `<title>` of `index.html` is the one text
meant to be outside the catalog.

Components (CPT-05.3). The shared components live in `packages/ui`, written after the
Authoring Practices since CPT-23.11 to CPT-23.14 (on the unstyled primitives of `@base-ui/react`
until then, which is gone), one folder per component (the component and its
stylesheet), exported by the package's entry and styled by plain CSS that reads the
tokens, with no inline style: the policy of the window and the one the tests serve refuse them. A
component takes its texts as properties or children and knows nothing of the catalog;
its variants and tones are closed lists, and so are its properties: a Button takes its
variant, its size, `isSquare`, `type`, `disabled`, `busy`, `onClick`, `name`, `value`, `form`,
its children, the `aria-*` and `data-*` attributes and a ref, and nothing else reaches
its element (no class, no style, no `render`). A link that looks like a button is not
built: the first screen that needs one asks for a variant here. A button centres what it holds, also
when it is wider than its content (Q-906). A busy button (`busy`, the text that says what is under
way) shows a spinner in its middle in the colour of its text, what it
holds keeping its place unseen so that its width does not change; the text given is its name,
with `aria-busy`, and it says it is disabled (`aria-disabled`) and keeps the focus, so that it is
not pressed twice; for a person who asks for less motion the spinner turns once in three seconds
(Q-909). A button that says it is disabled (`aria-disabled`), as the arrow of a carousel at its end, looks
disabled and keeps the focus, its owner making its press do nothing (CPT-43 of the acceptance of
0.3.0-rc.3). The `Pager` says where it stands, politely when it moves, beside two such
arrows: at the end of a title line before its framed arrows (`PagerKind.Carousel`, the channels of
a recipe) or centred between its plain arrows, said in words when its figures are short
(`PagerKind.Pages`, the pages of an invoice). A Field and a Select take what
a form needs (`required`, announced and not shown; `optional`, the word a screen gives, which
the label shows after its text between parentheses in its own case, as "Note (facultatif)", a
field being never both (Q-904); a ref to the input
or to the button of the select, for a screen that brings the focus to its first refused
field), and their error sits in a region that is always there and announces it politely
when it appears, without saying the same error twice. A Field also takes what follows its label
on its line outside its name (`labelAfter`, the mark of a value a reading by AI proposed), so that
a screen never lays out a label of its own beside a field whose label is hidden: every field keeps
the one gap of its label (CPT-19 of the acceptance of 0.3.0-rc.2). A Select with no option is
disabled. The border of a field, of a select and of a secondary button (`--line-strong`) stands out
at 3 to 1 from the white of its surface and from the background of the page (Q-905), which a
component test holds. Each component is shown in each of its states
by a view of the gallery (`packages/ui/gallery`, a page of that package alone, never
shipped, served by `pnpm gallery`), named `<component>-<state>`; a state that needs an
interaction is produced by the test driving the browser, never by a class of its own.
Until CPT-23.14, Base UI applied its styles through the CSSOM and the one `<style>` element its
Select would write was turned off (`CSPProvider disableStyleElements`); the components of the
layer place their popups through the CSSOM of the element alone, which the policy allows, and
write no `<style>` element. The constraints measured then on a select rendered in place (its
list confined by an ancestor that clips and is a containing block, its `z-index` counted in its
local stacking context) went with CPT-23.13, which portals the list into the `OverlayLayer`; the
view `select-open-in-scrolling-area` stays.

Shared components of the screens (CPT-05.4). Since CPT-25.2 every icon, of the interface and of
the catalogue, is drawn by `Icon` of `packages/icons` (`@comptoir/icons`, a package of its own),
on a grid of 24 points at a stroke of 1.75 in the colour of its text; `packages/ui` names each
interface icon once in `src/icons.tsx` (`iconOf`, `iconOfKey` for a key kept as a text), and a
screen takes them from the entry of `@comptoir/ui`. The package's data (`catalogue.json`, which
the crate `comptoir-icons` reads for its lexicon, `icons.ts` and `motions.css`) is written by
`pnpm icons:write` from the reference of Prune A (`docs/design/prune-a/build/icons-package.mjs`),
never by hand, and `pnpm check:icons`, part of `pnpm check`, fails with the file that differs. An
icon the package lacks joins `build/icons.mjs` and `icons.json` first. `lucide-react` left the
workspace with CPT-25.2 (Lucide's paths stay, under `LICENSE-lucide`): Biome's
`noRestrictedImports` refuses `lucide-react` and every path under it everywhere, the override of
the component tests repeating it, since an override's options replace those of the top level; a
component that takes an icon takes the type `Icon`. A colour
given to a component (the badge of a category or a type) is one of a closed list of token
names, mapped in CSS through a data attribute, so no colour is ever an inline style. The
filter chips and the two-way switch are radio groups (the arrows choose, the group is one
Tab stop); the tabs activate on focus, so the focused tab is the chosen one, and a hidden
panel is unmounted: a screen that keeps the state of a panel holds it itself. Tabs and the
switch share `segmented.css`; a radio of Base UI was followed by its hidden input until
CPT-23.11, hence a rule on the last radio that uses `:last-of-type`. The menu, the popover and the dialog of
confirmation render in a portal whose container is `OverlayLayer`, which a screen places
inside its `main` (the select too since CPT-23.13; the list of the field that proposes is
rendered in place, CPT-23.14). What opens over the page
(the sheet's cover and viewport, the positioner of a menu, a popover or the list of a
select) takes the z-index of the token `--layer-overlay` and no other; a screen that stacks
something of its own (a sticky header, proposals under a field) gives it a z-index below
that token, never one of its own above it; their frame and entries are `popup.css`, shared with the
select. A dialog of confirmation is a `Sheet` (CPT-25.5); a destructive one puts the focus on
its cancel. The undo banner keeps no time (P-17): it stays until its action or its close
button is pressed (its undo is the only way back, WCAG 2.2.1). It tells its owner `acted` or
`dismissed` once, and whether the focus was inside it (`hadFocus`); its owner places it and,
told `hadFocus`, moves the focus to an element of its own, since the banner's content leaves
with its closing. A component that must keep no time is tested by driving the page's time
with Playwright's `page.clock`: install it before opening the view, pause it well ahead after
the load, then `runFor`. The test of a gallery view is titled
after the ticket that brought its component. Tokens added: `--tint` and `--shade` (what a
colour of the palette is mixed with), `--focus-ring-on-side`
(a focus ring on the navigation's colour), `--layer-overlay` (the z-index of what opens
over the page).

Component tests are the files `*.component.test.ts` of `packages/ui`, run by Playwright
against the built gallery, served under the policy of the page. A test opens a view with
`openView()` of `src/harness/testing/gallery.ts` and in no other way: it checks the
accessibility of the page (the rules of the journeys, none disabled) and what the policy
refused before the test gets the view, and again after an interaction; a view declares whether
it shows no control (`holdsNoControl`, which the first test holds to what the view shows).
A view no test
opens fails a full run whose tests all passed (a run is full when nothing follows
`playwright test` on its command line). The reporter and the accessibility check are shared with the
journeys in `packages/browser-testing`.

The screenshot comparison is blocking on the components only. The reference of each view
is a file of the repository, `packages/ui/references/<component>-<state>-light.png`,
compared exactly: the same size and every channel of every pixel. Playwright's
`toHaveScreenshot` runs first, for its two stable captures and the images of a failure,
but it never counts a pixel it takes for anti-aliasing, so the test decodes both images
and compares their pixels itself; an update rewrites a reference on the same rule. One view
alone is allowed a few pixels, `icon-grid-searched`, up to 48 (`PIXELS_TOLERATED` in
`packages/ui/src/harness/testing/reference.ts`): Chromium smooths the left corners of its field
and of its highlighted tile in one of two ways from one run to the next, and no change of the
view settled it (decided by Bram, 2026-12-04, decisions.md). A view
draws no text in a box that scrolls what it holds over a background of its own: the
browser draws such a box apart from the page, and there the pixels beside a letter
depend on whether its font arrived before the first drawing, as measured (two pixels of
`select-open-in-scrolling-area`, whose scrolling box is since a bare rectangle in a
frame that does not scroll). The gallery loads the faces its stylesheets declare before
it draws anything, so no view is first drawn in a fallback font. Anything else a view
would have drawn apart from the page
(a transform, `will-change`, an opacity under one, a fixed or sticky box, a list longer
than its height) is first compared with its fonts held back until after the first
drawing. Two machines do not draw
the same pixels, so `pnpm check:component` runs the component tests in one container
everywhere, the official Playwright image at the version of `@playwright/test`, pinned
by digest in `scripts/check-component.sh`, always as `linux/amd64`. The container mounts
no folder: it receives the sources as an archive, runs as the caller's user without
network while the tests run, and what it leaves is copied out of it; its dependencies
live in a cache volume `comptoir-component-cache-<key>` keyed by the lockfile.
`pnpm component:update` rewrites the references that differ, in the same container, and
is the only way to write one; a changed reference is looked at beside the mockup and
committed with the change that caused it. `pnpm component:native` runs the same tests on
the developer's machine without the comparison, for a fast loop. A change of the image
or of the version of Playwright is followed by `pnpm component:update`. The job
`component` of CI runs `pnpm check:component` on every pull request and every push to
`main`, keeps the images of each difference and Playwright's report 14 days as the artifact
`component-<part>` when it fails, and removes its container in a step that always runs. Since
2026-12-19 it runs as four parallel jobs, `component-part` (decisions.md, "The component tests
in parallel jobs"): the tests of the components whole, and those of the screens in three shards
of Playwright's `--shard`, chosen by `COMPTOIR_COMPONENT_PART` and `COMPTOIR_COMPONENT_SHARD`;
the job `component`, the required check, passes when every part passed and gathers the
screenshots of the shards into `component-screenshots`. Each part prints how long each phase
took and its slowest tests (`node_modules/.comptoir/component-timings.txt`, written by
`@comptoir/browser-testing/durations-reporter`), which a check that passes prints nowhere else.

The paths of the application are French words declared once (`apps/web/src/routes/paths.ts`),
routed by `react-router` (`useRoutes` in `apps/web/src/app.tsx`); a path the application does not
know shows the page introuvable in the frame.

How a screen is tested. A component test of a screen
(`apps/web/src/**/*.component.test.ts`) renders the application at the screen's path on
the stage (`apps/web/src/testing/stage/`, a page built apart and never shipped), under the
policy of the page (`packages/browser-testing`), with `window.__TAURI_INTERNALS__` defined before
the page's own scripts as Tauri defines it, whose `invoke` hands each call to the test.
`openScreen()` is the only way to open a screen and `keepScreen()` the only way to keep one: both
run the accessibility check and the policy check, and a call the test did not answer fails it. A
test that holds back the call the application starts with opens its screen with
`showsNothingYet`, which awaits and checks nothing, and checks it with `checkScreen()` once the
call is released. The test answers a command with `answerCommand`, `answerCommandOnceReleased`, `failCommand` or `failToReachCommand`
(`command-answers.ts`), each given the command by its name in the bindings, its arguments (`[]`
for none) and its answer or its refusal, typed from `apps/web/src/api/bindings.ts`, or nothing
more for `failToReachCommand`, whose call is refused in the page as Tauri refuses one, a call not
answered for the client, without failing the test: a renamed command, other arguments or another
shape fail the type check (`command-answers.test-d.ts`), as does an answer to a union of names.
What a screen sends is proven by the arguments its answer was given, counted by what the answer
returns, never by reading a body. `commandsCalledBy(page)` gives the commands the page called, by
their name in the core, in the order it called them: a test reads it to prove that a command was not
sent, or the order of calls that must not cross, never what one sends. `callsHandedBackTo(page,
command)` counts the calls of one command the page has had handed back since it last loaded, and the
`handedBack()` of an answer held by `answerCommandOnceReleased` waits for that answer alone: a test
uses them only to know that the page has read an answer whose effect it then shows to be absent,
never in place of what the screen shows. Only a call with those arguments is answered, compared by their
structure once through JSON as the IPC carries them, the last answer given winning; the name
and the arguments the window sends are those the function of the bindings writes, run once in
the test's process against a stand-in that keeps the call. A command the test did not answer
is refused in the page as Tauri refuses one (a call not answered, for the client) and fails
the test, naming the command of the core and its arguments. But `enable_menu_items`, by which a screen tells
the shell which items of the menu bar apply: the stage answers it to every screen, having no menu
bar (`answerEveryCall`), and a test that reads what a screen told answers the call it expects after
it (CPT-25.27). An item of a native menu is chosen in a test as the shell tells the window, by
`chooseInTheMenu` of `src/testing/menu-chosen.ts`. What is not held: a test that exposes a function of its own to the page or defines
the global itself in an init script, each a line a review sees. The screens are compared
with no reference, which stays for the components: the two kinds are told apart by their
package (`packages/ui` compared, `apps/web` not). `pnpm check:component` runs both in the
container, `pnpm component:native` both on the machine, `pnpm component:update` the
components alone. The screenshots, `<screen>-<state>-<theme>-<width>.png` in light and in
dark (since CPT-25.26, each checked by axe in its appearance) at 1280, the
window's default width, the window Réglages at its own 600 by 520 (CPT-25.28, its screen in
`stage.ts` giving its size) and the window of the notes of an update at 540 by 262 (CPT-25.29) (a Mac application has no phone layout since CPT-25.1, decisions.md,
"The redesign on Prune A, lot 12", P-12), in `apps/web/component-screenshots/` (ignored), are the evidence of a ticket: CI keeps
those of the container as the artifact `component-screenshots` on every run, and fails
the job when the check passed and the folder holds no file. The stage's own checks are
held by tests on fixture screens that the stage alone shows, at paths the application
has no route for (`stage/fixtures.tsx`): a planted accessibility violation and a planted
policy violation that `openScreen` refuses by name, a file `keepScreen` wrote read back at
its two widths, and a call left unanswered after the last check, which fails its test at
the end (a test marked as failing, which the reporter says in one line if it passes). What the two
harnesses share (the policy served, the recording of its violations, the page built and
served, the fonts awaited, the screenshots helper, the reporter) lives in
`packages/browser-testing`.

The journeys and the desktop runtime (CPT-05.10). The journeys open the page the journeys'
shell serves, which runs as in the desktop window, and a journey opens its path with
`applicationAddress()` alone. Each journey starts in a fresh browser context, on the one data
folder of the run, new at each run, unless it takes a station of its own (see "Tests").

The frame of the application (CPT-05.1). Every screen is a line of
`APPLICATION_SCREENS` (`apps/web/src/routes/screens.tsx`), its path and its area, and renders
inside `Shell` unless its line says it is bare (`isBare`), a bare screen rendering its own single
`main` and no `nav` (the stage's fixture `/fixture/sans-cadre`) and keeping the page's padding
through `#root > main`. The shell wraps a screen in `Content`, unless its line says it is split
(`isSplit`, CPT-25.17): a split screen lays out its own `Split`, `Content` and `Inspector`. The frame holds a link to skip to the content, the `nav` with the name of
the product and its entries, then the one `main` (`#contenu`), whose `OverlayLayer` holds the
screen; a framed screen renders no `main` of its own. The entries, their order (Recettes,
Achats, Activité), icons and paths are declared once in `apps/web/src/shell/navigation.ts`; an
entry shows once a screen of its area is in the table, so a screen ticket adds its line and
nothing in the navigation. The current entry is the area of the matched screen, marked
`aria-current="page"`. The stage adds one fixture screen per area (`AREA_FIXTURES`, at
`/fixture/<area>`, never shipped). Anything a screen fixes stays under `--layer-overlay`.

The Activité screen (CPT-09.3). `/activite` is `ActivityScreen` (`apps/web/src/activity/`) on
`list_changes` and `list_actors`: "Qui", a segmented control of the actors, and "Chercher"
(since CPT-16.4), a stale read of an earlier actor or search dropped, more changes loaded by a
button that gives back the page's `next` as `after` (the focus moved to the first new change, the
count announced). A change's sentence is chosen in the catalog by the key
`said` the core answers (`said-change.ts`, see "Since CPT-23.10"), and a new journaled kind adds
its naming in `journal_to_read.rs` and its texts under `activity`. Tests build changes with
`apps/web/src/testing/journal-change-builder.ts`.

## Code

TypeScript strict with noUncheckedIndexedAccess; no any, no cast except `as const`, no
non-null assertion; a closed list is an `as const` object with its derived type, never free strings (Node
runs the TypeScript files as they are, and refuses `enum`); `import type`; functions
of about 30 lines and two indentation levels, early return; an object parameter beyond
two parameters; no nested ternary; no magic value; search before creating, factor at the
second occurrence; few comments, in English, only for an invisible constraint; files in
kebab-case. Biome for formatting and lint.

## Tests

A test exists only when it protects behaviour that can durably break, at the lowest
level that proves it (docs/rules/testing.md).

- Domain: unit tests, no IO. Use cases: in-memory adapters. Adapters: one contract
  suite run on the fake and the real one. End to end: only across a process boundary.
- UI: Playwright journeys on the main paths only, those whose breaking a person would
  notice; a detail that matters is a component or unit test.
- Builders per aggregate, valid by default and changed by one call; dedicated typed
  matchers. The clock, randomness and ids are given to the code.
- Not tested: the project's own configuration (checked once by hand), malformed input
  the project writes itself, a behaviour proven again at a higher level.
- A test is seen failing once with its behaviour broken before it is trusted.
- A test that picks one among several (the first, the latest, the preferred, the one that
  fits) arranges them so that picking the first, the last or any other would fail.
- Property tests use `proptest`, in the `tests/*_properties.rs` of a crate, run by
  `pnpm check:rust`.
- A context's contract suites run on its in-memory adapter and on SQLite, each case on a
  migrated database of its own (`TestDatabase` of `comptoir-sqlite`, feature `test-support`, in
  a temporary folder removed after it).
- Journeys are `apps/web/e2e/*.e2e.test.ts`, run only by `pnpm check:e2e` (Playwright,
  Chromium's headless shell), on the Rust core. The setup
  (`apps/web/e2e/testing/global-setup.ts`) builds `comptoir-journeys` with its feature alone
  and the web application for the journeys (`build:journeys`), creates a data folder
  `comptoir-journeys-<pid of the run>-*` in the system's temporary folder, starts the shell on it
  (a free port of the loopback, which the shell picks and writes) and removes both at the end,
  also on a failure and when the run is ended by SIGINT, SIGTERM or SIGHUP. The shell never
  outlives the run: its input is a pipe the run holds, and it stops when that pipe closes, so
  also when the run is killed (SIGKILL); the folder of a killed run, or of a run ended by
  SIGINT before Playwright holds the stop of the setup, is removed by the next run, which removes
  every such folder whose run no longer runs, and leaves one it may not remove or whose pid it
  may not signal. Each build runs in a process group of its own, which the setup ends on
  SIGTERM and SIGHUP and when the run exits, so a run ended during the builds leaves no cargo
  and no Vite running. The page runs as in the desktop
  window. The setup also builds `load-example-data` beside the shell (CPT-08.3) and leaves
  the paths of the shell, the loader and the web application in the `COMPTOIR_E2E_*` variables
  of the run. A journey that reads the example data takes `test` and `expect` of
  `apps/web/e2e/testing/example-data.ts`, whose fixture `exampleStation` starts a shell of the
  journey's own on a data folder of its own in the system's temporary folder, the loader run on
  it before the shell starts and the clock started on the set's today with `--day`, and stops it
  and removes the folder when the journey ends; the other journeys keep the empty station of
  the setup. Since CPT-16.14 the setup also builds the development build of `comptoir-mcp`,
  with the shell's feature so that it shares the shell's build of the app crate, and a journey of
  the assistant takes the fixture `assistant`: that binary started on its station's data folder
  (`COMPTOIR_DATA_FOLDER`, `COMPTOIR_MCP_DAY` on the station's day, its home the folder too) as the
  client "Assistant exemple", spoken to in JSON-RPC a line at a time on its standard input and
  output without a client library (`apps/web/e2e/testing/connector.ts`), its session closed
  before the station stops. `apps/web/e2e/testing/global-setup.test.ts` proves the setup on the
  real binary in `pnpm check`, which therefore builds it. In CI the unit tests and the journeys
  run in one part of the job `check`, `check-tests`, which sets up the Rust and builds that binary
  once for both (decisions.md, "The checks in parallel jobs"). A journey opens pages with
  `applicationAddress()` and keeps each screen through `checkAndKeepScreen()` of `apps/web/e2e/testing/screen.ts`, the only way to
  take a screenshot: at the width 1280 it runs axe (WCAG 2.0, 2.1 and 2.2 at A
  and AA, plus best practices, no rule disabled), then writes
  `<screen>-<state>-<theme>-<width>.png` under `apps/web/e2e/screenshots/`. A broken
  rule fails the journey with the rule, its help text and each element, and leaves no
  screenshot. A fixture page is given to the browser by the journey, never served by
  the product. `only` is refused.
- Decided in lot 5 (Q-501 to Q-511): the cost computation has readable reference cases
  computed by hand plus property tests; adapters run against a real database, SQLite since
  2026-12-02; journeys on the main paths, a recipe and its cost, a price change, an assistant
  write and its undo (the sign-in journey went with CPT-05.10); screenshots on every interface
  ticket, a blocking comparison on components only; the connector is driven by a test MCP
  client; accessibility is checked on every screen; one fictional example data set is shared by
  mockups, journeys and development.

## Definition of done

A ticket is done when its acceptance criteria hold, its named tests exist and were seen
failing once, `pnpm check` and the journeys pass, screenshots are attached for an
interface ticket, the words are those of the glossary, and the docs it touches are up to
date (Q-511, changed on 2026-12-02: Comptoir is a desktop application and nothing is
deployed from a merge). CI blocks on `pnpm check` and the journeys on
every pull request, with no coverage threshold (Q-506). A ticket reaches `main` as a pull
request, merged as one squashed commit once its local checks and the jobs of CI (`check`,
`component`, `desktop`, required by the ruleset of `main`) pass.

## Proportion

Comptoir is a desktop application: the data of the business lives on the station, in
SQLite, saved by an export the person makes and read by an assistant only through the local
MCP server. So the threat model is that of a
desktop application (Q-507, changed on 2026-12-02): the application is signed and
notarized, it is updated by signed updates only, and it opens no port, the assistant
reaching it through the local MCP server delivered with it. The dependency audit stays in
CI. The minimum of an exposed service (authentication, limited attempts, HTTPS, security
headers, sessions that expire) is left to the synchronisation server, the only part meant
to be reachable from the network, when it comes. No penetration test. What goes: a test of
configuration, a test proving the same thing twice, code nobody calls. What stays: a port
with one adapter, an architecture rule, versions and changelogs.

## Toolchain

Latest stable majors, pinned exactly, release notes read. One `pnpm check` (typecheck,
lint, unit, architecture) that prints nothing when green, otherwise the file, the line
and the message; the full output in a file. `pnpm check:component` for the component tests,
which run in a container, check accessibility on every render and compare the screenshots of
the gallery with their references (CPT-05.3; it needs Docker, not the browser),
`pnpm check:e2e` for the journeys, `pnpm check:desktop` for the build with Tauri. CI runs them
on every pull request and every push to `main`, on GitHub's hosted runners (since 2026-12-03,
when the repository became public). Nothing builds or publishes a Docker image.

State after CPT-01.1: `pnpm check` runs the format check, the lint, the type check and
the unit tests over the root project and every package of `apps/` and `packages/`. A
failing run ends with one line of pnpm's own (`ELIFECYCLE`), which no script can trim.
Since CPT-01.2 it also runs the architecture check (`pnpm check:architecture`), which
reads `.paddock/architecture.yaml` (contexts, layers, shared packages, test packages,
paths) over the TypeScript and JavaScript files of `apps/` and `packages/`. Layers
import inward only. A context and a shared package are entered through the entries their
`package.json` declares in `exports`, never by another path or a relative one; the
entry `./testing`, and any entry under it, is test code, which only test code imports, and any other declared
entry is public like the main one (CPT-04.1). A file of a context imports no entry of
its own context. The source folder of a context holds nothing outside its layers but
`index.ts` and `testing/`. A domain layer imports only its own files and the shared
packages. Test code (`*.test.ts`, `*.test.tsx`, any `testing` folder) may import every
layer of its context, the test packages and the public entry of other contexts;
production code never imports test code, nor a test package, nor a package its own
`package.json` lists in `devDependencies` alone (CPT-06.1: this is what holds "no
run-time dependency" for the kernel); a file directly in the folder of its package,
beside its source folders, is the configuration of a tool and may import them. An import
the check cannot follow is refused.
A declaration the check cannot hold, or a TypeScript process silent for 30 seconds,
fails the command in one line. From CPT-02.2 to CPT-05.9 `pnpm check:contract` ran the
contract suites of the TypeScript against a PostgreSQL in Docker; it went with them.
Since CPT-03.1 `pnpm check:e2e` builds the web application and runs the journeys; it
needs the browser, installed by `pnpm e2e:browser`, and the Rust of `rust-toolchain.toml`. It
prints through its own reporter: nothing when green, otherwise the file, the line, the title and
the message. CI runs it after `pnpm check` and keeps the screenshots 14 days as the artifact `screenshots` of the run, also when a
journey fails. Since CPT-03.2 `pnpm check` also runs
`pnpm check:tokens`: `packages/ui/src/tokens.css` is the only stylesheet that holds a
literal colour, font family or radius, and every other one under `apps/` and
`packages/` reads its tokens (a face declared by `@font-face` is the one exemption; a
`style` attribute is read by no tool). A stylesheet is a `.css` file: the check refuses
one written for a preprocessor (`.pcss`, `.scss`, `.less` and the like), which it would
not read. Since CPT-25.1 `tokens.css` is written by `pnpm tokens:write` from the tokens of
Prune A (`docs/design/prune-a/system/project/tokens.json`, which `build/tokens.mjs` writes), the
application's own tokens kept at its end, and `pnpm check:tokens` fails when the file differs from
what they write or when a `var(--x)` reads a property no stylesheet declares. The interface is set
in the system font and the titles and figures in Bricolage Grotesque, the one face served; DM Sans
left with CPT-25.1. The fonts are files of the application, never fetched from elsewhere. A mockup is published as one file, so it carries a copy of the tokens
between two markers, written by `pnpm mockups:tokens`, and the check fails when the copy
differs from the file, when there is not exactly one, in a `<style>`, and when the mockup
declares a token outside it. The other commands arrive with the tickets that name them.

Since CPT-19.1 the Rust core is a Cargo workspace whose root is the app crate `comptoir`
at `src-tauri/` (library `comptoir_lib`, one `Cargo.lock`, one `target/`), its members under
`src-tauri/crates/`, the kernel `comptoir-kernel` the first. The Rust is pinned in
`rust-toolchain.toml` (1.100.1, rustfmt and clippy, profile minimal), which rustup installs on
its first use; `mise.toml` names the same version beside Node's. Edition 2024; the workspace
declares no lints of its own, as Ranch's: clippy's default set, every warning an error. Shared
versions are pinned exactly in `[workspace.dependencies]`. `pnpm check` ends with
`pnpm check:rust` (`scripts/check-rust.sh`: `cargo fmt --check`, then `cargo clippy --workspace
--all-targets --locked --no-default-features -- -D warnings`, then a binary built without
Tauri on its own, with the features it builds with, `comptoir-journeys` with
`journeys` and `comptoir-mcp` with none, then the tests of the workspace without the default
features, `scripts/rust-tests.sh --no-default-features` (below), stopping at the first that
fails), whose output
`scripts/quiet.sh` reduces to the file, the line and the message (the difference of rustfmt, the
message and the place of a compiler diagnostic without its excerpt, the test, the place and the
message of a panic), each path from the root, dropping cargo's progress and summaries.
`src-tauri/tests/dependency_rules.rs` reads the manifest of every member, in every dependency
table, and fails naming the manifest and the entry when a member lists `tauri`, `tauri-*`,
`specta`, `specta-*`, `tauri-specta` or `schemars` (only the app crate does), or, when it is not
an adapter named in the test, a crate of I/O (`sqlx`, `libsqlite3-sys`, `rusqlite`, `tokio`,
`async-std`, `smol`, `reqwest`, `hyper`, `rmcp`). It also fails when a context lists a store (the
crate of an adapter) or another context, which only the app crate composes: every member is a
context but the kernel, the journal and the adapters, named in the test, so a context added later
is held to the rule. Since CPT-05.8 a test crate (`TEST_CRATES`: the example data) is held to the
rule of the contexts for what it lists, and may itself be listed only in a table of
`dev-dependencies`, or by the app crate as an optional dependency that no feature of the release
(`default`, followed through every feature it turns on) turns on; the scan reads the app crate's
own manifest for that rule. CI's job `check` runs as three parallel parts (decisions.md, "The
checks in parallel jobs"): `check-web`, `check-tests` (the unit tests and the journeys) and
`check-rust`, gathered by the job `check`, the required status check. The two that build Rust
set up the toolchain `rust-toolchain.toml` names, build without debug information or
incremental build (`CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`), and keep the cargo
registry and `src-tauri/target/` in the cache of GitHub Actions under a key of each job's own
(`Swatinem/rust-cache`), as Ranch does; a run whose lockfile already has its cache saves
none. The tests of the workspace run through `scripts/rust-tests.sh`: under cargo-nextest when
it is installed, each test a process of its own and the test binaries in parallel, then
`cargo test --doc` for the doctests, which nextest does not run; under `cargo test` otherwise,
so that a developer's machine needs nothing more; either way it opens the databases of the tests
without the flush of the drive's cache (`COMPTOIR_TESTS_WITHOUT_DRIVE_CACHE_FLUSH`, see
`comptoir-sqlite` below). CI installs nextest's official binary, its
version and SHA-256 pinned in `scripts/install-nextest.sh`; `src-tauri/.config/nextest.toml`
makes it print only what fails, which `scripts/quiet.sh` reduces as it does cargo's output.

Since CPT-19.2 the kernel computes with `Ratio` (`ratio.rs`), a newtype over `BigRational`
of `num-rational` 0.4 kept private, in lowest terms with a positive denominator, compared
only through `compare() -> Sign`; `Amount` (`amount.rs`) is a ratio of euros rounded only when
shown, half a cent away from zero; `RatioWireForm` (`wire_form.rs`) writes a ratio as two
texts and reads back 40 digits at most. A text is read as the TypeScript reads it: up to 40
UTF-16 units, trimmed with the characters of JavaScript's `trim`, digits grouped by three
with a space, a no-break space or a narrow no-break space, a point before exactly three
digits refused as ambiguous. Refusals carry the TypeScript's messages, character for
character, as `Refusal<O> { outcome, message }`; the one difference is a cut of 40 units
that would split a character, which Rust leaves out instead of keeping half of it. No
figure of the kernel goes through a floating-point type, and a test reads the sources to
hold it.

Since CPT-19.3 the kernel holds the quantities (`quantity.rs`): a `Quantity` is an exact ratio
of a `Unit` among gram, kilogram, millilitre, litre and piece, in three `Dimension`s; two units
of one dimension convert exactly, a sum is counted in the smaller unit, and a `Conversion`
links two dimensions in both directions, refused between two quantities of one dimension or
with one not above zero. A `UnitPrice` (`unit_price.rs`) is an amount for the reference
quantity of a unit (1 kg, 1 l, 1 piece); the price of a quantity in another dimension is
refused, naming the conversion it needs, unless that conversion is given.
`QuantityWireForm` writes a quantity as the wire form of its ratio and the name of its unit,
read back with the unit checked first and matched exactly.

Since CPT-19.4 the kernel also holds `CalendarDay` (a day of 0001 to 9999 with no time and no
zone, on chrono's `NaiveDate`), `Duration` (whole minutes, above zero and at most 30 days when
typed, a sum unbounded), `Name` (one line of 1 to 120 characters, trimmed, its runs of spaces
made one, composed in NFC, equal and hashed on its folded form, so two names the same once
folded are one), the lines and texts a person types (`one_line.rs`: control and format
characters refused but the zero width joiner), the search and the order of French
(`names_in_french.rs`, ICU4X's collator for `fr`, the one `Intl.Collator("fr")` gives) and the
refusals that name an object (`said.rs`). Every refusal is a `Refusal<O>` with an enum outcome,
every comparison a `compare() -> Sign`, and `Sign` converts to and from `std::cmp::Ordering`
for `sort_by`. Lengths count UTF-16 units and trimming takes the characters of JavaScript's
`trim`, as the interface does. A text that is not well formed (a lone surrogate) cannot reach
the kernel: a Rust string cannot hold one, and the shell's decoding refuses it.

Since CPT-19.5 the crate `comptoir-sqlite` opens or creates `comptoir.db` in the folder it is
given, in WAL with foreign keys on, `synchronous` at FULL and `fullfsync` and
`checkpoint_fullfsync` on (on macOS `fsync` alone leaves the drive's cache unflushed:
`Durability::Full`; the tests alone open it without that flush, below), the
database, its journal and its copies readable by their owner alone (0600, as Ranch). It refuses
with a message, before it writes anything, a database whose migrations are newer than its own;
when a migration it knows is missing from those applied (sqlx applies one numbered below the
newest applied as well), it first copies the database with `VACUUM INTO` to
`comptoir.db.bak-schema-<n>.partial`, then renames it, keeping a copy of that schema already
there. The migrations of `src-tauri/crates/sqlite/migrations/` are embedded by `migrate!` and
read with runtime `sqlx::query()` only. `pnpm check:migrations <base>`
(`scripts/check-migrations-unchanged.sh`, from Ranch) fails when a migration a `v*` tag contains
is changed, removed or renamed, and when a new one is not numbered above the newest at the fork;
CI runs it on a pull request against its base branch, and on a push to `main` against the commit
before it. The contract tests take a
migrated database of their own from `TestDatabase` (feature `test-support`), in a temporary
folder removed after them. `Database::open` and `Database::open_current` take the durability of
the process, `Durability::of_this_process()`: `Durability::Full` in a release build, whatever its
environment, and in a debug build too unless `COMPTOIR_TESTS_WITHOUT_DRIVE_CACHE_FLUSH` holds
`1`, which `scripts/rust-tests.sh` alone sets. Then the database opens with
`Durability::WithoutDriveCacheFlush`, a variant a release build does not have: the same WAL files
on disk, foreign keys and `synchronous` at FULL, with `fullfsync` and `checkpoint_fullfsync` off,
so the thousands of commits of the tests no longer each wait on the flush of the drive's cache on
macOS (decisions.md, "The tests without the flush of the drive's cache"). The tests of the
settings open with `Database::open_durably` and `Database::open_current_durably` and
`Durability::Full`, so they assert the application's syncs whatever the environment. The copy of
an export keeps `fullfsync` in every build: one commit per export.

Since CPT-19.6 every write goes with its entries in the change journal, in one unit. The crate
`comptoir-journal` (pure) holds the `Actor` (the person at the station, an assistant with the
name it declared, the system named after what acted; no account), the `StationId`, the
`ChangeEntry` of one change of one object (created, changed or deleted, its fields with their
values before and after, values nested 32 deep at most) and the port `WriteUnit`: `run(actor,
work)` runs the work with the unit's stores and its `Entries` inside one transaction, the work
reads and writes through those stores and records each change with `Entries::record`, and ends
with `Outcome::Commit(value)` or `Outcome::Undo(value)`, a refusal of the domain that keeps
nothing and is not an error. The clock is read once per unit, at its first entry, after the
lock is taken. A unit that changed rows without recording an entry keeps nothing and fails
(`WriteFailure::Unrecorded`); one that changed nothing gives its value. The SQLite adapter
begins with `BEGIN IMMEDIATE`, so two processes on one file (the application and the MCP
server) take turns, and the work holds the write lock while it runs: nothing slow and no wait
inside it, no write outside its stores, no unit inside a unit. Each context's stores are
implemented for `SqliteStores` in the SQLite crate (the orphan rule). Use cases generic over
the port cannot require its future to be `Send` on stable Rust; the concrete unit of the app
crate is. The table `change_entry` (STRICT) numbers entries in their order of recording,
stores the time as RFC 3339 with nine digits and the identifiers as lower-case text, and
refuses by trigger an update, a deletion, an emptying and a replacement. The table `station`
holds the identifier of the station, made at the first opening as a UUID v7 by the app crate's
generator (`Uuid::now_v7`) and kept after, until an import into an empty station replaces it by the file's (CPT-21.2). The contract of the port runs on the SQLite adapter
and on the in-memory one of the tests (`comptoir_journal::testing::contract`).

Since CPT-18.1 the app crate is a Tauri 2 application behind its default feature `desktop`
(Tauri and its plugins optional, as Ranch: `pnpm check:rust` builds the workspace without the
feature and so without WebKit, `pnpm check:desktop` with it), with the binary `comptoir`. At
start it opens the database in its data folder before any window exists: the window, created
from `tauri.conf.json` with `create: false`, is made only once the database is open and shown
when its page has loaded; a refusal (a newer schema, a folder it cannot write) says why in a
native dialog of the dialog plugin, naming the folder, then quits, both behind ports
(`RefusalDialog`, `Exit`) that the tests of `src-tauri/tests/startup.rs` replace. The data
folder is the application's (`~/Library/Application Support/com.bramvanosta.comptoir`) in a
release build; a debug build takes `com.bramvanosta.comptoir.dev` beside it, or the absolute
folder `COMPTOIR_DATA_FOLDER` names, so a development run never opens or migrates the real
data, and no test or automated run may launch the application. A second launch brings the
first window to the front (single-instance plugin, whose socket depends only on the
identifier). The main window opens at 1280 by 800 and is at least 1180 by 720 (CPT-25.6, P-11).
Since CPT-25.28 and CPT-25.29 the shell builds two more windows of `tauri.conf.json`, on routes
of the same interface, one of each at most, brought to the front when open and not resizable:
Réglages (`settings`, 600 by 520) and the notes of an update (`update`, 540 by 262). Each window
has a capability of its own, which grants only the commands it calls (the list is below, with how
an operation is added). The window's capabilities grant only the application's own commands (CPT-18.3), and its content
security policy allows only the application's own files and its IPC. The interface knows it
ran in the desktop shell by `__TAURI_INTERNALS__` until CPT-05.9 left it one runtime, the
desktop's.

Since CPT-06.9 the contexts are ported one crate each, `comptoir-purchasing` the first: a
private `domain` module whose types the crate re-exports, pure (the kernel and `uuid`, no
store, no shell, no other context), its builders of examples in a `testing` module behind the
feature `test-support`, which only the crate's own tests and the crates that test with it turn
on. An object has its own identifier type (`ArticleId`, `SupplierId`, a newtype over `Uuid`), so
two identifiers held side by side cannot be swapped. A refusal is the kernel's `Refusal<O>`
whose outcome carries the field it names (`InvalidWeight { field: WeightField }`), so the two
cannot disagree. A change names only what it changes, a field that may be removed as
`Option<Option<_>>` (`Some(None)` removes it), and an object is equal to another when every field
is, its name compared as written. The TypeScript's cases are its tests, one Rust test each, an
`it.each` table one test looping over its rows; the evidence of the ticket maps each case to its
test.

Since CPT-07.14 Recipes is the second context crate, `comptoir-recipes`, with `RecipeId`,
`ComponentId` and its own `ArticleId`: a context restates the identifier of an object of another
context rather than listing that context, and the app crate converts one into the other where it
composes the two. An outcome that names one field answers it through a `field()` method, an
exhaustive match that cannot disagree with it; only an outcome that covers several fields
carries its field. `tests/dependency_rules.rs` holds every member other than the kernel, the
journal and the adapters to the rule of the contexts, so a context added later cannot escape
it. A text is segmented with `icu_segmenter`, of the same ICU4X family as the collator and the
normalizer, and the kernel's `length_of` is the one count of UTF-16 units.

Since CPT-18.3 the interface reaches the core through commands, the first `about`. The wire
types live in `src-tauri/src/contract/` (with `specta` and `serde`, outside the feature
`desktop`), every failure crossing as one `ErrorDto`, tagged by its `kind` and carrying the
`data` of that kind (CPT-06.16), whose message is a fixed sentence of the interface, never what
the database or the system said, which goes to the standard error alone. An operation is added
in six steps: its wire types in `contract/`, the data of each refusal in its context's module and
only the enum in `error.rs`; its `*_inner` function in `commands/<context>.rs`, outside the
feature, taking the context's composed ports and never an actor of its own, answering the wire
types itself, beside its `#[tauri::command] #[specta::specta]` wrapper behind `desktop`, which
only calls it with the ports of its state; its command in `collect_commands!` of
`specta_builder()`; its name in `COMMANDS` of `build.rs` and its `allow-<name>` (underscores
become hyphens, as tauri-build names it) in the capability of the window that calls it,
`capabilities/default.json` for the main window, `capabilities/settings.json` for the window
Réglages, which grants only the commands of its panes (CPT-25.28), `capabilities/update.json` for
the window of the notes of an update (CPT-25.29); its route in `routes!` of
`src/journeys/dispatch.rs`, with the arguments as the command names them; `pnpm bindings`, then
the regenerated `apps/web/src/api/bindings.ts` and `src-tauri/permissions/autogenerated/`
committed, and, once a screen uses it, its call in `desktopApi` of
`apps/web/src/api/desktop-client.ts`, its kinds in `KINDS_OF_THE_CORE`, and, for a screen that
says why it was refused, the call read through `answerOrError`. The app
manifest of `build.rs` makes Tauri refuse any command of the application the capabilities do
not allow; `pnpm check:desktop` fails when the bindings, the window's permissions or the
generated permission files are not what the commands give. In the interface every failure is
one `CoreFailure`, whose `error` is the member of `ErrorDto` the core answered, told apart by its
`kind` with the `data` of that kind, or, for a call the core did not answer (refused by Tauri, a
kind the core does not answer, a command that threw, or no core at all), `notAnswered` with a
fixed message. A screen reads a refusal through `answerOrError(call)`, which answers
`{ data }` or `{ error }` and rejects again for a call not answered, the shape `sent` and
`useCreation` take: an error answered is said as the refusal of its kind, a call not answered as
the core not reached.
`specta` and `tauri-specta` are release candidates pinned exactly: every release of
`tauri-specta` for Tauri 2 is one, and none is stable yet.

Since CPT-06.10 each method of an object answers its own outcome enum, holding only the
refusals it can give (`choose` answers `OfferChoiceOutcome`, `remove` answers
`ArticleOffersOutcome`), so a use case maps no refusal that cannot come. An answer that is not a
refusal yet may lack a value is a `Result` all the same, its error the reason (`unit_price_of`
answers `Result<ArticlePriced, NoUnitPriceReason>`, the reason carrying the dimensions of the
conversion it misses). A TypeScript test that checks an object is the same (`toBe`) checks in
Rust that it is equal, a value having no identity.

Since CPT-07.15 an outcome whose refusals name a field or none answers `field()` with an
`Option` (`CategoryMovingOutcome::NotInTheOrder` names none), still one exhaustive match. A whole
number that arrives from the interface is checked without overflow (`checked_sub`, `try_from`),
so a malformed one is refused and never panics a development build. The nesting walk is level by
level, so the path of a refusal is the shortest and, on a tie, the TypeScript's.

Since CPT-06.11 a context's use cases live in its module `application`, in this shape, which
every later use case copies. A reading port (`ArticleReading`) is read outside any unit with
`&self`, declares no write, and is implemented on the write unit; a store port
(`ArticleRepository`) is implemented by the unit's `Stores` with `&mut self`. Every method is
named after its object (`find_article_for_change`, `add_article`, `list_suppliers`), so one stores
type, `SqliteStores` as the in-memory `InMemoryPurchasing`, implements the ports of every object
without a name clashing. What another context may add to an answer is a port beside the stores,
generic over them (`ArticleUses<S>`, its methods taking `stores: &mut S`), so that the app crate
implements it on a type of its own for `SqliteStores` and composes Purchasing and Recipes there
(the orphan rule forbids it to implement a context's trait for the store crate's type). A use case
takes one ports struct (`ChangeArticlePorts { articles, writes, uses }`) and its request, the
actor in the request, never written in the crate; it answers
`Result<Result<T, Refusal<Outcome>>, WriteFailure<E>>`, the outer error the unit failing, the
inner the refusal, an outcome enum of its own carrying the data it names. Its work is a named
async function (`change_with_its_entry(stores, entries, ..) -> Result<Outcome<T>, E>`) that the
closure given to `run` only calls; a refusal answers `Outcome::Undo`, a change that changes
nothing commits nothing and records no entry. An entry is built by the journal's
`Journaled { object_kind, name_of, value_of }` (`comptoir-journal`), with the TypeScript's object
kinds and field names and the wire form of a quantity of `journaled_quantity`, so the Activity
page reads an entry of either alike; the words of a closed list come from its domain enum
(`ArticleType::word`). Texts are ordered as the TypeScript orders them, by UTF-16 code unit
(`compare_texts` of the kernel). A context may list the journal.

Since CPT-06.12 a fault of the code met inside a unit (a store that answers it replaced or
removed nothing that the work had just read, an object kept without what it names) is never a
refusal: the store port of the object makes it an error of the stores through a method named
after the object (`OfferRepository::offer_fault(OfferFault) -> Self::Error`), the work returns
it, and the unit fails with `WriteFailure::Failed`, keeping nothing. It is not a `From` bound on
the unit's error, which the SQLite adapter could not implement for `sqlx::Error`. A use case answers
only what it wrote: a read the caller wants after the write (the offers after a choice) is a use
case of its own, which the operation calls next. A refusal is mapped from the domain's outcome by
an exhaustive `match`, so a refusal added to the domain fails to compile until it is answered.
Since CPT-18.2 `src-tauri/tauri.conf.json` is the one place of the product name
(`productName`), the name of the main binary (`mainBinaryName`) and the bundle identifier
(`identifier`). Everything else reads them: `build.rs` gives the app crate `PRODUCT_NAME`, the
window takes its title from the package, and the interface imports the name through
`apps/web/src/product-name.ts`, whose Vite plugin fills `%PRODUCT_NAME%` in the pages' titles and
ships only the name. `packages/tooling/src/application-identity/application-identity.test.ts`
fails naming the file and the line when a workflow, a script, a source of the app crate, its
`build.rs` or a page or source of the interface outside its tests writes the name, the identifier
(also in its socket form), the bundle or the binary itself, or when a platform configuration
restates them. To rename the product, change `productName` (and `mainBinaryName` if wanted); to
change the icon, replace the sources of `src-tauri/icons/source/` (the icon on the macOS grid of
concept 4, the tile without margin, the tiles drawn on the 32 px and 16 px grids) and run
`pnpm icons` (macOS, `iconutil`), which regenerates every icon the same way each time. The
identifier names the folder of the data: it is final once Bram installs the first release, and
changing it after that leaves the venue's data in the old folder.

Since CPT-07.16 Recipes has its use cases in the same shape, with `InMemoryRecipes`. What
Purchasing gives to Recipes is a port of Recipes the app crate fulfils (`Ingredients<S>` inside a
unit, `IngredientReading` outside), so Recipes never lists Purchasing. A read that gathers
objects of several kinds reads each kind in one call for all its identifiers
(`ingredients_of_components(&[ArticleId])`, `nested_recipes_of_components`), so the app crate can
read them in one snapshot; a port answers every identifier once and fails when one has no
object. A read that cannot miss inside a unit answers the value, not an `Option`, its adapter
failing when the store is corrupted. A ratio in an entry is written by the journal's
`journaled_ratio`, the value of `journaled_quantity` too.

Since CPT-07.17 a read that walks a graph (the expanded read of a recipe) asks its port once
for every node it needs, in no order, and the use case walks them, level by level, each node
once, so the order of the answer never depends on the adapter's; the in-memory adapter answers
in an order that is neither the walk's nor its reverse, so a test fails when the walk is
skipped. The adapter answers the set its recursive query gives and composes nothing of another
context: the ingredients of an expanded read come from `IngredientReading`, asked by the use
case. A check that must see the writes of another unit (a nesting that would make a cycle) reads
inside the unit, its ports struct carrying no reading port, and SQLite's write lock orders two
units.

Since CPT-06.13 the kernel has a third port, `StationTime` (`at_the_station(instant)` answers the
day and the time at the venue, `today()` the day), tested with `FixedStationTime` of its module
`testing` (feature `test-support`). A use case that needs today takes
`station_time: &dyn StationTime` in its ports struct and reads `today()` once, before its unit,
passing the day down; no use case takes a day from `Clock` or from the machine. Only the app
crate turns chrono's `now` on, in its own manifest; since CPT-12.5 its adapter is `VenueTime`, in
the zone of the venue (see "Since CPT-12.5").
`src-tauri/tests/dependency_rules.rs` fails, naming the place, on a manifest under `crates/` or
`[workspace.dependencies]` that turns chrono's `clock` or `now` on, and on a source under
`crates/` whose code, comments and literals blanked, names `Local`, `Local::today`, `Utc::now`,
`Utc::today`, `SystemTime::now`, `UNIX_EPOCH.elapsed` or `Instant::now`. A test that depends on
the time zone runs in a child process of the test binary with `TZ` set, and also fails in a
second zone, so it never passes because of the machine's own zone. A purchase price is written
under the lock of its article, as its offer is; the deletion of an offer removes its prices,
the latest first, each with its entry, before the offer's.

Since CPT-12.5 the venue is an object of `comptoir-profitability` (its name, optional, its time
zone, subject to VAT or not), journaled as `venue`, kept on SQLite in a table of one row
(`only_row = 1`), and its time zone gives today at the venue. The kernel's `TimeZone` is an IANA
name the tz database knows, read case-insensitively and kept as the database writes it
(`europe/paris` is `Europe/Paris`); an offset, an abbreviation or a POSIX rule is refused.
`at(instant)` gives the day and the time there. The tz database is jiff's, bundled in the binary
(`tzdb-bundle-always`) and without `std`, so the kernel names no clock and no file of the
machine; `tests/dependency_rules.rs` holds jiff to the kernel alone, without its default features
nor those that read the clock or the system's zone, `iana-time-zone` out of every member, and
`Timestamp::now`, `Zoned::now` and `TimeZone::system` out of the sources under `crates/`. The
station has no configuration, so the core makes the venue (`src/venue.rs`): at each opening of a
database that has none (`startup::opened_with_its_station`, the application and the journeys'
shell alike) and after an import that left none (an export of M1), in the zone of the system
(`system_time_zone`: `TZ` when it names a zone the database knows, else the zone the system is
set to, read by `iana-time-zone`, else UTC), subject to VAT and without a name, its entry's actor
the system `opening` or `import`. A database that has a venue keeps it whatever the system's zone.
The venue and the entries the system made of it are not data: a station that holds nothing else
is empty to an import (`held_counts`), which replaces them with the file's, or makes them again
when the file holds none. `VenueTime`, the one adapter of `StationTime`, reads the zone of the
venue when it is made and again at each `read_again`, which `Purchasing::ports` and
`Journal::ports` await before every operation, so that the application, the journeys' shell and
the MCP server, each with its own connections, read the zone the venue has now without a restart;
a read that fails keeps the zone read last, and a database without a venue is read in the
system's zone. `StationTime::read_again` is a provided method that does nothing, so the stand-ins
of the tests need no change. The use cases of the venue have no command until CPT-12.8.

Since CPT-12.1 the fixed charges are objects of `comptoir-profitability`: a charge (`FixedCharge`)
holds a name, of one line, which belongs to one charge whatever its accents and the case of its
letters (`folded_name`, folded as a search folds it), and its dated amounts, one per day and one at
least, each an amount excluding tax of zero or more per month or per year (`ChargePeriod`), listed
from the latest. A charge counts on a day for its amount of that day or before, a yearly amount
for a twelfth of it, exact (`per_month_on`); `total_per_month_on` sums the charges on a day, a
charge whose first amount comes later counting for nothing. A charge that stops is given an amount
of zero from the day it stops; removing an amount, or deleting a charge with its amounts, is for
what was typed by mistake, and the only amount of a charge is never removed (`without_amount`).
Correcting an amount changes its amount and its period, its date kept. The use cases
(`application/fixed_charges.rs`) create a charge with its first amount, rename it, add, correct and
remove an amount, delete a charge, each in one unit that reads the charge for a change first
(`FixedChargeRepository`), and read the charges (`FixedChargeReading`) with their total on the day
asked or today at the venue. Each refusal is a `FixedChargeOutcome` with its field. Journaled:
object kind `fixed-charge`, field `name`; `fixed-charge-amount`, fields `chargeId`, `date`,
`amount` (the exact wire form of a ratio) and `period` (`month`, `year`). Their contract suite
(`fixed_charges_contract!`) runs in memory and on SQLite (see "Since CPT-12.7"); their commands
are CPT-12.8.

Since CPT-12.2 the settings of the work of the venue are dated values of `comptoir-profitability`,
each with its history (`History`): the target hourly rate (`TargetHourlyRate`), an amount of an
hour above zero, and the production hours (`ProductionHours`), hours per week above zero and 168
at most, exact, with the weeks worked per year, from 1 to 52, which give the hours of a month,
hours per week times weeks divided by twelve, exact (`hours_of_a_month`). A dated value
(`Dated`) has its identifier, the day it applies from and its value; a history holds one per day,
from the latest, and may be empty. The value on a day is the latest dated that day or before, or
the setting missing that day (`MissingWorkSetting`, naming the setting); `held_values` gives each
value with its first day and its last, the day before the next. A value is set from a day, the
days before keeping theirs; corrected, its date kept; or removed, the days it held taking the
value before it or none. The use cases (`application/work_settings.rs`) set, correct and remove
a value of each setting, each in one unit that reads the history for a change first
(`WorkSettingRepository`), and read each setting with its history on the day asked or today at
the venue (`WorkSettingReading`). Each refusal is a `WorkSettingOutcome` with its field. Both
settings share one body of each use case, through a private trait over the port per setting.
Journaled: object kind `target-hourly-rate`, fields `date` and `amount`; `production-hours`,
fields `date`, `hoursPerWeek` (the exact wire form of a ratio) and `weeksPerYear` (a whole
number). Their contract suite (`work_settings_contract!`) runs in memory and on SQLite (see
"Since CPT-12.7"); their commands are CPT-12.8.

Since CPT-11.2 the appliances of the venue are objects of `comptoir-profitability`
(`domain/appliance.rs`): an appliance (`Appliance`) holds a name of one line, which belongs to one
appliance whatever its accents and the case of its letters (`folded_name`), its rated power in kW
above zero and its utilisation in percent above 0 and 100 at most, 100 when none is given, both
exact ratios; `share_of_its_power` gives the utilisation as a share. The use cases
(`application/appliances.rs`) create an appliance, rename it and change its power and its
utilisation (`change_appliance`, a field not given keeping its value), each in one unit that reads
the appliance for a change first (`ApplianceRepository`), and read the appliances in the order of
their names (`ApplianceReading`). Since CPT-16.20 `delete_appliance` deletes an appliance no step
uses, in one unit and one entry holding every field; one a step uses is refused as
`appliance_in_use`, naming the recipes whose steps use it, which a port beside the stores gives
(`RecipesUsingAnAppliance`, below). Each refusal is an `ApplianceOutcome` with its field. Journaled: object kind `appliance`, fields `name`, `power` and
`utilisation`, the two numbers in the exact wire form of a ratio. The price of the kWh
(`domain/kwh_price.rs`, `KwhPrice`) is a third dated setting of the venue (`WorkSetting::KwhPrice`),
an amount excluding tax above zero with its history (`History<KwhPrice>`), the price of a day the
latest dated that day or before, or missing (`MissingWorkSetting`); its use cases
(`application/kwh_price.rs`) share the body of those of the settings of the work through their
private traits, behind ports of their own (`KwhPriceRepository`, `KwhPriceReading`). Journaled:
object kind `kwh-price`, fields `date` and `amount`. Their contract suites
(`appliances_contract!`, `kwh_prices_contract!`) run in memory; their SQLite adapters, operations
and commands are CPT-11.8.

Since CPT-12.3 the hourly cost of the workshop is a value of `comptoir-profitability`
(`WorkshopHourlyCost`), computed and never stored: on a day, the fixed charges per month of that
day (`total_per_month_on`) divided by the production hours of the month of that day
(`hours_of_a_month`), exact, with both parts kept beside the cost per hour
(`workshop_hourly_cost_on`). Production hours missing that day give the setting missing
(`MissingWorkSetting`); no fixed charge gives zero per hour. Its use case
(`application/workshop_hourly_cost.rs`, `read_workshop_hourly_cost`) reads the charges
(`FixedChargeReading`) and the production hours (`WorkSettingReading`), whose errors are of one
type, on the day asked or today at the venue. Nothing is written, so nothing is journaled; its
command is CPT-12.8.

Since CPT-12.7 the fixed charges and the settings of the work are kept on SQLite
(`src/fixed_charges.rs`, `src/work_settings.rs` of `comptoir-sqlite`). A charge is a row of
`fixed_charge` (migration `0021_create_fixed_charge.sql`), its name and its `folded_name`, folded
as a search folds it and unique (`fixed_charge_folded_name_unique`), and its amounts rows of
`fixed_charge_amount`, each with its charge, its date as the text `YYYY-MM-DD`, its amount as two
`TEXT` columns and its period (`month`, `year`), one per charge and day
(`fixed_charge_amount_one_per_charge_and_date`); the foreign key on the charge has no cascade, so
`remove_fixed_charge` deletes the amounts, then the charge, in the unit whose entries journal each
amount before the charge. A charge is read with its amounts through the domain, so a charge kept
without an amount is a corrupted row whose read fails naming it; the list reads the charges and the
amounts in two statements of one transaction. The target hourly rate and the production hours are
rows of `target_hourly_rate` and `production_hours` (migration
`0022_create_target_hourly_rate_and_production_hours.sql`), one per date (a unique constraint on
`date`), the rate and the hours per week as two `TEXT` columns above zero, the weeks a whole number
from 1 to 52; a setting is read whole as its history, the value of a day chosen by the domain from
the day given, never the date of the database. A name taken and a date that has a value are
answered by the unique constraint as values (`ON CONFLICT ... DO NOTHING`, a rename guarded by the
name being free), so no constraint fails in front of a caller; two units on two connections follow
each other under `BEGIN IMMEDIATE`, the second reading what the first kept and refused on its
field. The reads are implemented on `SqliteWriteUnit` and on `SqliteReadUnit`. The four tables
are data: they travel in an export and an import as every table of the migrations does, and an
export of M1, which has none of them, imports with no charge, no rate and no production hours.
The app crate composes these adapters with the commands of CPT-12.8.

Since CPT-12.8 the venue and its settings have their operations and commands in the app crate
(`src/commands/venue.rs`, `work_settings.rs`, `fixed_charges.rs`; wire types in
`src/contract/venue.rs`), composed at the application's root by `VenueSettings` (`src/venue.rs`)
on one `SqliteWriteUnit` whose actor is the person at the station, and generic over the unit
(`VenueSettingsUnit`), so that their tests run in memory on `InMemoryVenueSettings` and on SQLite.
Each write answers what the screen shows next, read again after it: the venue, the work settings
with the hourly cost of the workshop, or the list of the charges with its total and the same cost;
`check_fixed_charge_amount` writes nothing. A day is typed in French (`typed_date`), an amount may
end with its euro sign (`typed_euros`), and each refusal crosses on its field. The answers write
their days with `said_day` and `said_day_beside` ("1er nov. 2026", "du 1er sept. au 31 oct.") and
an amount in a sentence with `shown_amount_in_a_sentence` ("1 035 € par mois"), from the kernel's
`shown.rs`. The zones are `TimeZone::of_every_place`, each said by `time_zone_shown`. The journal
names a charge by its name, an amount by its charge (`namesShown.charge`) and a dated value by its
day, and says each of the five kinds by its own sentences; a system actor carries `nameShown`, its
name in French (`system_shown` in `src/journal.rs`).

Since CPT-11.8 the appliances and the price of the kWh are kept on SQLite (`src/appliances.rs`,
`src/kwh_prices.rs` of `comptoir-sqlite`). An appliance is a row of `appliance` (migration
`0023_create_appliance.sql`), its name and its `folded_name`, unique (`appliance_folded_name_unique`)
as a fixed charge's, its power in kW and its utilisation in percent each as two `TEXT` columns above
zero; a utilisation above 100 % is held by the domain on each read, as a corrupted row. The price
of the kWh is a row of `kwh_price` (migration `0024_create_kwh_price.sql`) per date, kept and read as
the target hourly rate is. Their contract suites run on both adapters
(`tests/appliances_and_kwh_prices.rs` of `comptoir-sqlite`,
`tests/appliances_and_kwh_prices_in_memory.rs` of `comptoir-profitability`). `VenueSettings` and
`InMemoryVenueSettings` compose them with the venue's other settings, so their operations
(`src/commands/appliances.rs`, `kwh_price.rs`; wire types in `src/contract/appliances.rs`) run on one
unit: `list_appliances`, `create_appliance`, `rename_appliance` and `change_appliance` answer the
appliance written or the list (`ShownAppliance`, `6 kW`, `60 %` beside the values its fields hold),
`read_kwh_price` and the set, correction and removal of a price the price of today at the venue
with its history (`ShownKwhPrice`), written as the bill gives it (`shown_amount_of_a_bill`, `0,2516
€`). A power and a utilisation are typed with or without their unit (`typed_number_in`), a day in
French. Their refusals cross on their field, `appliance_name_already_used` and `unknown_appliance`
the two new kinds. Activité names an appliance by its name and a price by its day, and says
`appliance` and `kwh-price` by their own sentences.

Since CPT-11.5 the appliance of a step is either an appliance of the venue, held by its identifier,
or a name without an appliance (`ApplianceOfAStep`, `domain/step.rs`). Recipes reads the
appliances through ports of its own (`application/appliance_ports.rs`), as it reads the articles:
`Appliances<S>` inside a write unit, which finds an appliance by its identifier or by a name folded
as a search folds it, and `ApplianceReading` outside any unit, which answers the current names of
the appliances a recipe's steps hold. A step written with a name the port matches uses that
appliance; an identifier the port does not know is refused (`UnknownAppliance`, on `appliance`).
The addition of a step and the creation of a recipe from a photo's draft share one path
(`add_step_in_a_unit`). `link_steps_to_appliance` links every step of one name to an appliance,
one `recipe-step` entry per step; `list_names_without_an_appliance` and
`count_recipes_using_appliances` read the names without an appliance with their steps and the
number of recipes using each appliance. The read of a recipe carries the appliances of its steps,
so that its steps, its totals and its sheet say each by its name of now; the totals group a linked
appliance by its identifier and a name without an appliance by its name, never one with the other.
On SQLite, `recipe_step` gains `appliance_id`, a foreign key to `appliance` (migration
`0025_add_appliance_to_recipe_step.sql`, the table made again as `0014` did), the name and the
identifier never both; every step of M1 keeps its name without an appliance, none linked by the
migration. The contract suite `step_appliances_contract!` runs on both adapters. CPT-11.9 composes
those ports with Profitability's appliances.

Since CPT-11.10 `comptoir-profitability` computes what the steps of one recipe cost
(`domain/step_costs.rs`): each step's labour at the target hourly rate and its energy at the price
of the kWh, exact, the totals by appliance in the order the steps first use them, and the energy of
a step for an appliance not yet created. The app crate words them in `src/commands/step_costs.rs`:
`read_step_costs` beside `read_recipe`, `check_appliance_energy`, and `read_appliances_page`, which
reads every step that uses an appliance at once through Recipes' `read_steps_with_an_appliance`, so
that its number of statements does not grow with the recipes. The journal names a field holding an
identifier by the referred object's name before and after the entry
(`ObjectNaming::TheObjectsItRefersToThenBeforeAndAfter`), the value before read at the recording
just before the entry.

Since CPT-11.9 the app crate fulfils Recipes' ports of the appliances from Profitability
(`AppliancesOfProfitability`, `src/recipes.rs`): inside a unit through Profitability's
`ApplianceRepository`, outside any through its `ApplianceReading`, each appliance a recipe holds
read once by its name of now. Creating or renaming an appliance links the steps of its name in the
same write unit: Profitability gives `create_appliance_in_a_unit` and `rename_appliance_in_a_unit`,
Recipes gives `link_steps_in_a_unit`, and the operations of `src/commands/appliances.rs` run both
through a port of the venue's ports (`StepsNamingAnAppliance`, `src/venue.rs`; `StepsOfRecipes` on
SQLite, a double in memory), as Purchasing asks what uses an article. A write of a step that fails
undoes the appliance with it. The deletion of an appliance asks Recipes the other way, through a
port of Profitability (`RecipesUsingAnAppliance`) that `RecipesAndPurchasing` fulfils from the
steps of Recipes inside the unit (CPT-16.20); and an undo of Recipes that would put a step back on
an appliance deleted since asks Recipes' `Appliances` port inside its unit and is refused as `gone`.
`link_name_to_appliance` links a name without an appliance to an
appliance and answers the steps linked; the step commands and tools take an appliance by its
identifier (`applianceId`) or by a name (`appliance`), and every step answered carries both.

Since CPT-11.3 `comptoir-profitability` computes the working time of the reference batch of a
recipe and its labour cost (`domain/labour_cost.rs`). A recipe to cost carries the times of its
steps in their order (`StepToCost`: the working time, the appliance of the venue or a name
without an appliance, with its time), read through the expanded reads of Recipes, whose ports
carry the steps of every recipe read (two statements on SQLite whatever the number of recipes).
`working_times_of` gives each recipe its own working time plus, per component holding a recipe,
that recipe's working time times the quantity used over its yield (`TimeFromABase`, which holds
the base's working time and gives what comes from the bases below it, `from_its_bases`), each
recipe computed once, exact, the faults of the material cost (`CostFault`) for the same inputs.
`labour_cost_of` values that time at the target hourly rate of a day, or the rate missing that
day, with the labour switch (`Labour::Included`, `Labour::LeftOut`): incomplete for no working time
at all (`LabourCause::NoWorkingTime`, whether labour is included or not) and for the rate missing
while labour is included (`LabourCause::MissingSetting`). The full cost reads it since CPT-14.1.

Since CPT-11.4 a step's appliance reaches the recipes to cost as the appliance of Profitability
itself, its power and its utilisation with it (`ApplianceOfAStepToCost::Appliance(Appliance)`):
the app crate reads every appliance from Profitability's own store after the recipes, in one read
and only when a step uses one (`CostsPorts::appliances`, which `CostsPorts::of` takes where
Recipes reads the appliances of its steps). `energies_of` gives each recipe the kWh of each own
step using an appliance (`StepEnergy`, its power times its time in hours times its utilisation)
plus, per component holding a recipe, that recipe's energy times the quantity used over its yield
(`EnergyFromABase`), exact, with the steps whose appliance is a name without an appliance left
out and named (`StepWithoutAnAppliance`, its own and its bases'). `energy_cost_of` values it at
the price of the kWh of a day, or that price missing that day: incomplete for each step left out
(`EnergyCause::NameWithoutAnAppliance`) and for the price missing (`EnergyCause::MissingSetting`).
The full cost reads it since CPT-14.1.

Since CPT-13.1 the channels are objects of `comptoir-profitability` (`domain/channel.rs`): a
channel (`Channel`) holds a name of one line, which belongs to one channel whatever its accents
and the case of its letters (`folded_name`), and three settings, each none until it is typed: its
default VAT rate and its target margin rate in percent, 0 or more and below 100, and its flat
amount per piece, an `Amount` excluding tax, zero or more, all exact. `default_vat_rate_at` gives
none at a venue not subject to VAT (Q-1103), the rate kept. The use cases
(`application/channels.rs`) create a channel by its name alone (`create_channel`) and change its
name or any setting (`change_channel`, a `ChannelChange` whose field not given keeps its value and
whose setting given as none is emptied), each in one unit that reads the channel for a change
first (`ChannelRepository`, whose `replace_channel` writes the name and the settings at once), and
read the channels in the order they were created (`ChannelReading`, which promises that order, the
store keeping it). Since CPT-16.20 `delete_channel` deletes a channel that sells nothing, in one
unit and one entry holding every field and its position (`remove_channel`); one that sells is
refused as `channel_sells`, naming its products, read in the unit through the sales store
(`SaleRepository::products_sold_on_for_change`) and named through `ProductsToSell`. Each refusal
is a `ChannelOutcome` with its field. Journaled: object kind `channel`, fields `name`, `defaultVatRate`,
`flatAmountPerPiece` and `targetMarginRate`, the three numbers in the exact wire form of a ratio
or `null`. Their contract suite (`channels_contract!`) runs in memory and on SQLite (CPT-13.7);
their operations and commands are in the app crate since CPT-13.8.

Since CPT-13.2 a product is sold on a channel by a sale of `comptoir-profitability`
(`domain/sale.rs`): a `Sale` holds its channel, its product (`Product`, a recipe or an article by
its identifier), its price of a piece including tax, above zero, its VAT rate of its own and its
packaging (`Packaging`, an article and a quantity per piece above zero), the last two given by
CPT-13.3 and CPT-13.4. Profitability reads what it sells in its own words through a port beside
the stores (`ProductsToSell<S>` in a unit, `ProductToSellReading` outside any): a recipe's name
and the unit of its yield, an article's name, type and unit, which the refusal of the deletion of a
channel that sells names too; `ProductToSell::may_be_sold` refuses
a yield or an article of a mass or a volume and packaging (Q-1102). The use cases
(`application/sales.rs`) sell a product (`sell_product`), change its price
(`change_selling_price`) and stop selling it (`stop_selling`, which journals each packaging, then
the sale with its rate, in one unit), through `SaleRepository`, which holds that a product is sold
once per channel; and read the products of a channel and the channels of a product
(`SaleReading`). Journaled: `sale` with `channelId`, `productKind`, `productId`, `price` and
`vatRate`, and `sale-packaging` with `saleId`, `articleId` and `quantityPerPiece`. Recipes and
Purchasing ask where their object is sold through a port of their own each (`RecipeSales<S>`,
`ArticleSales<S>`, answering `NamedChannel`s), and refuse a deletion, a yield of a mass or a
volume, an article made packaging or dosed in a mass or a volume while it is sold, naming the
channels in the order of their names (`said_sold_on`).

Since CPT-13.3 the VAT rate of a product on a channel is read from its sale, its channel and the
venue (`domain/vat_rate.rs`): `VatRateOnAChannel::of` gives the rate of its own, else the default
of the channel (`Channel::default_vat_rate_at`), else `Missing` with a `MissingVatRate` naming the
channel, and `NotSubjectToVat` at a venue not subject to VAT (Q-1103);
`VatRateOnAChannel::price_excluding_tax` divides a price including tax by one plus the rate, exact,
gives the price typed when no rate applies, and the `MissingVatRate` otherwise. The use cases
(`application/vat_rates.rs`) give a product a rate of its own (`set_product_vat_rate`) and remove
it (`remove_product_vat_rate`), each journaled as a change of the `sale`, field `vatRate`, and read
the rate with its sale and its channel (`read_product_vat_rate`, through `VenueReading`,
`ChannelReading` and `SaleReading`), refusing a product not sold there (`not_sold`) and a station
without a venue (`no_venue`).

Since CPT-13.4 the packaging of a product on a channel has its use cases
(`application/packaging.rs`): `add_packaging` adds an article of the type packaging
(`ArticleToSell::may_pack`, read through `ProductsToSell` inside the unit) with its quantity per
piece, counted in the unit the article is dosed in, above zero; `change_packaging_quantity` and
`remove_packaging` change and remove it, the packaging named by its article, which packs a sale
once. Each is journaled as `sale-packaging`, through the writes of a packaging of
`SaleRepository` (`add_packaging`, `replace_packaging`, `remove_packaging`). The costs of a channel
for one piece (`domain/channel_costs.rs`, `channel_costs_of`; `read_channel_costs` through
`ChannelReading`, `SaleReading`, `ProductToSellReading` and `ArticlesToCost`) are its packaging at
the unit prices of their articles, converted as a component is, then the flat amount of the
channel, each a `ChannelCostPart`, exact; a packaging without a unit price is left out and named
(`MissingPackaging`), the costs incomplete. Purchasing asks where an article is packaging through
`ArticleSales::channels_using_article_as_packaging`, and refuses its deletion, a change of its type
or of its unit while it is (`article_used_as_packaging`, `said_packaging_on`).

Since CPT-13.7 the channels and the sales are kept on SQLite (`src/channels.rs`, `src/sales.rs` of
`comptoir-sqlite`). A channel is a row of `channel` (migration `0026_create_channel.sql`), its name
and its `folded_name`, unique (`channel_folded_name_unique`), its `position`, unique, which keeps
the order of creation the read promises, and its three settings as two `TEXT` columns each, null
together when not typed, a rate checked 0 or more and below 100 on its digits. A sale is a row of
`sale` (migration `0027_create_sale.sql`), its channel and its product by foreign keys, `recipe_id`
or `article_id`, exactly one of them (`sale_a_recipe_or_an_article`), one per product and channel
(`sale_one_per_channel_and_recipe`, `sale_one_per_channel_and_article`), its price above zero and
its rate of its own as two nullable columns; its packaging, rows of `sale_packaging` (migration
`0028_create_sale_packaging.sql`), each with its article, its quantity per piece and its position in
its sale, one per article and sale. No foreign key cascades: `remove_sale` deletes the packaging,
then the sale. A sale is read with its packaging in one statement, through the domain, so a row it
refuses fails the read naming the sale. Their contract suites (`channels_contract!`,
`sales_contract!`, the latter written once against the whole port of the sales) run on both
adapters (`tests/channels.rs` and `tests/sales.rs` of `comptoir-sqlite`,
`tests/channels_in_memory.rs` of `comptoir-profitability`); the reads are implemented on
`SqliteWriteUnit` and on `SqliteReadUnit`. The three tables travel in an export and an import as
every table does.

Since CPT-13.8 the channels and the sales have their operations and commands in the app crate
(`src/commands/channels.rs`, `sales.rs`; wire types in `src/contract/channels.rs`), composed by
`VenueSettings` with the venue's other settings on one unit, and in memory by
`InMemoryVenueSettings`. `list_channels`, `read_channel`, `create_channel` and `change_channel`
answer the channel (`ShownChannel`, `10 %`, `0,15 €`, `35 %` beside the values its fields hold,
`null` until typed); `sell_product`, `change_selling_price`, `change_product_vat_rate`,
`stop_selling`, `add_packaging`, `change_packaging_quantity` and `remove_packaging` answer the sale
(`ShownSale`, its price written as a bill is, `3,50 €`), named by its channel and its product
(`SoldProduct`). A sale is kept with its rate and its packaging in one unit
(`sell_product_with_its_packaging` of `comptoir-profitability`). The product sold and an article
given as packaging are read in that unit through `ProductsToSell`, which `RecipesAndPurchasing`
(`src/recipes.rs`, the field `contexts` of the ports) implements on SQLite in `src/sales.rs`. Their
refusals cross on their field, eight new kinds among them (`channel_name_already_used`,
`unknown_channel`, `product_not_counted_in_pieces`, `product_already_sold`, `product_not_sold`,
`article_not_packaging`, `article_already_packing`, `article_not_packing`). Activité names a
channel by its name, a sale by its channel and its product, whose kind its entry tells
(`ToldReference` of `comptoir-journal`), and a packaging by its sale and its article.

Since CPT-13.9 Recipes and Purchasing ask the sales of Profitability where their object is sold or
packaging, through the stores of the unit that deletes or changes it: `SalesOfProfitability`
(`src/sales.rs`) implements `RecipeSales` and `ArticleSales` with the two reads for a change of
`SaleRepository` (`channels_selling_for_change`, `channels_packed_with_for_change`, one statement
each on SQLite, cases of `sales_contract!`), and is the port `sales` of `RecipesPorts` and
`PurchasingPorts` (`InMemoryRecipeSales`, `InMemoryArticleSales` in the tests in memory). The
operations answer the refusals with their kinds and the channels as data (`recipe_sold`,
`article_sold`, `article_used_as_packaging`, `ChannelsNamed`), never the failure of a foreign key:
`tests/channels_recipes_and_purchasing_on_sqlite.rs` runs the composition on one SQLite, two
writes meeting on two connections among its cases.

Since CPT-13.6 a recipe is duplicated with its sales (Q-1107): `duplicate_recipe` of
`comptoir-recipes` asks the port of the sales, after the copy, its components and its steps, to
copy the sales of the original onto the copy in the same unit (`RecipeSales::copy_sales`, given the
entries of the unit and the identifiers), and undoes the unit on its refusal
(`DuplicateRecipeOutcome::SalesNotCopied`). `SalesOfProfitability` answers it with
`copy_sales_in_a_unit` of `comptoir-profitability`, which sells the copy on each channel the
original is sold on, in the order of their names, at its price with its rate of its own and its
packaging under identifiers of its own, each sale checked as a sale a person makes
(`sell_in_a_unit`) and journaled as `sale` then `sale-packaging`. A recipe sold nowhere gives a
copy sold nowhere; `duplicate_recipe_inner` keeps its shape, a refusal of the copy of the sales,
which only a store kept corrupted meets, answering `database`.

Since CPT-14.1 `comptoir-profitability` computes the full cost of a recipe before the costs of a
channel (`domain/full_cost.rs`). `full_costs_of` takes the recipes and the articles to cost, the
settings of the venue with their histories (`SettingsToCost`: the target hourly rate, the
production hours, the fixed charges and the price of the kWh) and a day, and gives each recipe its
material (`MaterialCost`), its labour valued with labour included (`LabourCost`), its energy
(`EnergyCost`) and its share of the workshop (`WorkshopShare`, the same working time at the hourly
cost of the workshop of the day, or the production hours missing), each with what it is made of,
and two totals (`FullCostTotal`), with labour and without it, each the exact batch, its cost per
unit of the yield and what it misses (`FullCostCause`): the articles of the material with their
paths, no working time, the steps whose appliance is a name without an appliance with every path to
their recipe, and each setting missing on the day, the target hourly rate only with labour, in the
order of the parts. `FullCost::total` picks one by the labour switch, `FullCost::per_unit_of` gives
a part per unit. The use cases `read_full_cost` and `list_full_costs` read them today at the venue,
the day the articles are priced on, through `FullCostPorts` (the ports of the costs, of the fixed
charges, of the settings of the work and of the price of the kWh, and `StationTime`), all on one
error type; `InMemoryCostsToRead` answers the in-memory error of the other stores
(`InMemoryFailure`) and gives the ports with a venue in memory (`full_cost_ports`). The tests read
every recipe case of the second part of `reference-cases.md` (`tests/support/full_cost_cases.rs`).
The composition on SQLite and the commands are CPT-14.12.

Since CPT-14.6 `comptoir-profitability` computes the full cost of a product on a channel, per piece
(`domain/channel_full_cost.rs`). `channel_full_costs_of` takes sales, the channels, the full costs
of the recipes of a day, the articles to sell (the unit they are dosed in) and to cost, and gives
each sale its cost before the channel (`CostBeforeTheChannel`: the full cost of its recipe, shared,
or the purchase price of one piece of an article resold as it is, `PurchasePricePart`), the costs
of its channel for one piece (`ChannelCosts`, `channel_costs_with` finding the articles once for
every sale) and two totals (`ChannelFullCostTotal`), with labour and without it, each the exact
amount per piece and what it misses (`ChannelFullCostCause`: the causes of the recipe, the purchase
price missing, each packaging left out). A product, a channel or an article not given, or a product
that does not count in pieces, is a fault (`CostFault`). The use cases `read_full_costs_of_product`
and `read_full_costs_on_channel` read it today at the venue through `ChannelFullCostPorts` (the
ports of the full costs, the channels, the sales and the products to sell, all on one error type);
`InMemoryCostsToRead::channel_full_cost_ports` gives them on a venue in memory. The tests read every
channel case of the second part of `reference-cases.md` (`tests/support/channel_cost_cases.rs`).
The composition on SQLite and the commands are CPT-14.12.

Since CPT-14.2 `comptoir-profitability` computes the margin of a product on a channel
(`domain/margin.rs`). `margins_of` takes the full costs on the channels, their sales, the channels
and the venue, and gives each its price including tax, its VAT rate (`VatRateOnAChannel`), the
target of its channel, and its figures (`MarginFigures`): the price excluding tax and two totals
(`MarginTotal`), with labour and without it, each the margin in euros and its rate in percent of
the price excluding tax, exact, its state (`MarginState`: reached, under, incomplete whatever the
rate, or no target) and the minimum price including tax that reaches the target, rounded up to the
cent (`Amount::rounded_up_to_cents`), none when the cost is incomplete or the channel has no target;
or the VAT rate missing. A sale or a channel not given is a fault (`CostFault`). The use cases
`read_margins_of_product` and `read_margins_on_channel` read them today at the venue through
`MarginPorts` (the ports of the full costs on the channels and the venue), the latter those to look
at first by the labour switch; `InMemoryCostsToRead::margin_ports` gives them in memory. The tests
read every channel case of the second part of `reference-cases.md`
(`tests/support/margin_cases.rs`). The composition on SQLite and the commands are CPT-14.12.

Since CPT-14.12 the app crate composes the full costs and the margins and serves them by five
operations and their commands (`commands/full_costs.rs`): `read_full_cost` and `list_full_costs`,
`read_margins_of_product` (every channel, the margin `null` where the product is not sold),
`read_margins_on_channel`, and `list_recipe_tiles_on_channel` (sold, not sold there, a base by its
cost per kilogram or litre, those to look at first), each with the labour switch as an argument
(`Labour`). `FullCostsPorts::of(CostsPorts::of(..), &venue)` composes them on SQLite: the ports of
the costs, the stores of the venue outside any unit (`VenueReadings`), and the products to sell read
through the use cases that list the recipes and the articles (`ProductsReadFromRecipesAndPurchasing`),
a product sold that neither has the failure `not_kept` makes. The contract (`contract/full_costs.rs`)
carries every figure written by the core in French, with its state, the shares of the cost stack and
the rate and target of the margin bar as numbers of SVG, and the note of the minimum price. The
reference cases are read through the operations in memory (`tests/full_cost_reference_cases.rs`,
the example data loaded with its steps and the venue's stores, `tests/full_costs_support`) and on
SQLite (`tests/full_costs_on_sqlite.rs`), and the reads counted in `tests/full_cost_operations.rs`.

Since 0.2.0-rc.2 the labour switch is the parts counted (`CountedParts` of
`comptoir-profitability`, `labour`, `energy` and `workshop`, each a boolean; the material always
counts), in the use cases, the contract and every command that took `Labour`. `labour_cost_of`
always values the working time; `FullCost` keeps its four parts and what each misses
(`CausesOfTheParts`), and `FullCost::total`, `ChannelFullCost::total` and `Margin::total` compute
the total of the parts counted when asked, a setting missing being a cause only while its part is
counted (the working time while labour or the workshop is). `commands/full_costs.rs` writes a part
not counted "hors du coût" on its line; no subtitle says what the parts counted leave out
(decided by Bram on 2026-12-16), the page of a recipe gathering the parts left out under the total
of its breakdown.

Since CPT-13.11 the screen Canaux reads what it shows beside the channels from the core:
`list_channels` answers the channels with their count written (`ShownChannels`, `4 canaux de
vente`), and `read_sidebar` the number of the channels under Rentabilité (`channelsShown`).
`commands/products_to_sell.rs` (wire types in `contract/products_to_sell.rs`) serves, on
`FullCostsPorts`, `list_products_to_sell` (the products a channel may still sell whose name holds
the search, judged and folded as a component's, the recipes then the articles in the order of
French, twenty of each at most, each with the full cost one piece would have there, sold without
packaging, with the labour switch, through `read_full_costs_to_sell_on` and `full_costs_to_sell_on`
of `comptoir-profitability`), `list_vat_rate_choices` (the channel's rate first, sent empty, then
every other rate typed on a channel or a sale, each once, through `read_vat_rate_choices`; the rates
of their own the sales hold are a read of `SaleReading`, `vat_rates_of_their_own`, one statement on
SQLite and a case of `sales_contract!`) and `list_packaging_choices` (the packaging articles with
their unit price, then `aucun`). They are tested in memory on the example data set
(`tests/products_to_sell.rs`) and on SQLite (`tests/channels_on_sqlite.rs`).

Since CPT-13.5 the screen Canaux reads the products of a channel in one call,
`read_products_sold_on_channel` (`commands/products_to_sell.rs`, `ProductsSoldOnChannel`): the
margins of `read_margins_on_channel` in their order, each with what its row says, written by the
core (its name, icon and subtitle, the names of its packaging, the cells of its margin and of its
rate, whether it is to look at), the count said in the header and whether the venue is subject to
VAT. It is tested in the same two files.

Since CPT-07.18 the steps of a recipe keep positions that follow each other from 1: an addition
takes the next place, a removal and a move renumber the others, and `Recipe::of` checks the
positions again on every read. A step added, changed or removed is journaled as `recipe-step`;
a move is one `recipe` entry whose field `stepOrder` holds the identifiers before and after, and
the steps a removal shifts get no entry. A move to the step's own place and a change that
changes nothing write and record nothing. Like the components since CPT-07.16, the writes of
Recipes fail inside the adapter when what they touch is missing, and the unit keeps nothing; the
`<object>_fault` port method of CPT-06.12 is for the stores that cannot build such an error
themselves. The in-memory adapter checks that no two steps of a recipe share a place once all of
a write's changes are made, as one statement would; SQLite keeps it true at every moment with two
statements, which lift the rows moved above every place, then set each at its new place
(CPT-07.20).

Since CPT-18.4 the CI has a job `desktop` that runs `pnpm check:desktop` in a container of the
Rust image `rust-toolchain.toml` names, pinned by digest, as a user that is not root, the
repository going in through stdin and the container removed by name at the end of the job, even
a cancelled one. Since 2026-12-19 (decisions.md, "The checks in parallel jobs") the container
mounts the cargo registry and its target folder from folders of the runner, which the job keeps
in the cache of GitHub Actions (`actions/cache`) under the image and the lockfile, without the
crates of the workspace, which every checkout builds again: 563 MB. Its tests run under
cargo-nextest, installed in the container, and the job takes 6 to 9 minutes, 9 without the cache
and under `cargo test`.

Since CPT-18.9 nothing builds or publishes a Docker image, with the jobs `check`, `component`
and `desktop` left in CI. The Node server stayed, run from its sources, for the journeys and the
component tests until CPT-05.9 removed it; a rule written for the image no longer applies. Since
2026-12-03, in the public repository, CI runs on every pull request and every push to `main`: a
migration is compared with the base branch of a pull request, and on a push with the commit `main`
held before it, or with the commit before the pushed one after a forced push.

Since CPT-07.28 a recipe holds its category. A field that a change can set, leave or clear is an
`Option<Option<T>>` in the change, `Some(None)` clearing it. Whether the object it names exists
is asked inside the unit, only when the field differs, after the object is read for its change
and before any check against other objects, and refused as `Unknown<Object>`. A write unit that
writes an order reads it with `list_<objects>_for_change`, under SQLite's write lock where
TypeScript took an advisory lock, and a move journals one `position` entry per object whose
place changed, in the new order. A read outside a unit that composes two kinds reads first the
kind that holds the reference; a missing referent of a kind never deleted is a fault that
panics, as the TypeScript throws.

Since CPT-06.14 a context has its SQLite adapters in `comptoir-sqlite`. A table is `STRICT`;
an identifier column checks the canonical UUID (36 characters, hyphens at 9, 14, 19 and 24,
lower-case hex) and the adapter's read refuses any other spelling. A ratio is two `TEXT`
columns of 1 to 40 digits checked by `GLOB`, above zero where the domain says so, the columns
of one quantity null together, and the constraints keep the names of the PostgreSQL table. The
folded name is written by the application into a column of its own under a unique constraint.
An addition is `INSERT ... ON CONFLICT (<unique column>) DO NOTHING`; a replacement is an
`UPDATE ... WHERE id = ? AND NOT EXISTS (<another row holding the value>)` followed by one
existence read, the unique constraint left as the last word, as an error. A batch read by
identifiers is one statement over `json_each`, SQL is a `&'static str` (`concat!`, never
`format!`), and every row is read back through the domain, a refusal failing the read with a
`Decode` error that names the object and never a value of the row. A port of PostgreSQL that
differed only by the strength of its lock stays a port, with one SQL body. A context's contract
suites live in `<context>::testing::contract`, over one harness per context and a fresh
database per case, their cases listed once by the macro the suite exports and run by both
adapters; "at the same time" is `join_all`, the overlap proven by tests on two connections in
the SQLite crate. A store port whose table comes in a later ticket may be answered in
`comptoir-sqlite` behind `test-support` only, and the dependency rules keep `test-support` out
of every built dependency and of the `default` closure. `BUSY_TIMEOUT` (5 s) is set on every
connection.

Since CPT-07.29 a recipe is duplicated and deleted in one unit each. The copy draws its
identifiers inside the unit in the TypeScript's order (the copy, its components, its steps)
through `copied_as` on the domain, keeps the category, and finds a free name by trying
`add_recipe` from `FIRST_COPY` until it answers `Added`, which ends since each refusal names a
recipe kept. A deletion removes the children by hand before the parent: the components in order,
the steps from the last so that none moves, then the recipe, each with its entry; a held recipe
is refused with the kernel's `said_in_use`. `remove_<object>` answers nothing and fails in the
adapter on an object missing or still referred to, as a foreign key without cascade does, and
the in-memory adapter checks the same. A refusal a valid input cannot reach, such as the copy's
name, panics as the TypeScript throws.

Since CPT-05.7 the journeys run on the Rust core through `comptoir-journeys`, a binary of the app
crate at `src/journeys/main.rs` behind the feature `journeys`, which never requires `desktop` and
which the release never turns on, outside `src/bin/`, whose every file Tauri's bundler ships
(since CPT-20.1 a binary there is declared and requires no feature the release leaves off), and
the dependency rules hold both. It listens on 127.0.0.1 alone, answers 403 to
a `Host` or an `Origin` that is not its own and 415 to an `/invoke/` that is not JSON, has no
default data folder and is only ever given a `mktemp -d` one, and stops when its standard input
closes. An operation gains a route in `routes!` of `src/journeys/dispatch.rs`, calling the same
`*_inner` on the shell's database, clock and station time, its arguments read by the keys the
bindings send; `journeys_shell.rs` fails, naming the command, on a command not routed or a route
that is no command, and, since CPT-06.16, on arguments other than those the bindings send. An answer is a 200 with JSON, an operation's error a 422 with the `ErrorDto`,
and a refusal before any operation runs bare text, as Tauri rejects, so `desktopApi` never tells
the two apart. With `--day` the clock starts at noon of that day at the venue, in the zone the
venue has as the shell starts, found through `StationTime`, and runs on. Code that depends on the time zone is tested with a stand-in
`StationTime` at fixed offsets, or in a child process with `TZ` set in two zones. The web
application reaches its journeys runtime only through `import.meta.env.MODE === "journeys"` and a
dynamic import, and `pnpm check:rust` lints the binary built without `desktop`.

Since CPT-08.4 the material cost is computed in `comptoir-profitability` by one pure function,
`material_costs_of`, over inputs in the context's own words: its own identifiers and reasons,
which the app crate converts through `Uuid` and one exhaustive `match`. A fault of the inputs that
the TypeScript throws is a `Result` error enum of the domain (`CostFault`) whose `Display` is the
TypeScript's message, never a `Refusal` and never a panic. A value the TypeScript shares and
checks with `toBe` is an `Arc` checked with `Arc::ptr_eq`. An amount is never rounded in a domain;
what shows it rounds with `Amount::rounded_to_cents`. A conversion is found with
`in_unit(unit, Some(conversion)).ok()`, as Purchasing's unit price does. A context's tests may not
list another context, so reference cases the TypeScript proves through other contexts are proven
twice: in the context on inputs made by the rules of `reference-cases.md`, and in the app crate
through the composed contexts (CPT-08.5). Builders live in `tests/support` until a test outside
the crate needs them, then in `src/testing` behind `test-support`. A `proptest-regressions` file
written by a mutation run is never committed.

Since CPT-06.15 a calendar day in SQLite is `TEXT` checked by `date(<col>) IS <col>` and a
lower bound, with no shape `GLOB` beside it, since `date()` refuses or normalises every other
spelling and every day the calendar lacks. A boolean is `INTEGER` checked `IN (0, 1)`, and one
preferred row per parent is a partial unique index `WHERE <col> = 1`. A read as of a day binds
that day as a parameter, never `date('now')`, and the latest row of a parent is a correlated
subquery whose order a unique constraint makes total. `ON CONFLICT (<unique columns>)` is
checked before the primary key, and the in-memory adapter checks the same values in the same
order. A read of uses or names takes a `LEFT JOIN` and fails as a corrupted row when the
referent is missing. A read through the domain checks the identifiers first, so that no error
repeats a raw identifier, and a fault of `<object>_fault` is `sqlx::Error::Decode` holding the
typed fault, never `Protocol`, which means a fault of the driver. A lock case of PostgreSQL that
accepted either order stays a contract `join` case; the overlap is proven on two connections,
through `crates/sqlite/tests/holding`, where the outcome depends on the order.

Since CPT-05.10 the journeys run in Chromium against `comptoir-journeys` on a SQLite of their
own, with no PostgreSQL: the global setup builds the binary without `desktop` and the interface
in its journeys mode, each build in a process group of its own that a signal ends, then starts
the shell in a folder `comptoir-journeys-<pid of the run>-*` of the system's temporary folder,
its input on a pipe the run holds, and removes the folder at the end. A run removes the folders
of runs whose process is gone and skips one it cannot remove; a process it may not signal counts
as running. A test that spawns a process ends it in `onTestFinished`, so that a failure never
leaves one behind and `pnpm check` never waits on it. The sign-in journey is gone, and a screen
that does not call the commands yet is photographed in its state of data not loaded.

Since CPT-21.1 a copy of the database is made by `VACUUM INTO` on the connection in use, never
by copying its files, and SQLite is the one bundled by sqlx, never the system's. The copy is
written under a hidden partial name beside its destination, created owner-only before it is
filled, and renamed over the destination only once whole; the folder is then synced, so that the
rename outlives a power cut, and `back_up` does the same. What a copy says of the station is read
from the copy itself, in the transaction that writes it, and may be null when the database never
made one. A destination that is the database's own file or its journal is refused before anything
is written. A failure of the file system is worded by its `io::ErrorKind`, never by the message
of the system, which may name a path. An operation started from the application's menu calls its
use case directly through a port of its dialogs (`ExportDialogs`), with no command of the IPC, so
that its test drives the dialogs by a stand-in and no automated run opens a native one.

Since CPT-18.10 the menu bar is data: `menu::menu_bar` in `src-tauri/src/menu.rs`, outside the
feature `desktop`, describes every submenu and item with its French title and an id, and
`tests/menu.rs` checks it without a window; `desktop.rs` only translates it into Tauri's menu,
an item of the system as a `PredefinedMenuItem` given its French text, so that its behaviour and
its shortcut stay. A menu or an item is never found by its text. An item of the application
declares its id and its label beside its use case, takes an `Own` entry in its submenu and is
matched by its id in `on_menu_event`, as the export and the import are. Fenêtre
and Aide carry Tauri's ids of the window and help menus, which make them those of macOS.

Since CPT-07.19 a column whose referenced table comes with a later ticket is added by that
ticket with `ALTER TABLE … ADD COLUMN … REFERENCES`, its default null; until then the adapter
refuses the value the foreign key would refuse, and reads every row without it. A ratio bound a
40-digit number can exceed is checked on the digits: the leading zeros trimmed, then compared by
length, then lexically. An adapter not whole yet sits behind `test-support`, its methods of a
later ticket failing with the name of that ticket; that ticket lifts the gate. A store method
pulled forward from a later ticket gets a contract case in the ticket that pulls it, or its
mutants survive. `corrupted` and `id_of`, shared by the adapters, are in `src/rows.rs`.

Since CPT-06.16 the actor of a write is composed with its context at the root of each shell,
never written in a command or a route: `Purchasing::of_the_person_at_the_station` for the
application and the journeys' shell, `Purchasing::on(.., the assistant)` for the MCP server
(CPT-20.1), and `PurchasingPorts` hands it to every `*_inner`, so that the shell test proves the
actor the application writes. A read whose answer must be one snapshot of several stores (a
refusal that depends on it, as the uses of an article) is a reading port of its context,
implemented by the app crate in one `SqliteReadUnit`, a deferred `BEGIN` that never takes the
write lock and always rolls back, never in a write unit ending in `Undo`. Three stated exceptions:
`whether_it_undoes` (CPT-16.9) reads whether a write undoes by undoing it in a `SqliteWriteUnit`
that ends in `Undo`, because only the undo itself answers exactly what `undo_write` would, each
context's refusal by its own rules included, and no reading port repeats those rules. Its cost:
the dry run begins `BEGIN IMMEDIATE` and holds the write lock while it runs, and, while another
write runs, it waits the busy timeout (`BUSY_TIMEOUT`, 5 s) and then fails as a database error,
which `read_write_to_undo` answers as `database` and the sheet shows as a read that failed, to try
again. The asking of a request (`ask_request`, CPT-16.2) checks it the same way, its operation run
in a unit that ends in `Undo`, for the same reason and at the same cost, and so does the read of
a request before its decision (`read_request`, CPT-16.17), which asks `whether_it_accepts`, its
acceptance run in a unit that ends in `Undo`; a list read store by
store through the pool (the articles, the offers of an article, the prices of an offer) may
see a write between its reads and is right again at the next read. What the types of the
bindings refuse (an unknown key, a `null` where none is taken, a missing argument, an identifier
that is no UUID) is unreadable and answered before any operation; what they let through and the
route refused is `invalid_input`, its `data.field` the path of the field, its message the reason
as a sentence. A field that may be left out but never `null` is read by `present`, one that a
`null` clears by `given`. A text is bounded in UTF-16 units, through the kernel's `length_of`.
The tauri-specta builder uses `.disable_serde_phases()`, so that a wire type is one type of the
bindings, and a `*.test-d.ts` file is a suite of type tests, test code to the architecture
check, typechecked by Vitest.

Since CPT-09.4 the journal is read through `ChangeJournalReading` (`latest_entries`,
`entry_values_at`, `entry_actors`, named after the entries so that they never clash with the
ports of the contexts): in memory the write unit reads its own journal, on SQLite the app crate
implements it on a type of its own over a read unit or the pool, each method one read
transaction. An actor of the journal is an `ActorKey`, the person and the assistant by their
station, the system across stations; its text is written by `Display` and read only by
`ActorKey::parse`, which takes the canonical spelling alone and never repeats what it refused, and
the interface holds it as opaque. The names of the objects come from the journal alone, through
`ObjectNamings`, a static table the app crate declares in `journal_to_read.rs`: the kinds from the
contexts' constants, the fields written as the contexts journal them, each proven by
`tests/journal_namings.rs` through the context's own use cases; a kind newly journaled adds its
naming and its case there, and namings deeper than four objects are a fault of the composition
and panic. `list_changes` reads `today()` once, before the journal, and the day and time of each
change through `StationTime::at_the_station`. A test that needs the entries of several contexts
in one journal times their units with one shared `AdvancingClock`, merges their `recorded()` by
time and loads them with `holding_entries`.

Since CPT-07.30 a walk down the nestings on SQLite is one `WITH RECURSIVE … UNION`, never
`UNION ALL`, seeded with the recipe itself (`below_a_recipe!`), so that it ends on any graph, a
cycle kept past the application included; the statement that reads it binds the recipe once and
filters with `IN (SELECT id FROM below)`. Rows of several aggregates read in one statement are
ordered by the aggregate's identifier and grouped by `recipes_of`, the domain ordering the
children. A read of recipes below or of every recipe fails, naming the recipe, when a component
nests a recipe it does not answer, in memory as on SQLite, never leaving a use case to panic.
That the number of statements does not grow is proven by counting sqlx's `tracing` events
(target `sqlx::query`) with a subscriber of the whole process, in a test binary of its own, after
a warm-up read. The contract suites of a context are split by subject, each with its own macro,
run by the in-memory test and the matching SQLite one; the SQLite harness of Recipes is in
`tests/recipes_harness/`. A lock case of PostgreSQL whose order changes the answer is ported with
`holding::one_after_the_other`; one whose property cannot hold under `BEGIN IMMEDIATE` is listed
as no case on SQLite, with the reason.

Since CPT-06.17 an operation that writes then answers a read calls the write's work, then the
read's `*_inner`, and answers the read's type, so that a failure of the read after the write is
said `database` while the write is kept. A ratio in the arguments is read by `ratio_of(field, ..)`
and refused on `<field>.numerator` or `<field>.denominator`, a quantity's on `<field>.value.*`; a
date is a `String` the operation gives to `CalendarDay::parse`, its refusal `invalid_input` on
the date's field, never parsed by the wire type. A command whose argument names an object other
than the one it acts on calls it `<object>_id`, the object acted on is `id`. A kind added to
`ErrorDto` goes into `KINDS_OF_THE_CORE` in the same commit, which its `satisfies` enforces. A field
that `null` clears is read by `given`; `present` refuses `null` on a field that `null` cannot
clear.

Since CPT-07.31 two contexts meet in the app crate, never in each other: a port of one context
read from the other is a type of the app crate (`IngredientsOfPurchasing`, `WhatUsesAnArticle`)
that maps the other context's values with an exhaustive `match`, so a variant added on either side
fails the build. What uses an article is read through the stores of the unit the refusal is decided
in, its offers first, then the recipes it is a component of. An article a component names that its
store does not keep fails the read as a `Decode` naming the article, as a corrupted row would.
`Purchasing` composes `WhatUsesAnArticle` and has no type parameter (CPT-07.20). The journal mode
is set once per file, by `Database::open`, never per connection; the helpers that hold a unit on
one connection while another acts (`HoldingTheLock`, `one_after_the_other`) live in
`comptoir_sqlite::testing`, behind `test-support`.

Since CPT-09.5 the change journal is read on SQLite by `impl ChangeJournalReading for
SqliteReadUnit` in comptoir-sqlite, each method one statement whatever the number of entries, the
values of a page read on the index `change_entry_by_object` (migration 0009). A test that counts
statements uses `comptoir_sqlite::testing::statements::counted`, alone in its own test binary,
after one warming read; the counter reads sqlx's `tracing` events and skips the PRAGMAs a
connection runs as it opens, so a count does not change under load. A query plan is asserted on
the shipped constant (`pub(crate)`, tested inside the crate), never on a copy. An adapter reads a
key back through the domain's own parse and fails with a fixed `Decode` message that repeats
nothing of the row. A value the wire carries as any JSON is `JsonValue`, which derives `Type`, and
`Serialize` only for the serde attribute it needs.

Since CPT-06.18 a screen on the commands calls `desktopApi` and reads a refusal through
`answerOrError(call)`, which gives `{ data } | { error: ErrorDto }` to `sent` or `useCreation` and
rejects again with the `CoreFailure` of a call not answered; the screen reads the refusal's
`error.kind` and `error.data`, an `invalid_input` naming its one field in `data.field`. Its
component test opens it with `inTheDesktop: true` and answers commands only, each pinned to its
arguments: what the screen sends is proven by the answer it got and by counting `received`. A
check of the stage itself runs on a fixture screen of `stage/fixtures.tsx`, never on a product
screen. A screen not yet on the commands shows its not-loaded state in the desktop mode, and a test
that passes through it asserts only what the moved screen shows, the ticket that moves it naming
the assertion it restores.

Since CPT-20.1 the local MCP server is `comptoir-mcp`, a binary of the app crate under
`src/bin/` with no feature, so `pnpm check` builds and tests it and the release ships it; it is
declared before `comptoir`. It finds its folder as the application does (`own_data_folder`, from
`HOME` and the bundle identifier `build.rs` reads, then `startup::data_folder`), opens the
database only through `Database::open_current`, which creates, migrates and sets nothing, and
reads its station with `Database::kept_station`: it never writes outside a tool that writes, and
only the application makes the station. Each refusal is a `Stop`, a French message on stderr and
exit 1; stdout carries JSON-RPC alone. It reads the schema every ten seconds, and once the
application has migrated it refuses new calls, waits up to thirty seconds for the calls under way
(`Calls`), lets their answers drain, and exits. The actor is composed once per session, as
`Purchasing::on(.., assistant_declaring(name))` from the client's declared name, fitted by the
kernel's `fitted_line_of` to 100 UTF-16 units and `assistant` when empty, never refused; a cut on
whole characters is the kernel's (`first_characters_of`, `fitted_line_of`). A tool is a `#[tool]`
with its title and annotations, calling the same `*_inner` as its command (since CPT-10.2 in
the module of its context, its refusal as `answers::refused`); a tool added
regenerates `tests/snapshots/mcp_tools.json`, which holds the instructions and the tools, with
`COMPTOIR_UPDATE_SNAPSHOTS=1`, and updates `docs/mcp-tools.md`. Code the tests of the app crate
alone use sits behind its feature `test-support`, turned on by the crate's dev-dependency on
itself. That dev-dependency also turns on `example-data` in every build that holds a test, so
`--all-targets` and `cargo test` never show a binary reaching code behind one of its features:
`scripts/check-rust.sh` lints `comptoir-mcp` alone, with no feature, and code the binary reaches
in a development build alone (`#[cfg(debug_assertions)]`, as `COMPTOIR_MCP_DAY` reaching
`ShellTime`) is gated on `debug_assertions` too, never on a feature the release leaves off. A test
starts the binary through `binary_on`, which sets `COMPTOIR_DATA_FOLDER`, `HOME`
and `XDG_DATA_HOME` to a temp folder and refuses a build without debug assertions; every await
of the MCP tests is bounded, and "not ended yet" is a `timeout` that runs out, never a single
`is_finished()`.

Since CPT-07.20 Recipes is whole on SQLite and `Purchasing` composes `WhatUsesAnArticle`, with
no type parameter. A write that changes the order of rows under a UNIQUE place is two statements,
since SQLite checks UNIQUE at each row and defers only a foreign key: the given rows are lifted
above every place by `max(position)`, the unit failing as missing when fewer rows are lifted than
were given (a row not kept, of another parent, or given twice), then each is set from a JSON list
of `[id, place]` pairs read by `json_each`. A column with a foreign key added to a shipped table
comes by `ALTER TABLE ... ADD COLUMN ... REFERENCES`, null by default, in the migration of the table
it refers to; CHECK constraints are written in the alphabetical order of their names, the order
SQLite tests them in. A read outside a unit that spans several statements goes through
`SqliteReadUnit::read`. More than sixteen columns are read by hand with `try_map`. The expanded
reads and the list of the recipes with their components carry the steps of each recipe, on both
adapters, which the contract pins; on SQLite they are a second statement of the same read
transaction, for every recipe read at once (CPT-11.3). An `ORDER BY` is
left out where the domain orders the rows, and a column read past its check names its column in
the `Decode` message (`rows::column_id_of`).

Since CPT-06.19 a screen reads the field of an `invalid_input` through
`refusedArgument(error.data)`, the first step of its path, since one refusal names one field,
nested or not. A component test proves that a command was not sent, or the order of calls that
must not cross, with `commandsCalledBy(page)`, typed by the core's names; it waits for a held
answer to be read with the `handedBack()` of that answer, never by a count of every call. A panel
that reads by an identifier is answered for every one the case can reach. Focus that must land on
something drawn after a core answer is given in an effect after that render, never in a frame
asked as the answer arrives; when a removed element's popup gives focus back a frame later, the
focus is given again a frame after the redraw.

Since CPT-10.2 the tools of a context sit in `shells/mcp/<context>.rs`, an `impl ComptoirMcp`
with `#[tool_router(router = <context>_router)]` merged in `ComptoirMcp::tool_router()`, reaching
the context through the assistant's composition (`self.purchasing()`), never composing an actor. A
tool reads its own arguments, `Parameters<JsonObject>` with `input_schema = input_schema_of::<T>()`
then `input_of::<T>`: arguments of another shape (an unknown key, a missing field, a wrong type, a
`null` where the field can only be left out, an identifier that is no UUID) are a tool error,
`invalid_input` naming the path `serde_path_to_error` gives, never a protocol error, and nothing is
written. An amount or a quantity comes in as the decimal text a person types, read by the kernel,
and every `{numerator, denominator}` of an answer gains `rounded` beside it, to the hundredth with a
comma, half away from zero (`answers::answer_of`). A refusal answers its message, then its JSON as
a second text, beside `structuredContent` holding the same JSON; a refusal of the server itself
(`server_stopping`) is a type of the server, not of `ErrorDto`, since it never reaches the
interface. A list is read in pages of `OBJECTS_PER_PAGE` with an offset mark (`page_of`), a
malformed mark refused on `after` and `null` taken as left out. Every tool says its title,
`openWorldHint` false, and its hints: a reading tool read-only and idempotent, a writing tool
destructive unless it only creates or adds; no tool deletes. A tool's contract test seeds its
data through the person's `*_inner` before the binary starts, compares what the tool answers with
the `*_inner` JSON without its `rounded` keys, and reads the actor from `change_entry`.
`tests/snapshots/` is outside Biome, the server's own output compared byte for byte.

Since CPT-07.21 Recipes answers its commands as Purchasing does: `RecipesPorts` composed by
`Recipes::of_the_person_at_the_station` in the window and the journeys' shell, and `Recipes::on(..,
actor)` for another actor, its ingredient reading held by value. An operation judges its arguments
whole in the route's order before the work: the bounds the route's schema held, then the route's own
refusals (both or neither of `articleId` and `recipeId`, a loss with a recipe, a noun without its
yield), then the use case, each refusal mapped per variant with its field named. A union told apart
by `kind` crosses as a `#[serde(untagged)]` enum whose members each carry a one-value kind enum, so
the bindings type `kind` as a literal; a message the domain owns is shared from it, never copied. A
write whose use case answers less than the read answers by calling the read operation. Step times
cross as whole minutes. On SQLite the read of a recipe was three reads of the pool until CPT-10.3
made it one `SqliteReadUnit`.

Since CPT-23.3 the kernel writes in French every value a screen shows of the data (`shown.rs`):
amounts (`1 234,50 €`, `9,40` in a field), a unit price to the cent or, below a cent, its first
two significant digits (`0,0045 €`), for the reference quantity of its unit (`9,40 € / kg`), a
percentage to one decimal, a quantity to three decimals with the word of its unit, the units alone
(`shown_unit`, `/ kg`, `par kg`), minutes (`25 min`), a share (`67 %`), the parts of a bar as SVG
number texts from the running sum of the exact shares (`drawn_bar`, so the interface adds
nothing), a day (`12 nov. 2026`, `12 nov.`) and names joined (`« A », « B » et « C »`). A value is
rounded once, half away from zero, when it is written; the plural follows the whole part of the
value as written, 0 and 1 singular whatever the sign, as CLDR's French rules read the digits
shown. A minus is a hyphen-minus, dropped when the value rounds to zero; U+202F separates the
groups of digits and sits inside the guillemets, U+00A0 before `€` and `%`. The groups, the
abbreviations of the months and the joining of a list are those `Intl` gives for `fr-FR`, written
as rules without a formatting crate and pinned by `tests/shown.rs` to what Node gave. No member but
an adapter lists a store, in any table of its dependencies (`dependency_rules.rs`).

Since CPT-23.1 the interface has one target, the browserslist `safari >= 13.1` of the root `package.json`. Vite configurations take `build.target` and `build.cssTarget` from `buildTargets(root)` in `@comptoir/tooling/build-target` and never write a version; a tool that calls browserslist imports `@comptoir/tooling/quiet-browserslist` first, and the data browserslist brings is pinned in the `overrides` of `pnpm-workspace.yaml` like any dependency. `pnpm check:stylesheets` reads every `*.css` of `apps/` and `packages/` with PostCSS against `@mdn/browser-compat-data` (properties, value keywords, units, functions, selectors, at-rules, media features and their range syntax, font-face descriptors, two-keyword `display`, nesting) and names each finding by its path in the data. A feature counts as present only where the data says so with no flag and not partially, except the entries of `PARTIAL_TAKEN` in `compat-data.ts`, each with its reason, and a value of a prefixed property; a feature the data gives the target but its WebKit was seen not to apply counts as missing, the entries of `LACKS_SEEN` with what was seen (since CPT-46, the shorthands `place-*`, which the WebKit of High Sierra leaves at the start of a grid's row: a centred icon is a flex container's, `align-items` and `justify-content`); a name under another vendor's prefix is skipped, and keywords inside custom properties are not checked. A `gap` is a grid's only when the last `display` of every rule of the file that sets one on its selectors, media queries included, is `grid` or `inline-grid`; with no such rule it counts as flex, and a `column-gap` beside `columns` or `column-count` as multicol. Each finding fails the check (file, line, feature). An update of `@mdn/browser-compat-data` that adds a finding is answered by rewriting what it finds, never by allowing it.

Since CPT-08.5 a context that reads another has ports in its own words, named after their object (`RecipesToCost`, `ArticlesToCost` in Profitability); the app crate implements them on types of its own that call the other context's use cases (the expanded reads of Recipes, `list_articles_with_their_unit_prices` of Purchasing), never its stores, mapping the values through `Uuid` and one exhaustive `match`, and a refusal of the other context is matched on every variant of its outcome, never dropped with `.ok()`. A read across contexts takes `CostsPorts::of(&purchasing.ports(), &recipes.ports())`, built from each context's own composition, both in the commands and in the routes of the journeys' shell; it carries no actor, its today is Purchasing's station time, and its two reads are not one transaction. A use case that computes over what its ports read answers `Result<_, CostReadFailure<E>>`, `Reading(E)` or `Fault(CostFault)`, both answered as `database` with what was said written to the log; where the TypeScript threw on something the other context's types already rule out, the composition panics with the TypeScript's message, as `unit_price_of` does. A cost crosses with every amount as an exact ratio, the routes' shape held by `costs-bindings.test-d.ts` until CPT-23.7 and 23.8 add the written values: lines and missing items are untagged unions whose members carry one-value `kind` and `outcome` (or `reason`) enums, and `converted` is `null`, not left out. That a read does not grow with the data is proven in memory, each reading port wrapped in a counter, in a test file of its own, counting each context apart; a use case refusing an unknown object reads nothing else. A reference case proven through the contexts loads the example data into their in-memory stores through their builders, read on the set's today, matches each line by name as well as by position, and checks that the comparison catches a changed figure, two lines swapped and a changed total.

Since CPT-07.22 a command takes every identifier as a `Uuid`, a step's too, read in any letter case as the route read it: where a TypeScript use case and its route disagree, the route is the specification and the use case's case is not carried over. A whole number from the interface crosses as `i32`, since specta refuses `i64`, one outside it unreadable; a position below 1 is refused before the use case by `from_the_first`, "Too small: expected number to be >=1.", as zod said it. A closed set the domain owns by name (the colours and icons of a category) crosses as a wire enum of those names, mapped to the domain's enum and back by an exhaustive `match` each way. The body of a move is the argument `movement`, `move` being a keyword; a move answers the whole new order and journals one `changed` entry per object whose place changed, its `position` before and after, none for a move to the place it has. `RecipesUnit` reads the categories too (`CategoryReading`), through the pool like the recipes. A step write answers the step or the steps, never the totals: a screen reads the recipe again for `stepTotals` and sums nothing. An in-memory test's list of identifiers covers the creations it expects refused too, a use case drawing the identifier before it judges; on SQLite a journal field has no `isSecret`; and a sort "whatever the case of the letters" is tested on names whose order flips between that comparison and character codes.

Since CPT-23.2 `pnpm check:scripts`, part of `pnpm check`, holds the production code of `apps/web/src` and `packages/ui/src` (test code, `*.test.*`, `*.test-d.*` and `testing/`, left out) to what Safari 13.1 has, with three tools. `tsc` reads `apps/web/tsconfig.safari.json`, whose `lib` lists its pieces one by one, each checked against `@mdn/browser-compat-data` before it is added (no `es2017.sharedmemory`), target es2019, module es2020, `types` only `vite/client`, never `node`; an import attribute (TS2823) is not a finding, Vite reading it at build. `@comptoir/web-api-support` runs ESLint on the program's own files, `.d.ts` included, with `compat/compat` for globals and constructors, a type-aware rule judging each member on the nearest default-lib interface that declares it against `api.<Interface>.<member>` (no flag, prefix, alternative name or partial support, but for the partial support `scripts.ts` takes with its reason, `Window.devicePixelRatio`), a union or an intersection read through each of its types, a rule refusing an event the target never sends, a React `on<Event>` prop of an element of the DOM or a name written in `addEventListener` and `removeEventListener`, looked up as `api.<Interface>.<event>_event` (`onPointerMove` on Safari 11.1; `packages/ui`'s `pointer.ts` chooses pointer or mouse events at run time, the one way to read the pointer), and a rule refusing a global declared by hand (`declare const|var|let|function|class`, `declare global`; a `declare module` augmentation passes); no inline configuration is read, an `eslint-disable` comment being a fault. Biome, run with `showing-interface.biome.json` and `showing-interface.grit` and never as an override in `biome.json`, refuses in that code `@comptoir/kernel`, the globals `BigInt` and `Intl` (through `$obj.` too) and the locale members (`toLocaleString`, `toLocaleDateString`, `toLocaleTimeString`, `toLocaleUpperCase`, `toLocaleLowerCase`, `localeCompare`), the core writing every value; any other Biome diagnostic is a fault. A `.js`, `.jsx`, `.mjs` or `.cjs` file in the interface folders is refused. Findings are named `typescript <name or TS code>`, `compat <api>`, `compat <Interface>.<member>`, `declared <name>`, `biome <rule> <name>` and `javascript file`, each one failing the check. `randomIds` is reached only through `@comptoir/kernel/ids`, which the interface never imports. typescript-eslint runs on TypeScript 6 through the `@typescript/typescript6` alias inside `@comptoir/web-api-support` until it supports TypeScript 7.

Since CPT-07.24 a screen moved to the commands opens in desktop mode in its own tests, each command answered and pinned to its arguments. A browser-mode test that reaches a moved screen gives it no answers and asserts only what the browser shows, where a moved list shows its state of not loaded; a browser-mode test of a screen not yet moved that went on to a moved one drops those checks, its title no longer claiming them, with a note naming the ticket that restores them, and that ticket's Scope and an AC of its own name each check it restores in the same commit. An `invalid_input` from a creation is shown on the field `refusedArgument(error.data)` names, one the form has no field for under the form. A helper that answers commands is synchronous; when a screen still on the routes shares it, its routes version moves to that screen's helper until its ticket. When the journey and a component test shoot the same state, the evidence keeps one copy.

Since CPT-10.3 the read of one recipe is the port `RecipeAndWhatItHoldsReading`, carried by `RecipesPorts` as `recipe_reading`, its fifth type parameter, so that every reader of a recipe (the window, the journeys' shell, the MCP server, the writes answering it) goes through `read_recipe_inner`. In memory `ReadRecipePorts` answers it with its three reads; on SQLite `RecipeReadAtOneTime` reads it in one `SqliteReadUnit`, in 4 statements however many components the recipe has, through `recipe_and_what_it_holds_in(stores, id)`, which reads only through the stores it is given. A read of several objects inside a transaction is a batch method of the stores (`find_articles_kept_from_deletion`, `nested_recipes_of_components_for_change`), never one statement per object: its `json_each` SQL lives in a helper taking an executor that the pool and the stores share, it has an in-memory implementation and a contract case holding an object not asked for, and its statement count is proven equal for 1 object and for 10 in a test binary of its own with `counted`. A check made on what a read answers (every article asked for is kept, `ingredients_of`) is shared by the pool read and the read in a transaction. The MCP server composes `Writes { purchasing, recipes }` with one assistant actor per session, a context's tools reaching it through `self.recipes()` or `self.purchasing()`, and the inputs several contexts share (`PageInput`, `IdInput`, `QuantityInput`, `quantity_of_input`) live in `answers.rs`. In a tool's arguments the recipe changed is `recipeId` and the one a component nests `nestedRecipeId`, a loss is a decimal text in percent, step times are whole minutes bounded in the schema; a field `null` clears is read with `given`, proven by a final read compared with `read_recipe_inner`. The tests of a context's tools check that context's tools alone (`RECIPES_TOOLS`), their helpers in `tests/mcp_support`.

Since CPT-21.2 no composition holds the station in memory as the truth: every write unit reads `SELECT id FROM station` inside its `BEGIN IMMEDIATE` and records with `ChangeRecorder::entries_on`, the recorder's own station only the fallback of a database that never made one, and a read that answers the station (`about`) reads it at each call. A SQLite file from outside is never opened as it is: it must be a regular file (`is_file`), with the SQLite header, and its copy, made and dropped in `spawn_blocking` like any blocking file work in async code, is opened through a `max_connections(1)` pool in journal mode Delete, foreign keys on, `trusted_schema=OFF` and `cell_size_check=ON`. Its schema is checked before any row is read, in this order: a UTF-8 encoding, no virtual table, a `quick_check` finding no damage (a finding of a constraint alone is left to the copy of the rows), the exact definitions of `export` and `_sqlx_migrations`, then the format, migrations that are the application's first ones by place, version, checksum and success, and every object of `sqlite_schema` compared both ways by (type, name, tbl_name, sql) with a reference made by `MIGRATIONS.run_to`, only `export` left out. Only then is the copy migrated, and a database the migrations alone made takes its rows table by table in foreign-key order, in one transaction. The checked database is attached to one pool connection marked `close_on_drop`, which needs no `DETACH`, and one `BEGIN IMMEDIATE` unit refuses a station with data (until CPT-21.3), replaces `station` only when the file names one (a canonical UUID), and copies every table; the live file is never swapped. A SQLite failure is read by its primary code: CONSTRAINT a row refused, CORRUPT and NOTADB a file that is not SQLite, any other a failure of the database. Migrations run only through `Migrator::run` and `run_to` on a pool, never the hidden `run_direct`. The comparison reads schema text, so the application never runs `ANALYZE` or `PRAGMA optimize`, and an upgrade of sqlx or SQLite passes the test that pins the definitions it compares. The refusals are worded in French in the dialog, ending "Tes données n'ont pas changé.", a name read from the file fitted (`fitted_line_of`) before it is listed; a fixture of an older schema is a `sqlite3 .dump` text the test builds into a file, never regenerated.

Since CPT-07.25 a screen moved to the commands in two parts kept the browser runtime in the stage for the part not yet moved, until the ticket moving the rest removed that option in its own commit, its tests opened with `inTheDesktop: true`, and took over the check of the window that could not be made before (CPT-07.26 did so for the recipe page, and no screen of the stage is split any more). A page reads its object, and any read the core refuses with the same `unknown_…`, through `answerOrError`, that refusal showing its state of unknown and any other refusal or a call not answered its failed state. Two changes sent in turn are proven by holding the first with `answerCommandOnceReleased` and answering the second apart, whose `received` stays empty until the first is released. The helpers that answer a screen share builders of answers (`byCategoryOf`), never a second copy of a shape. A refusal whose data may leave out the object it names has a case for each form, the object named and `data: {}`.

Since CPT-23.11 the button, the field, the radio group and the tabs of `packages/ui` are native elements, roles, states and keys after the Authoring Practices: a radio group goes through `useRadioGroup`, the keys of a group through `roving/roving.ts` (`Walk.Tabs`, automatic activation, or `Walk.Radios`, every arrow, round from end to end), a field's hint and error through `useMessages`, which gives the `aria-describedby` value and their markup, and a ref a screen forwards through `useElementRef`, never a cast; they keep the `data-*` the stylesheets read, and the button keeps `tabIndex={0}`, without which WebKit on macOS with "Keyboard navigation" off leaves it out of Tab. A tab panel is always rendered, `hidden` and empty unless chosen, and a tab gives `aria-controls` only when its panel exists. Biome refuses `@base-ui/react/{button,field,radio,radio-group,tabs}` and those names from the `@base-ui/react` barrel. Every popup goes through `useLayer` (`layer/layer.ts`), taking the trigger and the popup by callback refs, the popup `tabindex="-1"` and portaled into the nearest OverlayLayer, never in place, except the list of the field that proposes (CPT-23.14), rendered after its field, a popup opened from another its sibling, their order the stack of open layers. Escape goes to the topmost layer alone, in the bubble phase, not when already `defaultPrevented`, during a composition (read from `compositionstart` and `compositionend`, never `isComposing`, which Safari reports partly) or when the owner gave no `onEscape`; a press inside any layer opened later counts as inside. A modal layer holds the focus with focus-trap (`isolateSubtrees: 'aria-hidden'`, never `inert`, `escapeDeactivates: false`) and, closed by a press that lands on a control, gives it back to nothing; a layer that is not modal gives the focus back only from inside itself or from the body. The focus goes back to the trigger while it is connected, otherwise to the owner's `focusFallback`, otherwise nowhere, and a trigger gone during placement is reported through `onTriggerGone`. Placement is `@floating-ui/dom` through the CSSOM, `position: fixed` from the first frame with `data-side`, wired in `useLayoutEffect`, every style taken back on close. `pnpm check:scripts` also refuses, in production code, a `biome-ignore` that turns off lint, lint/style, `noRestrictedGlobals`, `noRestrictedImports` or the plugin.

Since CPT-23.4 the lists of Purchasing are asked of the core as it answers them: `list_articles` takes an `ArticleFilter` (`search` as typed, `type` or `null`, and, since CPT-15.13, `without`, the identifier of an article the core leaves out of those kept and counted, or `null`, all three always sent) and answers `ShownArticles`, `list_suppliers` answers `ShownSuppliers`, the order, the filter, every value and every count with its plural written by the core through the kernel's `shown.rs` (`shown_count`, `shown_number`). The screen never sorts, filters, counts or makes a plural, and no catalog key carries a plural for a count the core writes. The local MCP tools keep `list_articles_inner` and `list_suppliers_inner` and their JSON; the screen's shapes come from `list_shown_articles_inner` and `list_shown_suppliers_inner`, which the journeys' shell routes to too. Any list asked again goes through `useAskedListing` (`apps/web/src/listing/asked-listing.ts`) with the one `REST_BEFORE_ASKING`: only typed text rests, a choice asks at once, a late answer is dropped, the last answer stays while asking and on failure, and a failure after the first answer is said in the polite status region with a retry, never by emptying the list. After a write that can change what the core writes or its order (a creation, a rename, a deletion, a change met while a read is under way) the screen reads the list again, and a focus that depends on a line's place waits for that read. Component tests answer `listArticles` with the filter the case sends (`{ search: "", type: null, without: null }` for none) and build their lines with `aShownArticle()` and `aSupplier()`, which write the offers text.

Since CPT-07.23 a read that composes several contexts for the interface is an operation on `CostsPorts`: it reads each context through its own list use cases (`list_expanded_recipes`, `list_articles_with_their_unit_prices`), never their stores, in a number of reads that does not grow with the rows, and computes the rest; when the object asked is unknown it stops before reading the next context. A query parameter of a route becomes an argument of the command, its refusals naming the argument (`search` where the route said `q`), with the route's bounds and messages judged before any read. A value the TypeScript type of an expanded read carries (the category of a recipe among the expanded) is carried by the Rust type of that read rather than read again. `Counted` lives in `tests/costs_support`, and a test of the reads across contexts counts each context apart. A test-d holding an answer whose member is a union of objects with different keys checks it with `toExtend` each way, and each member with no nested union with `toEqualTypeOf`. The proposals keep the route's raw amounts, quantities and days, which the adder still formats until epic 23 adds the core's written values beside them, with the unit prices and costs of CPT-23.7 and CPT-23.8.

Since CPT-23.5 an answer a screen shows carries every value written by the core: packs (`pack`, `packStartingASentence`, `packShown`), amounts and days, field values, the way and percentage of a difference (`way`, `percent`, "0,0" counting as same), the standings of the prices, and phrases whose noun and verb agree with a count (`recipesUsingIt`); the screen formats, compares, counts and chooses no plural. A number the interface needs only for layout comes as an i32 `drawn*` field the kernel computes (`CalendarDay::days_since_1970`, `Amount::rounded_to_cents`), which the interface only scales. When a screen's answer differs from an MCP tool's, the tool keeps its `*_inner` and its JSON, the screen gets a `*_shown_*` or `*_on_its_page_*` operation, and the Tauri command and the journeys' shell route to the screen's, `journeys_shell.rs` comparing them. A refusal whose text a screen shows carries the written text beside its data as an additive field, held in the bindings type test with `RefusalWrittenOf`. Component-test fixtures give the core's answers as literals (`aShownOffer`, `aShownPrice`, `aShownArticle`) and compute nothing the core computes, no standing, order, format, plural or drawn number, with at least one literal pinned to the value the core's own test asserts so both ends meet; raw builders serve only the answers to writes. What a screen says after a change comes from the core's answer read again; when that read fails or is superseded it still says what was done, from what the write answered, so nothing is done twice.

Since CPT-07.26 the adder of components asks the core for its proposals, the creation of an article and the addition, in turn, and its tests open with `inTheDesktop: true`; two writes that must follow each other are proven by their order in `commandsCalledBy` and by no second write when the first is refused or not answered. A rule the core judges (the shortest search) is not judged again by the screen, the core's refusal of it shown as the screen showed it before (nothing), never as a failure; a bound the core reads with is held by the field's `maxLength`, counted in UTF-16 units as the core counts it. An `invalid_input` from a write is said beside the field `refusedArgument(error.data)` names, and under the form when the form has no field for it. A case proving a late answer dropped waits a frame after its `handedBack()` before checking what the screen shows. Journey screenshots get a prefix of their own when an earlier ticket's evidence already holds screenshots of the same page. The adder's formatting of the proposals' raw amounts moves to the core with CPT-23.9 (its AC5).

Since CPT-23.7 `list_recipes` takes a `RecipeFilter` (`search` as typed, `toComplete`, `categoryId` or `null`, all three always sent) and answers `ShownRecipes` from `list_shown_recipes_inner(&CostsPorts, filter)` in `commands/recipe_list.rs`: the join of the recipes and their costs, the lines in the order of the categories with the recipes in none last, each in the French order, stable over the order Recipes answers, the filter, every count with its plural, the batch, the cost per unit and what it misses (`missingShown`, `null` for a complete cost) and the chips are the core's. The chips and `toCompleteShown` count every recipe whatever the filter, and `keptShown` is `null` when no filter is used, a search of spaces alone being none. The screen keeps its chosen chip as state and sends it as the filter through `useListedRecipes` and `useAskedListing`, says a cost incomplete by `missingShown` and never by counting. The MCP keeps `list_recipes_inner` and its JSON; the window command `list_recipe_costs` is gone, `list_recipe_costs_inner` and `RecipeCosts` serving the Rust tests only. Component tests answer `listRecipes` with `answerTheRecipes(page, every, { filter, lines, keptShown })`, `every` being a whole literal `ShownRecipes`, and compute no count, plural or chip. `FilterChip.count` took a number only for the adder's chips until CPT-23.9 (its AC6) narrowed it to a string, and `shown-batch.ts` went with CPT-23.8.

Since CPT-23.13 the menu is the Authoring Practices' menu button on `useLayer`, not modal: it opens on its first item (Enter, Space, a click, ArrowDown) or its last (ArrowUp), `Walk.Menu` goes round with Home and End, and Escape, Tab and a press outside close it without choosing, the focus back on its button. The select is the select-only combobox: the focus stays on its `<button role="combobox">`, the active option is `aria-activedescendant` marked `data-highlighted`, `Walk.List` stops at the ends, a press in the list prevents `mousedown`, Escape is prevented and stopped (to revisit at CPT-23.12, once the popover is on the layer), and it closes on blur and when disabled; where it leaves the Authoring Practices is said in its evidence. First letters go through `useLetters` in `roving.ts`, searching from the first entry when nothing is chosen and ignoring case and accents. A popup of the layer is a `div.ui-popup-positioner` holding the drawn popup, which `placeAgainst` moves by a `transform` rounded to device pixels and gives `--anchor-width` and `--available-height`, all taken back on close; `useLayer` takes `onPlaced`, called once the popup is first placed, and anything measured inside the popup is measured there and never before (the select reveals its active option there by `getBoundingClientRect`, rounded up, never `scrollIntoView` with options). `onTriggerGone` is told once per opening, and a non-modal popup closed by a press on nothing gives the focus back after the press. Menu entries and select options mark a keyboard focus with `data-focus-visible`, in a rule kept apart from any `:focus-visible` one, since Safari 13.1 drops a whole selector list holding a selector it does not know. Biome refuses `@base-ui/react/menu`, `@base-ui/react/select` and those names from the barrel.

Since CPT-23.6 a Purchasing write takes names, sizes, weights, amounts and notes exactly as typed, and the core trims, reads and refuses them: a blank weight in a change or a blank note means none, a blank number or amount is refused as `empty`, and the length of a number is counted once trimmed. A refusal of typed text carries `reason` (a `TypedRefusal`) on the argument path of its field (`packSize.value` for a text not read, `packSize` for a domain refusal), and the screen chooses its catalog text by field and reason, `empty` saying missing, never parsing or checking typed text; only a choice, such as the supplier, is checked on the screen, and a field holds the core's raw bound as its `maxLength` (`typed-lengths.ts`). A refusal names one field, the first the core refuses (an open question). `TypedQuantity` keeps the MCP schema name `QuantityInput`, so the tools' inputs do not change and their errors only gain fields. The core writes counts, the agreement with a count and the joins in French (`offersShown`, `removalShown`, `usesShown`, the kernel's `joined_in_french`), which the catalog takes as variables with no `_one` or `_other` and no `Intl`, and says which conversions an article can hold and the unit its quantities are typed in (`conversions`, `referenceUnit`).

Since CPT-23.8 the recipe page shows what the core answers on `RecipeOnItsPage` and `RecipeCostOnItsPage`: the yield, the batch, the count of components, each line's quantity, unit and loss, the total and the cost per unit with their at least (`totalShown` written whole, `atLeastShown` apart before a cost per unit, on the tiles of the list too), the shares naming the bar (`sharesShown`), each missing article's notice with its reason and paths joined in French (`saidShown`), and in a refusal the names of the recipes holding it (`usesShown`). Minus and plus are a nudge, so that a step stays the recipe's: the screen sends `nudge_component_quantity` with `down` or `up`, `fine_down` or `fine_up` with Option held, never a computed quantity, the core answers the line and `canNudgeDown`, nudges of one line are sent one after the other, a down queued behind one that reached the floor is dropped and never sent to be refused, and the focus moves to plus only when minus still holds it. After an addition or a removal the page reads the recipe again beside its cost and counts nothing, a later read winning over an earlier one and a failed read said in the section; a change or a nudge keeps the line the core answered. The parts of a bar come as the kernel's `drawn_bar` strings, placed as written on a viewBox of 100, where the points of a curve come as i32 `drawn*` numbers (CPT-23.5): both are for layout only. `RecipeOnItsPage` answered no steps until CPT-07.9 added `steps` and `stepTotals` written by the core. Component fixtures give the count, the shares, the at least and the missing notices as written literals.

Since CPT-05.2 the example data is loaded by `load-example-data`, a binary behind the feature `example-data` that no release turns on, run as `pnpm example-data <absolute folder>`. It writes only through the use cases: each object takes the identifier the set gives it through a generator given the identifiers of the objects one use case writes, in the order it draws them (a fixed charge then its first amount, a sale then each packaging), so a write that does not draw them all fails, every entry is by `Actor::System { name: "example-data" }`, and its time is `ShellTime::starting(Some(set.today), ..)`. A tool that writes into a data folder decides before it opens it for writing: the release's own folder is refused, found through `own_data_folder` and `data_folder(Build::Release, ..)`, `Database::held_in` reads the schema and what the database holds without creating, migrating or changing it, data at another schema is refused, a folder holding the set is left as it is, any other data is refused naming each object by its glossary word, and only an empty folder or an empty database is opened with `Database::open`. `held_data` and `held_in` read in one transaction, counting the entries and reading every other table by its `id`, apart from `station`, `_sqlx_migrations` and SQLite's own tables, so a data table added later carries an `id`. The decision and the writes are not one transaction: the loader runs on a folder no application, MCP server or other loader has open, and a set loaded half way is refused with the advice to delete the folder and load again. The app crate's tests reach a feature the release never turns on through the crate's dev-dependency on itself, never through a build of the product. Order inside an aggregate is compared by each line's place, never by sorting the lines. A crate binary other than `comptoir`, such as `comptoir-mcp`, is not bundled by `tauri build` and reaches the bundle only through `bundle.externalBin` (CPT-20.2). Since CPT-27.20 it writes the forecast of the set too, the use cases of the forecast taking each identifier in their request and drawing none, and takes two options before the folder: `--without-forecast` leaves the forecast out, `--without-vat` makes the venue not subject to VAT once the whole set is written, so that the prices the invoices gave stay excluding tax; the check of what a folder holds follows the options.

Since CPT-09.6 the Activité page shows what `list_changes` and `list_actors` answer: a person actor carries `nameShown` written by the core, "Ce poste" for the station the database keeps and, since CPT-33 of the acceptance of 0.3.0-rc.2, a station an import brought by the day of that import ("Import du 20 déc.", "(2)" for the second of a day, "Données importées" when the day is unknown), written by `ImportedStationNames` of `journal.rs` from the table `imported_station` (migration 0039), which each import fills inside its unit and `Journal::ports` reads with the station at each call, the badge "Poste" drawn from the kind alone, one chip per station keyed by its whole identifier. The journal reads the station the database keeps at each call (`Journal::ports().await`, through `SqliteReadUnit::kept_station`), so an import that changes the station is answered without a restart; the station `Journal::on` is given is only the fallback for a database that keeps none, and `JournalPorts.station` is the value the operations compare against. Words naming an object of a context are written by that context's command, not by the kernel's `shown.rs`, which writes the kernel's own values. No actor of kind account is said: the schema refuses one. What the page still wrote itself (the count of the changes added, the heading of a step, the closing period, the fallback of a name) went with CPT-23.10.

Since CPT-08.6 the material cost and the example data have no TypeScript: `packages/profitability`, `packages/example-data` and the server's routes of the costs and the proposals are removed, and their rules sit under "Core", written for the crates, the composition of the app crate and its commands and MCP tools, naming no route and no TypeScript package. Each context ported after it moved its paragraphs from "Server" to "Core" the same way, until CPT-05.11 removed that section. A removal ships with a search for the names removed outside `docs/`, recorded in the evidence with its exit 1 and shown to catch a leftover on the base of the branch; `git grep -E` patterns are written without `\b`, which macOS lacks, a path ending with a class such as `([^a-zA-Z0-9_-]|$)`. In the same commit the type tests that held a command to a removed route went with it, the contract of the HTTP client was regenerated while there was one (until CPT-05.9), the removed package leaves `.paddock/architecture.yaml`, and a Rust comment naming a removed TypeScript file says "removed in CPT-NN.M".

Since CPT-23.9 the writes of Recipes send what was typed: `create_recipe` and `change_recipe` take the name, the yield as a `TypedQuantity` and its noun, `add_component` and `change_component` the quantity, the note and the loss as decimal text (a blank note or loss removes it, a loss of 100 or more is refused `not_below_a_hundred`), the categories their names; the commands read them with the readers of `commands/input.rs`, which the MCP tools share, passing their texts through. A form is refused on its first field in the order the form shows them (a recipe: the name, the yield's quantity, its noun; a line: the note, the loss, the quantity), the operations judging the texts before they read a number. The screen picks the text of a refusal by the field and the `reason` alone (`empty` the catalog's missing text, any other its refused text), a text field carries the `maxLength` of the longest text the core reads (`apps/web/src/typed-lengths.ts`, shared by Purchasing and Recipes), and an empty field is sent and refused rather than kept back. The adder checks a dose with `check_component_quantity` (the domain's `judged_quantity`, shared with `Component::define`) before it creates an article, so nothing is created for a dose that does not read. A line carries its article `type` or its nested recipe's `categoryId` and its badge is drawn from those alone; `list_component_proposals` answers `unitPriceShown`, `costPerUnitShown` with its at least written inline, `units`, and the counts `everyShown`, `recipesShown`, `ingredientsShown` and `proposalsShown`, so the adder formats and counts nothing; the kernel's `AT_LEAST` is the one "au moins". The window command `list_recipes_by_category` is removed, the page reading only `list_categories`. Still on the screen and owed to later tickets: the adder's filter by chip and the join of `saidOf`.

Since CPT-08.3 the journeys of the cost run on the example data: a journey that reads it takes `test` and `expect` of `apps/web/e2e/testing/example-data.ts`, whose `exampleStation` gives it a station of its own (`startTheShell(.., { loader, day })` on a fresh folder of the system's temporary folder, `load-example-data` run on it before the shell starts, the clock on the set's today with `--day`), stopped and its folder removed when the journey ends. Since CPT-27.20 a journey asks the set without its forecast or its venue not subject to VAT with `test.use({ exampleForecast: false })` and `test.use({ exampleVat: false })`, given to the loader as its options (`startTheShell(.., { loader, day, options })`); both are true by default. A journey never shares written data with another; the other journeys keep the setup's empty station. A journey's expected figures are literals computed by hand in the evidence and read as the core writes them, a whole phrase such as "0,19 € par pièce"; a change a rounded figure per unit can hide is also read on the batch, and a write's date is checked to prove the clock. Journeys have 60 s each, their station's setup included.

Since CPT-21.3 an import onto a station that has data replaces it. The file is checked first (`CheckedExport::of`), then `Database::held_counts` counts in one statement the articles, the recipes and the entries, whether any data table holds a row and the number of the last entry; `HeldCounts` is not `HeldData` of CPT-05.2, which reads every row. An empty station imports without a question (`into_empty`), and the station takes the file's identifier. A station with data is asked first, in an alert the core writes (`replacing_asked` with `shown_count` and `joined_in_french`, counting "modification" for an entry) and shown with rfd directly, "Annuler" first so it is the default, which confirms only on a press of "Remplacer": any other answer of rfd cancels, since the dialog plugin maps a plain cancel to the second button. One import runs at a time (`OneImportAtATime`). Confirmed, `replacing` checks the last entry, keeps a copy by `VACUUM INTO` into a hidden owner-only partial, `sync_all`ed and renamed without overwriting to `comptoir.db.bak-import-<day at the station>` (then `-2`, `-3`), the folder flushed; a copy is never replaced and the application never removes one, except the copy it just made when the unit then refuses. The unit is one `BEGIN IMMEDIATE`: it refuses with `ChangedMeanwhile` if the last entry moved since the count, drops the triggers of the tables kept for good (`change_entry` and, since CPT-16.10, `request`, whose triggers refuse that a row is removed), deletes the data in reverse order of the foreign keys keeping the `station` row (a station with data and no row is refused), empties `sqlite_sequence`, inserts the file's rows in order and creates the triggers again from the checked database; any failure rolls it all back, schema included. An import into an empty station drops and creates them again the same way, as it replaces the venue the core made and its entries. A test holds that every trigger the migrations make is on one of the tables kept for good, so that a migration adding a trigger on another table teaches the import of it (`kept_tables!` in `import.rs`). After an import `sqlite_sequence` follows the file, so the next entry is numbered after the file's last, and a `before` cursor kept from before the import pages through the imported journal.

Since CPT-23.12 the confirmation dialog and the popover are built on the layer of `packages/ui` (`useLayer`), and Biome refuses Base UI's `AlertDialog`, `Dialog`, `Popover` and `CSPProvider`. The dialog is the alert dialog of the Authoring Practices with `isModal`: `role="alertdialog"`, `aria-modal="true"`, named by its title and described by its sentence, the focus first on the least destructive action, closed by Escape and its cancel, never by a press beside it. A modal layer holds the page from scrolling (`scroll-hold.ts`: `overflow: hidden` on the root and a window's scrollbar made up by `padding-right` on the body, the last holder restoring both exactly), never with `scrollbar-gutter`, `overscroll-behavior` or `inert`; a press while a modal layer opened after another is open never closes the one below. The popover is a layer that is not modal, with `isFocusMovedIn`: the focus moves in only once it is placed (Safari 13.1 has no `focus({preventScroll})`), to `initialFocus`, else the first tabbable, else the first focusable; its trigger says `aria-expanded` and, while open, `aria-controls`; Escape, a press outside, a focus that lands outside it and its trigger, or its trigger gone close it. `Placement.anchoring` is `Window` (fixed, the default) or `Page` (absolute) and `roomFromTheEdge` defaults to 8; a popup keeps those its references were drawn with (the popover Page and 5, the menu and the select Window and 8), and `placeAgainst` sets `--available-width` beside `--anchor-width` and `--available-height`. A handler that takes Escape calls `preventDefault` only when it uses the key, and never stops it, since the layer ignores an Escape already taken. A fixture counter tells how many times something happened by counting from its previous value.

Since CPT-07.9 the steps are on the recipe page. The window writes them through `add_step`, `change_step`, `move_step` and `remove_step` on `*_on_its_page_inner` operations that take typed text and answer the steps renumbered (`StepsOnItsPage`); the MCP keeps `*_inner`, its whole minutes and its JSON. Adding takes the text alone; a time is typed in whole minutes from 1 to 43200, read by `typed_number`, a blank removing it, refused `not_a_number`, `ambiguous`, `not_above_zero` or `not_a_duration`, and an appliance without its time, or a time without its appliance, is refused `empty` on the field missing. The core writes each step's `number`, each time as `{value, shown}` through the kernel's `shown_duration` ("45 min", "1 h 05", plain spaces as `shown_minutes`), and the sentence of `stepTotals` (joined with commas, totals of zero left out, "d'" before a vowel but not before y, `null` when there is nothing); the appliance is written as typed. The screen never sums, numbers or formats a step; it judges only the edges of a keyboard move, as the category picker does. A step's text holds `LONGEST_STEP_TEXT` (2080) and its appliance `LONGEST_NAME`, in `apps/web/src/typed-lengths.ts`. After a keyboard move the handle takes the focus back as soon as the core's steps are shown, before the re-read; after a removal the focus goes, once the core has answered, to the next step's remove button, else the previous one's, else the adder; the live region says a repeated text again. Each write and its re-read run in one `useInTurn`.

Since CPT-07.27 Recipes has no TypeScript: `packages/recipes` with its migrations, the server's routes of the recipes, the steps and the categories and their tests are removed, and the rules of Recipes sit under "Core", written for the crate, the SQLite tables and the commands, the write lock of SQLite (`BEGIN IMMEDIATE`) in place of PostgreSQL's locks. A context's TypeScript goes with everything the server composed from it: its ports leave `createApplication`, its uses leave the composition (the uses of an article were then its offers alone on the Node side), its kinds leave the journal's namings, and the error codes it alone answered leave `error.ts`; a server test that crossed into it keeps its cases on what remains, and the type tests holding commands to its routes go with them. A fictional fixture naming a removed package takes another fictional name, so the search for the removed names stays empty outside `docs/`. The kernel's helpers a removal leaves unused stay until CPT-05.9.

Since CPT-23.10 the Activité page shows the journal as the core writes it: `list_shown_changes` answers a `ShownJournalPage` whose days carry the heading the core wrote (`headingShown`) and `continued` when a page ended inside them, read with `day_followed` in the page's one read, and whose `addedShown` is the count of the changes added, written with its plural. Each change carries the key `said` that chooses its text in the catalog (`activity.said.<said>.<action>`), its names (`namesShown`, "sans nom" when it gave none) and its detail written whole (`detailShown`) with the labels of its fields, its period, and the kernel's `shown_percentage`, whose sign follows a space that never breaks. The screen only splices a continued day onto the one it shows; it formats nothing, and `journaled-values.ts`, `shown-quantity.ts` and `shown-numbers.ts` are gone. The raw `list_changes_inner` stays for the tests and the local MCP server. The labels of the fields are written in Rust for the journal and in the catalog for the pages that edit them, and the journal's minutes stay written by `shown_minutes` while the steps use `shown_duration`.

Since CPT-16.16 the journal is read by write: `list_changes` answers one `ListedChange` per write, fifty a page, told by its lead (`JournalWrite::subject`), the entry whose identifier names the write: the use case names it with `Entries::record_lead` wherever it records it among the others (the recipe created from a photo after its new articles, the object a deletion deletes after its components, steps, offers, amounts or packagings, the article a merge deletes after the offers it moved, the packaging chosen after those it replaces), and a write that names none, older ones included, is told by its first entry, with the other objects of the write counted by kind (`JournalWrite::others_by_kind`) and every entry of the write with the names its object had then, for the inspector. The port reads them with `latest_writes`, one statement on SQLite that walks the journal back on its rowid one entry at a time and stops past the last write asked, so a page reads the entries of its writes and no more; the domain groups them again (`JournalWrite::of_the_latest`) by the identifier of the write, or, for an entry written before writes were kept, by its time, its station and its actor with recording numbers that follow each other. The mark of the next page is the first entry of the page's last write. An actor counts its writes (`ActorWithItsWrites`), each entry compared with the one recorded before it. `ShownJournalChange` gains `write`, the identifier of the write, and its `detailShown` closes with the others counted (`4 composants, 2 étapes.`, `others_shown` in `journal_said.rs`); a write of one entry is said word for word as that entry was. The raw `JournalChange` gains `write` and `entries`.

Since CPT-16.19 the journal is searched: `ListChangesRequest` and `JournalQuery` take a `search` beside the actor, a text that folds to nothing searching nothing, and only the writes one of whose entries names an object, at that entry, by a name that holds the text folded (`folded_for_a_search`, as the lists fold) come, whole, fifty a page, the actor's alone when one is given. The names are those of the journal (`ObjectNamings`), never of the live tables, so a component of a recipe named by its article is found by the article's name, and an object renamed since by its old name in the writes made under it. A search reads the whole journal's naming values once (`ChangeJournalReading::naming_values`, one statement on SQLite that scans the journal once, the list of the fields that name read once and materialized, 0.3 s for 200,000 entries), judges every entry's names in the core, then asks `latest_writes` with `holding`, the recording numbers found: the walk of CPT-16.16 counts only the writes that hold one, the list read once into an index, so with a search it reads back to the last write found rather than stopping past the last write asked, which a rare name can take to the start of the journal; the page is named from the first read. A searched page is two statements whatever the journal holds, where a plain one is the page and one per level of names.

Since CPT-16.4 Activité shows the requests to validate on top of the journal. `RequestsToValidate` (`apps/web/src/activity/requests-to-validate.tsx`) reads `list_requests` and draws "À valider", its meta the core's `waitingShown`, over a `List` with `isAccent` of `RequestRow`s (`packages/ui`, in the gallery as `request-row/rows`): the badge of who asks, the sentence and the detail as the core writes them (`verbShown`, `objectShown`, `detailShown`), then "Refuser" and "Valider", small buttons described by the sentence. One answer is sent at a time (`accept_request`, `refuse_request` through `sent`), the others disabled meanwhile; a request decided keeps both answers disabled until the requests read again no longer hold it, a failed read included. A refusal shows the core's `said` alone, never `message`, in an alert on the row (said again when it comes again); every refusal of an answer has one (`unknown_request`, `no_longer_waiting`, `changed_since`, `not_an_assistant`, `not_a_person`, and `operation_refused`, which keeps the operation's refusal in `refused` whatever its kind, `database` and `invalid_input` included; only a failure of the stores passes as it is, and the row says the answer was not sent). After an answer the screen reads again the requests, the actors and the sidebar, at once, through `useReadTheSidebarAgain` (`apps/web/src/shell/sidebar-read.ts`), which the shell provides so the pill of Activité (`Sidebar` entries take `pill`, the core's `requestsShown`, none at "0") follows; once decided, the journal too. `accept_request` and `refuse_request` answer the write of the decision (`RequestDecisionWritten`), and the focus then goes to the line that has that `write` when it heads the journal read again, else to the same answer of the next request (else the previous), else to the heading "À valider", else to the first day's heading, waiting for both reads so a row removed never strands it, and only while the focus is on the decided row, in "À valider" or nowhere. The toolbar's subtitle is the core's `countShown` while requests wait, else "Ce qui a changé, du plus récent au plus ancien" when the journal has changes, else "Aucune modification"; the empty state shows only once the requests are read and none waits. The journal follows `useDataChanged` (`useActivity`): it reads again as many changes as it shows, page after page, for the actor and the search chosen, what shows kept meanwhile and on a failure, a stale read dropped and asking for no further page; a read again waits for the next changes being read, and the next changes asked during one are read after it. `SearchField` takes `width` (`SearchFieldWidth`: `Medium` 220 by default, `Wide` 232 for Recettes, `Narrow` 160 for Activité) in place of `isWide`.

Since CPT-23.14 the field that proposes (`ProposalField` of `packages/ui`) is a combobox written by hand to the ARIA pattern, on `useLayer`: the focus stays in the field, the arrows move the active proposal round the list (`Walk.Proposals` of `roving.ts`), Enter or a press chooses and closes, Escape closes then empties and is taken only when it does something, the keys are left alone while a text is composed, and an answer that arrives after the focus left opens nothing. Its list is the one layer rendered in place, right after its field, so that the reading order stays the field's; every other layer stays out of place. The proposal reached is brought into view in its list and in the window by `reveal.ts`, which reads the root element's `scroll-padding`. Base UI is gone from the workspace, and Biome refuses `@base-ui/**` everywhere, component tests included.

Since CPT-06.20 Purchasing has no TypeScript: `packages/purchasing`, the server's routes of the articles, suppliers, offers and prices with their schemas and tests, and the error codes only they answered are removed, and the rules of Purchasing sit under "Core", written for the crate `comptoir-purchasing`, its SQLite tables and the commands. Until CPT-05.9 a server test whose cases crossed into a removed context recorded its entries directly in the journal, and a type the window used after its context left TypeScript came from `bindings.ts`, never from the contract of the HTTP client; the fictional context of the architecture fixtures is `orders`.

Since CPT-07.12 every removal of the window goes through `usePendingRemovals`, held by one `PendingRemovalsProvider` above every route: it hides the thing by its id behind a banner without a time. Since the acceptance of 0.2.0-rc.1 (decisions.md, "A deletion written at once, undone from the journal") a `Removal` is sent at once (`send`), and Annuler sends its `undo`, which asks the core for `undo_deletion` (`undoneOrSaid` of `removal/undo-deletion.ts`) and reads again what came back before it answers; closing the banner, another removal or leaving the page sends nothing. What is removed stays hidden while the core has not answered, and while it is removed; it shows again once the core refused the removal or brought it back. A failure of either is said where the banner was, and a list reads itself again once the core answered a removal or an undo (`sentCount`, `useReadAfterARemoval`). What came back takes the focus once it is drawn (`focusWhenBack`), tried each frame for a moment, since a list reads itself again after the undo. A write that must see the removals and the undos first, as Dupliquer does, awaits `flush()`. A screen only hides what is pending; the counts, numbers and costs stay the core's until it answered. A `Banner` without a time takes no clock, and a moved step is judged on the steps shown, mapped back to the core's position.

Since CPT-23.15 `apps/web` names nothing of `@comptoir/kernel`, in its manifest or in any file of production or of test, journeys included: `pnpm check:scripts` refuses such a line (`named @comptoir/kernel`), reading the files git holds or would add. The screens' clock was the application's own until CPT-05.9 removed it with its last use; test builders write ratios as the core answers them, in lowest terms (`aRatio`, `aQuantity`), never parsed, and `main.tsx` starts from a function, without a top-level await. The allowlist of the scripts is empty; CPT-23.18 removes it.

Since CPT-07.7 a screen that prints keeps its printed page beside it, hidden on screen, drawn out of sight and laid out in explicit pages by the interface, each page with its band and its foot: WebKit repeats neither a table header nor a fixed element, and Tauri prints the webview with no margin. The `@media print` rules of the frame (`frame.css` of `packages/ui`, and `shell.css` for the skip link) hide the frame of the shell (sidebar, toolbar, inspector, skip link, padding) for any page, by design, and `page.css` makes the paper white. A journey reads a print through `printedPages` (pdf.js in the browser, with no margin, as the window prints), keeps `<screen>-<state>-light-a4.png` and checks that it fits on `Paper.SmallestOfTheWindow`. The window's capability holds the commands of the bindings, `core:webview:allow-print` and, since CPT-25.6, `core:window:allow-start-dragging` (the toolbar and the top of the sidebar move the window, its title bar an overlay), which `tests/codegen.rs` enforces, and `Imprimer` shows only where the core says the system prints (macOS 11 and later).

Since CPT-05.9 there is no Node server, no PostgreSQL and no TypeScript of a context or of the kernel: the interface reaches the core through the commands alone, in one runtime, the desktop's, which the journeys install through their shell, and it has no HTTP client, session, sign-in or venue. The stage installs its stand-in for the IPC on every page and answers commands alone, and `.paddock/architecture.yaml` lists no context and no shared package. A search for removed names writes `/api/` as the start of a route, `(^|[^a-zA-Z0-9_.-])/api/`, since the folder `apps/web/src/api/` and `@tauri-apps/api` stay. CPT-05.11 rewrote the sections it left describing the server.

Since CPT-23.16 the stylesheets of `packages/ui` use nothing Safari 13.1 lacks, and the allowlist holds no entry of theirs. A flex gap is a margin on the children, taken back on a container that wraps, or a grid of one column with `row-gap`; a margin beside a text goes on the icon or badge next to it, and a `<button>` is never a grid, since old WebKit puts its children in an inner block. A colour mix is a token of its own in `tokens.css`. A focus ring is `.ui-keys-focus .x:focus`, the class set on the root by `showFocusRingsFromKeys` on a key (a modifier alone excepted) and cleared on every mouse press, a text control ringing on plain `:focus`. A control that grows with its text shares its grid cell with a hidden copy drawn from `content: attr(data-copy)`, never sized by a script. A positioned wrapper or a late layout can change the anti-aliasing elsewhere on the page, so the screenshots are compared before one is kept.

Since CPT-23.17 no stylesheet uses anything Safari 13.1 lacks, and the allowlist of the stylesheets is empty. A row that wraps takes half margins on `> :nth-child(n)`, a row that does not on `> :not(:first-child)`, so that they outweigh the `margin: 0` of `packages/ui`, whose CSS comes after the screens'. A box that takes focus or draws a background keeps its size: the margins go on a line inside it, which it holds with `flow-root`, or come out of its padding. A state that `:has()` read is a class or a data attribute the component sets; the shell marks the root with `shell-root`, which keeps `scroll-padding-bottom` on the root element. The window's height is `100vh`, set by no script. A long word breaks with `word-break: break-word`.

Since CPT-23.18 `pnpm check:bundle`, part of `pnpm check`, builds `apps/web` with Vite into `node_modules/.comptoir/bundle/` and reads what ships, dependencies included: every `.js` and `.mjs` file with `es-check` (its API, `checkBrowser` on the root browserslist with `checkFeatures`, no cache, each path escaped with `fast-glob`'s `escapePath` since es-check reads it as a pattern), every `.css` file with `findUnsupported` of the check of the stylesheets, never a second reader, and every page, where a `<style>` block or a `<script>` without `src` is a finding (the CSP refuses them anyway). A finding is one line, the file from the root and the feature (`BigInt (safari 13.1 requires 14)`), and the bundle is kept for reading; a pass prints nothing and removes it. `es-check` names a method of an instance only on a receiver it sees (`[a].at(-1)`, not `list.at(-1)`), so our code stays held by `tsconfig.safari.json` and what a dependency calls is left to Bram's check on the Intel Mac. The checks of CPT-23.1 and CPT-23.2 have no allowlist and print each finding as its file, line and message; any finding fails them. `src-tauri/tauri.conf.json` sets `bundle.macOS.minimumSystemVersion` to `"10.13"`, which the bundler writes as `LSMinimumSystemVersion`.

Since CPT-18.5 a pushed tag `vX.Y.Z` or `vX.Y.Z-rc.N` runs `.github/workflows/release.yml`, described in [`releasing.md`](releasing.md): the job `release` checks the tag, the commit (on `main`, its CI on `main` green) and the presence of each set of secrets before anything is built, `build-macos` builds the universal application with no secret, variable, token or environment, `attach` checks its sha256 and attaches it with its sums and an attestation, and `publish` makes the release public. The release's scripts are Ranch's, in `scripts/` as `.mjs` and `.sh` that import Node.js built-ins only, since the jobs around the build run them on a fresh Node 24 that installs nothing; they read the product name and the app crate from `tauri.conf.json` and `Cargo.toml`, never write them. Their tests are `node --test` suites beside them (`scripts/*.test.mjs`, run by `pnpm check:release`, part of `pnpm check`), against stand-ins of `gh` and of the system's tools, never GitHub. `scripts/workflows.test.mjs` holds every workflow to the pins of `scripts/fixtures/action-pins.mjs`, checkouts without credentials, no `${{ }}` inside a script and read-only permissions at the top, and `scripts/release-workflow.test.mjs` holds `release.yml` to its own rules, each rule with a mutation it must catch: an action added or bumped in any workflow is pinned there first, and a rule changed with the workflow keeps its mutation.

Since CPT-18.6 the release signs on its own job, `sign-macos`, between the build and the attachment: a fresh `macos-15` runner of the environment `release` that installs nothing and runs only `scripts/ci-keychain.sh`, `scripts/sign-macos.mjs` and the system's tools, the only job besides `release` that names the environment, and the only one that binds a secret's value, each only in the steps that use it (`APPLE_SIGNING_IDENTITY` in two). It checks the packed application against the build's sha256 before it unpacks it and before any key is on the runner, imports the certificate into a temporary keychain with its key non-extractable, usable without a prompt by `codesign` and Apple-signed tools (the partition list `apple-tool:`, `apple:`, `codesign:`), and every password on the standard input of `security`, writes the App Store Connect key as a `0600` file, signs inside out with the Developer ID, the hardened runtime and a secure timestamp, notarizes and staples the application and then the DMG it makes with `hdiutil`, checks Gatekeeper's verdict and the team of every signature, and removes the keychain and the key files in a last step that always runs. Without the Apple set the application is signed ad hoc and the DMG unsigned, which a warning and the release notes say. The DMG is what ships, checked by `attach` against the signing job's sha256. A change to these scripts keeps their tests against stand-ins (`scripts/ci-keychain.test.mjs`, `scripts/sign-macos.test.mjs`), which never reach a keychain or Apple, and a change to the signing job keeps the rules of `scripts/release-workflow.test.mjs` with their mutations; what only a real tag proves is listed in `docs/tickets/18-desktop-shell-release/evidence/18.6.md`.

Since CPT-25.26 the window has a dark appearance (decisions.md, "The redesign on Prune A, lot 12", P-1 and P-9). `tokens.css` holds the dark values under `@media screen and (prefers-color-scheme: dark)` on the root, unless `[data-theme="light"]` forces the light ones, and again under `[data-theme="dark"]`, which the gallery and the tests force a theme with; paper always takes the light ones. The page says `color-scheme: light dark` in its `index.html`. `checkAndKeepScreenIn` of `@comptoir/browser-testing` checks and keeps every screen, of the journeys and of the component tests, in light then in dark. The setting Automatique, Clair, Sombre is a preference of the station kept by the shell in `appearance` of the folder of the data, beside `comptoir.db` and outside it, never journaled, exported nor imported (`src-tauri/src/appearance.rs`); the shell reads it at start and applies it app-wide with `AppHandle::set_theme` before the window is made, the webview's `prefers-color-scheme` following, and the ground of the window (`backgroundColor`, the `--bg` of each theme) follows the theme then and on every `ThemeChanged`. The commands `read_appearance` and `choose_appearance` answer the setting and apply a choice at once. On macOS 10.13, which has no dark appearance, the setting is not choosable (`choosable: false`) and the window follows the system, light.

Since CPT-14.8 the parts a cost counts and the channel last chosen are preferences of the station too, kept by the shell in `counted-parts` (a JSON object of `labour`, `energy` and `workshop`, each `true` or `false`, since 0.2.0-rc.2) and `channel` (an identifier) of the folder of the data, never journaled, exported nor imported (`src-tauri/src/station_preferences.rs`); a channel the core no longer lists reads as none. The file `labour` of 0.2.0-rc.1 (`included` or `left_out`) is read while `counted-parts` is absent, `left_out` as labour off and the two other parts on, and removed once the parts are chosen; with neither file every part is counted. The commands `read_station_preferences`, `choose_counted_parts` and `choose_channel` answer them as kept and say the channel in Présentation ("Marge sur le canal ›", `desktop::show_presentation`). Since the acceptance of M2 the parts are chosen in Réglages alone, pane Général, which `capabilities/settings.json` grants `choose_counted_parts` to: the shell then tells the main window (`STATION_PREFERENCES_CHANGED_EVENT`, `desktop::tell_the_preferences_changed`), which reads the preferences again. The frame of the main window reads them once it shows and gives them to its screens (`useStationPreferences` of `apps/web/src/profitability/station-preferences.tsx`); a screen that shows a cost asks the core again with the parts counted they give whenever they change. The stage of the component tests answers `read_station_preferences` to every screen as a station that never touched them.

Since CPT-12.6 the sidebar shows Rentabilité between Achats and Activité, its entries Canaux, Établissement and Appareils (`apps/web/src/profitability/profitability-entries.tsx`) under it while one is current, and the name of the venue under "Comptoir": the frame reads it from `read_sidebar` (`venueName`) once it shows and again each time the data changes, and the foot of the printed sheet from `read_recipe_sheet`. The stage of the component tests answers `read_sidebar` to every screen as a venue without a name and nothing counted, unless the test answers it.

Since CPT-18.7 the release ships the update archive and publishes its feed when the environment `release` holds the updater set (`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`, all or nothing in `scripts/release-preflight.mjs`, which gives `updates=on|off`). `src-tauri/tauri.conf.json` holds `plugins.updater`, Bram's public key and the endpoint `https://github.com/Bramvanosta/Comptoir/releases/download/update-feed/latest.json`, and keeps `bundle.createUpdaterArtifacts` false: no build makes or signs an archive, no build job holds the key. The job `sign-macos` makes `Comptoir.app.tar.gz` from the stapled application (`scripts/sign-macos.mjs --updater-archive`, `/usr/bin/tar`) and signs it in a step of its own with `scripts/minisign.mjs`, Ranch's minisign in Node.js built-ins, which refuses a key other than the `pubkey` of `tauri.conf.json` or a wrong password before it writes the `.sig` and verifies its own signature; the key lives in a `0600` file for that one command. The signing job's artifact is the DMG, the archive and its `.sig` with their `SHA256SUMS-macos.txt`, whose sha256 `attach` checks before each file; `scripts/attach-release.sh` keeps an archive the feed already serves. `scripts/set-version.mjs` switches a pre-release build to `rc.json`, and the job `publish`, once the release is public, runs `scripts/publish-update.mjs`, which rebuilds the feeds of the fixed release `update-feed` (`rc.json` for every tag, `latest.json` for a release, never moved back) with the universal archive under `darwin-aarch64` and `darwin-x86_64`. The public key in `tauri.conf.json` is the one every installed copy trusts: it changes only with a decision of Bram's, and a test fails if it stops being his (`scripts/minisign.test.mjs`); the tests sign with a throwaway pair of their own in `scripts/fixtures/minisign/`, and `scripts/publish-update.test.mjs` runs the publication against an in-memory GitHub. What only a real tag proves is listed in `docs/tickets/18-desktop-shell-release/evidence/18.7.md`.

Since CPT-18.8 the application updates itself from that feed, in the module `updates` of the app crate, after Ranch's `commands/updater.rs` and `core/app_bundle.rs`. The core decides and its tests hold it without Tauri: the port `Updater` (the feed's newest release, the archive downloaded with its signature verified, the install) has the plugin `tauri-plugin-updater` behind it in `updates/shell.rs` (feature `desktop`) and `updates::testing::UpdaterStandIn` in the tests; the plugin answers the feed's release whatever its version (`version_comparator(|_, _| true)`) and `check_for_update` compares it with the running version as semantic versions. `install_update` refuses before anything is downloaded a bundle on a read-only volume or under App Translocation (`RunningPlace::read_only`), and installs an archive only once the updater verified its signature; each refusal is a kind of `UpdateRefusal`, said in its dialog by a fixed sentence (`reason`), what the updater said going to the standard error alone (`detail`). Since CPT-25.29 they run in the background (`UpdatesInBackground`, kept by the shell as `DesktopUpdates`): at start, once the window is made, `at_start` reads the feed when "Rechercher automatiquement" is on (`automatic-update-check` of the folder of the data) and no check ended that day at the station with the running version as the newest (`last-update-check`), never in a development build, and downloads an update found without a dialog; it is installed when the application quits (`RunEvent::Exit`), or at once from the card at the foot of the sidebar, the pane Mises à jour of Réglages or the window of the notes (`restart_to_update`). The windows read where the updates stand through their commands (`read_updates`, `read_update_ready`, `check_for_updates`, `choose_automatic_update_check`, `open_update_notes`, `close_update_notes`) and again at each event `comptoir:updates` the shell sends them. After the install a detached shell (`Relaunch`) waits for this process to be gone, from the kernel and from LaunchServices, then opens the same bundle, so the application comes back under its Dock tile; Tauri's `restart` only when that cannot be handed over. The updater's client trusts the roots of `webpki-root-certs` alone (`tls_certs_only`): reqwest otherwise verifies through rustls-platform-verifier, which calls `SecTrustEvaluateWithError`, absent from macOS 10.13, whose lazily bound call would end the application at its first update check on High Sierra; the release checks on the real bundle that the x86_64 slice binds it lazily, never at load, which would stop the application from starting there (`build-macos`, "Check that High Sierra binds nothing it lacks at load"). An API of macOS that a dependency calls is checked against 10.13 in the same way. The read of the feed times out after 30 seconds and the download after 10 minutes, with no progress shown. What only a real update proves is listed in `docs/tickets/18-desktop-shell-release/evidence/18.8.md`.

Since Recette rc.5 K each reading by AI is kept (decisions.md, the cost of the readings by Anthropic, 2026-12-05). `claude-api` answers a message with its `usage` (`Answered`), also when its answer is a failure (declined, cut, no JSON), and none for an error of the API or an API not reached; `Price::cost_of` gives a usage's cost in millionths of a dollar, a whole number. The price of the model sits beside its name, `READING_PRICE` beside `READING_MODEL` in `src/assistant/sheet_reading.rs`, with the page of Anthropic it was read from and the day; a price changed there costs the later readings alone, since each keeps the cost computed at its moment. `comptoir-assistant` holds the reading (`AiReading`), the port `ReadingLedger` (in memory in its `testing`, on SQLite as `SqliteReadingLedger`, both passing `testing::contract`), `keep_reading`, `readings_of_the_month`, which asks the ledger for the last 33 days and keeps those whose day at the station (`StationTime`) is in the month of today there, and `readings_of_the_last_twelve_months`, which asks for the last 374 days and counts them in the twelve months at the station that end with today's, always twelve. The table `ai_reading` (migration 0019) has no entry of the journal, since no person edits a reading, and an export carries it as every table; its rows make a station hold data for an import. The command `read_readings_of_the_month`, of the window Réglages alone, answers the row "Dépenses de lecture par IA" written (`Décembre : environ 0,52 $, 4 lectures, la dernière hier à 11:38`) and the figures, then its twelve months (acceptance of 0.3.0-rc.3, CPT-38), each with its name, its sentence and its bar drawn on a bar of 100 against the month that cost the most, and their total (`environ 3,10 $ sur 12 mois, 23 lectures`). The calls of an assistant through the MCP server are no readings of Comptoir: its own account pays them.

## The export file

An export (`Database::export` of `comptoir-sqlite`, the item "Exporter les données" of the
application's menu) is a SQLite database, offered as `Comptoir <day at the station>.comptoir`.
It is made by `VACUUM INTO` on the database in use: every table, the change journal, `station`,
`_sqlx_migrations` (the migrations it was written at, with their checksums) and
`sqlite_sequence`, as one read transaction sees them, so a unit of another connection is in it
whole or not at all. It is in the mode of a rollback journal, one file with nothing beside it,
readable by its owner alone (0600). It holds one table more, which no migration creates and the
database never holds:

```sql
CREATE TABLE export (
  only_row INTEGER PRIMARY KEY CHECK (only_row = 1),
  format INTEGER NOT NULL,              -- the version of this format: 1
  application_version TEXT NOT NULL,    -- the version of Comptoir that wrote it
  exported_at TEXT NOT NULL,            -- the time of the clock, UTC, RFC 3339 with nine digits
  station_id TEXT                       -- the station of the copy's table `station`, or null
) STRICT
```

The station is read from the copy's own table `station`, in the transaction that writes the row,
so the row names the station the copy holds, and the export never takes the lock of writing. The
station is made at the first reading of `about`: a database exported before it holds no station,
and its row holds null.

The copy is written beside the destination under a hidden name (`.<name>.<random>.partial`),
created empty and owner-only before `VACUUM INTO` fills it; the table `export` is written into it
in one transaction with `synchronous` at FULL and `fullfsync`, then the copy is renamed over the
destination and the folder flushed (`sync_all`), as the backup of a schema is. On any failure
before the rename the temporary file is removed and the destination is left as it was. The
database file and its journal (`comptoir.db`, `-wal`, `-shm`, `-journal`) are refused as a
destination, the folders compared once resolved and the names whatever their case. The dialog of
a failure says why by the kind of the system's error (a folder that no longer exists, a refusal,
a name too long, a disk full), never its message, which names the temporary file and goes to the
standard error.
A file is an export of format 1 when it holds this table with this one row; what an import
accepts of it is said under "Since CPT-21.2".

## Working on this repository

The feature workflow by hand, taken from the Paddock method on 2026-11-30: nine phases,
run by Claude Code sessions. One ticket, one
branch, one pull request to `main`, merged by squash once CI passed (decisions of 2026-12-03,
"Pushing to main"; from 2026-12-02 to the public repository, tickets were pushed to `main`
without a pull request).

1. **Ready**: the ticket is on `main`, its dependencies merged, its criteria each with
   a named test. A ticket that is not ready is fixed first, in a `Tickets:` commit.
2. **Workspace**: a worktree per ticket, never development in the main checkout, branch
   named after the id (`cpt-12.1-list-pending`, an example).
3. **Plan**: the lead session, on the strongest model, reads the ticket and the code
   and writes one brief per step in the session's folder, each naming the rule packs it
   includes (implementation: testing, clean-code; plan and its critique:
   clean-architecture, ddd). For a ticket that touches the domain's core or a lot of
   code, an adversarial critique of the plan by a fresh session before any code.
4. **Development**: each step in a fresh session with docs/briefs/common.md and its
   step brief; one commit per step; what a step needs comes from files, never from an
   earlier conversation.
5. **Checks**: `pnpm check` rerun by the lead, its exit code read, not the executor's
   account of it; `pnpm check:e2e` once on the last step.
6. **Review**: sized. Two independent reviews (rules and structure; regressions and
   tests) when the ticket touches money, data loss, security or the core of the domain,
   or exceeds about 300 lines; one combined review otherwise. A reviewer is never a fork
   of the author. The reviewer's brief is docs/briefs/review.md.
7. **Fixes**: each finding fixed in a fresh session with a regression test seen failing
   first, one commit per finding, and a search for the same family elsewhere in the
   repository. A finding the lead disputes goes to Bram.
8. **Local checks and push**: the branch is rebased on `origin/main`, then `pnpm check`
   (which ends with `pnpm check:rust`) is rerun with its exit code read, and, after
   `git fetch --tags`, `pnpm check:migrations origin/main`, which fails when a shipped migration
   changed; `pnpm check:component`, `pnpm check:desktop` and `pnpm check:e2e` run locally when
   the ticket touches them.
   All green, the branch is pushed and opened as a pull request to `main`, titled
   `CPT-NN.M: what changes`.
9. **CI and merge**: CI runs on the pull request; a red job is fixed on the branch. Once
   `check`, `component` and `desktop` passed, the pull request is merged by squash, the
   commit titled as the pull request; the ruleset of `main` refuses the merge before. An
   interface change carries its screenshots beside the mockup, compared before merging.
   Autonomy is `autonomous`: Claude merges once every check passes and collects the human
   tests for the milestone's acceptance. Then the worktree and the branch are removed.

A `fix` ticket starts with a test seen failing and may be created on its own branch with
its fix; the review, the validation and the push stay.

## Moving to Paddock later

The tickets keep Paddock's format, so the project can move to Paddock with the tickets as
they are. Keep the format exact: a ticket the check of Paddock would refuse is a ticket to
convert later.
