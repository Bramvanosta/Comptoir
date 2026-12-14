# Decisions

Every decision Bram takes, dated. One section per date, one bullet per decision, with the question id when it came from a lot and Bram's words when they carry the reason. Never rewritten: a later decision supersedes an earlier one by citing it.

## 2026-11-30

- The project is built with the Paddock method, its workflow run by hand, so that it plugs in without conversion. Bram: "On va développer avec l'outil Paddock [...]."
- Margins are the first feature, not the only one. Bram: "Pour l'instant c'est la seule fonctionnalité que j'ai en tête, mais il y en aura d'autres donc faut prévoir l'app comme ça. Pas juste pour les marges."
- The costs must cover what the margin tool Bram tried leaves out. Bram: "manque coûts main d'oeuvre, électricité, charges loyer, etc". The competitor analysis behind it stays in the private archive (see "The public repository").
- Working name: Comptoir. Ticket prefix: `CPT`, never changed. The folder of the repository keeps its name for now.
- Stack: TypeScript, pnpm, React, Vitest, Playwright. The rest of the technical base (processes, storage, monorepo, CI, deployment) is framed in lot 2.
- Autonomy: autonomous. Claude merges a ticket once every check passes and collects the human tests for the acceptance of the milestone.

### Lot 1: course, scope and method

Answered on the decision board, then two points settled in the conversation (Q-101 with Q-102, and the comment of Q-105).

- Q-101: the first usable version is the recipe sheets at full cost; the forecast comes after, built on those costs.
- Q-102: the first forecast is prepared outside the tool. Bram, asked which order to keep: "Dossier fait hors de l'outil". The order of Q-101 stands and no milestone carries a deadline.
- Q-103: two accounts with the same rights, the pastry chef and Bram. One venue, no roles.
- Q-104: a web application, usable on a computer, a tablet and a phone. The screens of figures are designed for the computer, the technical sheet for the tablet or the phone. No installed application.
- Q-105: labour reaches a recipe through the working time of its steps, at the target hourly rate. Bram: "toujours en optionnel", which he made precise: typing a time on a step is never required, and the cost and the margin can be shown with or without labour. The global check of hours against a working week, which Claude recommended, is not kept.
- Q-106: rent and the other fixed charges reach a recipe as an hourly cost of the workshop: the fixed charges of the month divided by the planned production hours, each recipe carrying its share for the time it takes.
- Q-107: energy is computed per step for the main appliances (power of the appliance, duration of the step, price of the kWh); the rest goes into the fixed charges.
- Q-108: a price and a margin per channel from the start. Bram: "oui, tout ce qui est embalage etc doit être traité aussi": the costs proper to a channel, packaging first, are counted.
- Q-109: invoice reading comes in the milestone after the first; prices are typed by hand first. This supersedes its sorting "first" in the catalog discussion of the same day.
- Q-110: the MCP connector reads and writes from the first milestone. Claude recommended reading first; Bram chose both.
- Q-111: the product is not a till, not an accounting tool, not ordering from the table, not an automatic price for made-to-order cakes, not a stock kept in real time, not staff planning or payroll.

### Lot 2: technical base

Answered on the decision board on 2026-11-30, no point to discuss.

- Q-201: the application runs on a server of Bram's (VPS), in a Docker image.
- Q-202: one Node server serves the API, the web interface and the MCP connector.
- Q-203: PostgreSQL. Bram: "dans docker". Claude recommended SQLite; Bram chose PostgreSQL, run as a container next to the application.
- Q-204: tables, plus a journal of changes: who (either account or the assistant), what, when, the value before and after.
- Q-205: a light ORM. Claude recommended typed SQL without an ORM; Bram chose the ORM. The library is presented in the PR that adds it.
- Q-206: the interface is a React application built with Vite that calls the API; the server is a light HTTP framework with a published API contract. The interface and the connector are two clients of the same use cases.
- Q-207: sign-in by e-mail and password. Claude recommended passkeys; Bram chose the password.
- Q-208: the assistant signs in to the connector through OAuth, each person authorising their assistant from their account. What assistants accept is checked against their official documentation before building.
- Q-209: a write by the assistant is applied at once, journaled and undoable, except deletions and bulk changes, which are validated in the application.
- Q-210: no offline mode; a connection is required and the technical sheet prints.
- Q-211: a pnpm workspace of applications and packages, without Turborepo at the start.
- Q-212: plain CSS with design tokens.
- Q-213: a private GitHub repository now, CI and deployment from the foundations: M0 ends on an empty page deployed at its real address, with React and Playwright installed and a first end-to-end test.

### Lot 3: domain

Answered on the decision board on 2026-11-30, no point to discuss. Bram followed every recommendation.

- Q-301: three business contexts: Recipes (sheets, steps, yields), Purchasing (articles, suppliers, offers, prices), Profitability (charges, appliances, hourly rates, channels, selling prices, full cost and margin). Accounts and sign-in are a context apart. The forecast will be a fourth business context when its time comes.
- Q-302: a preparation is a recipe like any other: one notion of recipe, which can enter another recipe and is sold or not.
- Q-303: recipes nest without a depth limit; a recipe that contains itself, directly or not, is refused.
- Q-304: a step holds a text, a working time and, when needed, an appliance with its duration and a resting time. Every time is optional. Working time gives labour, the appliance and its duration give energy, resting time is shown on the sheet and not costed.
- Q-305: the times of a recipe are those of a reference batch, the one of its yield. The cost per piece is the cost of that batch.
- Q-306: losses are the real yield of the recipe plus an optional loss percentage per ingredient. Unsold pieces belong to the forecast.
- Q-307: an ingredient has several offers (a supplier, a packaging, a price); one is marked as the one used for the computation.
- Q-308: every purchase price is dated and the old ones are kept, from the first milestone. The cost uses the latest price.
- Q-309: the target hourly rate and the production hours per week are typed for the venue, with their date of change. No rate per recipe.
- Q-310: the costs proper to a channel are packaging articles per recipe and per channel, bought and priced like ingredients, plus an optional flat amount per piece on the channel. The fixed costs of a market belong to the forecast.
- Q-311: VAT is handled from the start: prices typed including tax, a rate per recipe and per channel, the margin computed excluding tax. The venue can be set without VAT. The tool receives the rates and decides none.
- Q-312: the exact words: "marge" in euros, "taux de marque" as a percentage of the price excluding tax. The "taux de marge" on cost is not shown.
- Q-313: resold articles are in the model from the start: a bought article can be sold as it is. What is sold is a recipe or an article.
- Q-314: units are mass, volume and piece, with a conversion per ingredient when needed.
- Q-315: the domain's words are in English in the code; the glossary gives the French word of the interface.
- Q-316: the supplier report of the first milestone holds the comparison of offers for one ingredient, the evolution of a supplier's prices and the list of what is bought from each supplier. Real spending per supplier comes with invoice reading.

### Lot 4: screens and mockups

Answered on the decision board on 2026-11-30, no point to discuss.

- Q-401: the screens of the first milestone are the nine proposed: sign-in, list of recipes, recipe page, articles and offers, suppliers and supplier report, channels, settings of the venue, Activity, account and connected assistants.
- Q-402: navigation by moment of work: Recipes, Purchasing, Profitability, plus Activity.
- Q-403: the home screen is the list of recipes, with what needs attention on top: recipes under their target margin rate and recipes whose cost is incomplete.
- Q-404: the recipe page has two modes: the technical sheet to read, and editing with the cost beside it.
- Q-405: the full cost is always shown broken down, with a switch for labour.
- Q-406: channels are side by side on the recipe page; lists show one channel at a time, with a selector.
- Q-407: an incomplete recipe shows its cost, marked incomplete, with the list of what is missing.
- Q-408: a recipe is typed in a table, line by line at the keyboard, with a search of the article; an unknown article is created on the spot.
- Q-409: the technical sheet goes to paper through the browser's print, with a layout made for paper and without the costs.
- Q-410: mockups are HTML files in the repository, shown to Bram on a private page.
- Q-411: Bram validates the screens.
- Q-412: Bram chooses the visual direction on two or three directions mocked up on the home screen and the recipe page.
- Q-413: a light theme only. Reversed on 2026-12-04: the redesign on Prune A brings the dark appearance ("The redesign on Prune A, lot 12", P-1).
- Q-414: a package of components of our own, on accessible unstyled primitives from a recognised library, presented in the PR that adds it.
- Q-415: the texts of the interface are in French only, in a catalog of texts.
- Q-416: the writes of the assistant are controlled on the Activity page: requests to validate on top, then the journal with undo.

### Visual direction

- Q-412, settled in the conversation on the mockups: direction J "Carte" in its plum palette. Bram: "J, prune". It takes Toby's principle (a side navigation, one card per recipe grouped by category, a bar with a tick at the target, a large margin rate coloured by its state) with our own type and colours. The reference is [`../mockups/directions.html`](../mockups/directions.html).

### Lot 5: tests, evidence and definition of done

Answered on the decision board on 2026-11-30, no point to discuss. Bram followed every recommendation.

- Q-501: the cost computation is proven by readable reference cases computed by hand, fictional recipes whose expected cost is written line by line in a file Bram can check, plus property tests on general rules.
- Q-502: the PostgreSQL adapters are tested against a real PostgreSQL, locally and in CI; domain and use cases stay in memory.
- Q-503: four end-to-end journeys: signing in; creating a recipe and reading its full cost; changing a purchase price and seeing the cost of recipes change; the assistant writing through the connector, then the write undone in Activity. The paper layout is a screenshot, not a journey.
- Q-504: screenshots are attached to every interface PR as evidence, at computer and phone sizes; a blocking comparison applies to the package of components only.
- Q-505: the MCP connector is tested by a test MCP client calling each tool; a trial with a real assistant is a human test of the milestone's acceptance.
- Q-506: CI blocks on `pnpm check` and the end-to-end journeys, on every PR. No coverage threshold.
- Q-507: the security level is the minimum of an exposed service: passwords hashed by a recognised library, limited sign-in attempts, HTTPS everywhere, security headers, sessions that expire, a dependency audit in CI. No penetration test. This replaces, for Comptoir, the "personal tool" threat model copied from Paddock.
- Q-508: accessibility is checked automatically on every screen, blocking.
- Q-509: one fictional example data set, shared by the mockups, the journeys and development; the reference cases of the computation are part of it.
- Q-510: a daily backup of the database off the server, kept thirty days, restored as a trial at every milestone acceptance. Where it is stored is chosen at the foundations.
- Q-511: a ticket is done when its acceptance criteria hold, its named tests exist and were seen failing once, `pnpm check` and the journeys pass, screenshots are attached for an interface ticket, the words are those of the glossary, the docs it touches are up to date, and the deployed version answers after the merge.

### Lot 6: split into tickets

Answered on the decision board on 2026-11-30, no point to discuss.

- Q-601: the first usable version is delivered in three slices, each usable and accepted by Bram, each with its tools for the assistant. They are the milestones M1 (sign-in, articles, offers, recipes and material cost), M2 (steps, labour, energy, charges, channels, full cost and margins) and M3 (supplier report, Activity with undo and validations). The first usable version is complete at the end of M3.
- Q-602: after it, the forecast first (M4), then invoice reading (M5). This settles the order left open by Q-101 and Q-109.
- Q-603: all the screens of a slice are mocked up and validated by Bram before its tickets are written. The foundations have no screen and start at once.
- Q-604: Bram creates the GitHub repository himself and gives its address. Claude pushes nothing before. The name of the repository and the address of the application are not given yet.
- Q-605: backups go to object storage at a hosting provider. The provider is presented in the ticket that plugs it in.

### After the split

Bram, in the conversation, once the tickets of M0 were written:

- The GitHub repository is https://github.com/Bram-van-Osta/Comptoir.git (Q-604).
- CI runs on the self-hosted runners of the previous repository.
- Hosting is not decided yet. Bram: "on ne le décide pas encore, je veux une image docker en sortie sur github, je déciderai comment déployer plus tard [...]". This supersedes Q-201 (a VPS) and the deployment part of Q-213: M0 ends on a Docker image published on GitHub, not on a page at a real address. It also changes Q-511: a ticket is done when the image built from the merge starts and answers, since no deployed version exists yet. The backups of Q-510 and Q-605 wait for the deployment.

The independent critique of the tickets (docs/framing.md, "After the split") was run the same day by an agent that did not write them. Its mechanical findings are fixed in the tickets; the points that are a choice are framing lot 7.

### Lot 7: after the critique

Answered on the decision board on 2026-11-30, no point to discuss. Bram followed every recommendation.

- Q-701: the skeleton becomes `main`: Claude creates `main` from `setup/skeleton` and pushes it. Tickets start from there, each on its branch and its PR.
- Q-702: the change of password and the removal of an assistant's access come in the first slice, M1, in a minimal account screen.
- Q-703: the page where a person authorises their assistant is mocked up with the screens of the first slice. It is a tenth screen.
- Q-704: in the third slice the assistant reads the supplier report and the journal of changes through the connector.
- Q-705: a navigation entry appears with its first screen: Recipes and Purchasing in M1, Profitability in M2, Activity in M3.

### Steps in the first slice

- Bram, on the mockups of M1, 2026-11-30: "Sur la fiche recette, ne manque-t-il pas les étapes ?", then "Oui, en tranche 1". The steps of a recipe, with their text and their times, enter M1: they are typed with the recipe and read on the technical sheet. The labour and the energy computed from those times stay in M2. This changes the content of the slices of Q-601.

### Mockups of M1

- Bram validated the mockups of the first slice on 2026-11-30: "Validées". The reference is [`../mockups/m1.html`](../mockups/m1.html), in direction J, plum palette, with a colour and an icon per category of recipe and per type of article. What he asked for on the way is in [`product/screens.md`](product/screens.md), "Mockups of M1".
- Kept with that validation, as announced to him before it: a recipe can be duplicated, and a deletion can be undone from a banner shown for a few seconds.
- Settled by the mockups: a recipe card shows the material cost in M1; Purchasing has two tabs, Articles and Suppliers; a supplier is a name and a note; the list of recipes is grouped by category, one category per line, in tiles of one size, with filter chips; the technical sheet and its printed page put the quantities in a narrow column and the method in a wide one; the recipe page in editing has its components and its cost side by side, its steps across the full width, and its actions in a menu beside the mode switch.

### Assumptions of the tickets of M1

Bram, 2026-11-30, on the three assumptions the tickets of M1 made and on the reachability of the connector:

- A forgotten password is recovered by e-mail, sent through Resend. Bram: "on peut envoyer un mail via Resend". This replaces the command on the server that CPT-04.4 proposed.
- The loss on an ingredient: the quantity typed is what goes into the recipe, and the loss is added on top to find what is bought. Bram: "ok".
- Sign-in: a password of twelve characters at least, five failed attempts then a pause of fifteen minutes, a session that ends after thirty days without use. Bram: "ok".
- The application will be reached from the web through a tunnel, so Claude's hosted clients can reach the connector. Bram: "on sera dans un tunnel donc accessible depuis le web".
- The two pages of the password recovery, added to the mockups of M1 (views 1 bis and 1 ter), are validated. Bram: "Ok pour les deux pages".
- Where a password is chosen, its rules are listed under the field and each turns green once it is met. Bram: "on peut mettre des règles de sécurité qui deviennent verts quand ok ?". The three rules, proposed by Claude and confirmed by Bram ("Oui, ces trois"): twelve characters at least, not one of the most common passwords, the two entries alike. No rule on capitals, digits or symbols: length protects more, and such rules push people to predictable patterns.

### Lot 8: after the critique of the tickets of M1

Answered on the decision board on 2026-11-30, no point to discuss. Bram followed every recommendation.

- Q-801: a list of the journal, read only, comes in the first slice: who, what, when, before, after. Undo and validations stay in M3. The entry Activité of the navigation appears with it (Q-705).
- Q-802: a quantity in a unit that does not convert is accepted, and the cost is marked incomplete with what is missing, as for an ingredient without a price.
- Q-803: a category of recipes is created on the spot, from the choice of a recipe's category: a name, a colour, an icon. Renaming and reordering happen in the same place.
- Q-804: a price can be corrected or removed, journaled; an offer, an article or a supplier can be deleted as long as nothing uses it, and otherwise the tool says what uses it.
- Q-805: recovering a password by e-mail removes every assistant of the account; changing one's password from the account screen removes none.
- Q-806: after a new password is chosen through the recovery link, the person is signed in directly.

Claude's calls on the same critique, announced to Bram before he answered and not objected to:

- A deletion in the interface is sent to the server only when its banner closes, eight seconds later; the real undo, from the journal, stays in M3. (Replaced on 2026-12-07 by "A deletion written at once, undone from the journal": the deletion is written at once and "Annuler" undoes it from the journal.)
- Packaging is not a component of a recipe: it belongs to the channels, in M2.
- Failed sign-in attempts are counted for the pair of the e-mail and the address of origin, so that a third party cannot lock an account.
- An assistant's access token lasts one hour and is renewed by a refresh token; an authorisation ends after thirty days without use.
- The first real trial of the connector comes right after its endpoint, with Claude Code on the same machine.
- The name of the venue and the public address of the application are configuration values in M1; the venue becomes an object in M2.
- Claude's call on CPT-05.4, 2026-12-01, replacing "eight seconds later" above: while the undo of its banner is the only way back from a deletion (M1 and M2, until the Activité page of M3), the banner is not timed. It stays until "Annuler" is pressed, it is closed by its close button, the next removal replaces it, or the page is left. Since 2026-12-07 the deletion is written as soon as it is asked, and "Annuler" undoes it from the journal ("A deletion written at once, undone from the journal"). A banner that closed by itself after eight seconds would take the only way back from a person who reads slowly or needs more time to reach it, which WCAG 2.2.1 (Timing Adjustable) refuses. The component keeps an optional time, for a later banner that is not the only way back; that time stops while the pointer is over the banner or the focus inside it.

### Merging

- Bram, 2026-11-30, on the first pull request: "tu peux merger dès que c'est vert. On merge en squash ok ?". A pull request is merged by squash, by Claude, as soon as its checks are green; this is the autonomy already decided, with its way of merging. Until CI exists (CPT-01.3), green means that `pnpm check` passes locally.
- Claude's call on CPT-01.3, 2026-11-30, forced by a fact: GitHub gives neither branch protection nor rulesets to a private repository of the organisation's plan, so "CI blocks" (Q-506) cannot be enforced by GitHub. The gate is the job `check` plus the rule that only a green pull request is merged, kept by whoever merges, as Paddock does. A paid plan would let GitHub enforce it; that is Bram's to decide and blocks nothing.

### Design tokens and the mockups

- Claude's call on CPT-03.2, 2026-11-30, forced by a fact: a mockup is published as one self-contained file, so it cannot import a file of the repository as the ticket's AC3 said. A mockup carries a copy of `packages/ui/src/tokens.css` between two markers, written by `pnpm mockups:tokens`, and `pnpm check` fails when the copy differs or when the mockup declares a token outside it. The values come from `mockups/m1.html`, the screens Bram validated. The ticket's wording is corrected in the same pull request.

### The first journaled writes

- Claude's call on CPT-09.1, 2026-11-30: the two writes of an account that existed before the journal (its creation by the command, the replacement of a weaker password hash at sign-in) are journaled in the same ticket, as a third step, so that Q-204 ("every write is journaled") holds from the first day. Sessions and failed sign-in attempts are not objects of the journal: nobody edits them, and they would fill it with noise.

### Lot 9: the look of the base components

Answered on the decision board on 2026-12-01, with the screenshots of the components and of the sign-in screen. Bram followed every recommendation, with one retouch.

- Q-901: the select stays redrawn, the same on every device.
- Q-902: the states of the buttons the mockup does not draw (hover, pressed, disabled) are kept as derived from the palette.
- Q-903: an invalid field keeps its red border and a short red message under it that says what to do; a hint is a small grey text under the field.
- Q-904: a required field is not marked; an optional one carries "facultatif" beside its label.
- Q-905: the border of the fields and of the secondary buttons is darkened to a contrast of 3 to 1 on white and on the background of the page (`--line-strong`: `#ab8386` instead of `#cbb2b4`); the mockup follows.
- Q-906: the text of a button that takes the whole width is centred.
- Q-907: a number written with a point followed by exactly three digits stays refused as ambiguous (confirms Claude's call on CPT-06.1).
- Q-908: a purchase price counts from its date only: the current price of an offer is the latest one dated today or before, today read in the time zone of the venue; a price dated tomorrow waits. Claude's call with it: the time zone of the venue is a configuration value in M1, as its name is (an IANA name such as `Europe/Paris`), until the venue becomes an object in M2.
- Q-909: the texts of the sign-in screen are kept; while the form is sent, the button shows a spinner, centred, instead of the text "Connexion en cours…" (its accessible name says the sign-in is under way).

### Lot 10: the screens of M2

Answered on the decision board on 2026-12-01, with the screenshots of `mockups/m2.html`. Bram followed every recommendation; the mockup already shows them.

- Q-1001: an appliance has a utilisation, 100 % by default, lowered once it is known (60 % for an oven, for example); the energy of a step is power × duration × utilisation × price of the kWh.
- Q-1002: the share of the workshop is carried by working time only, the same time as the labour; the production hours are hours of work.
- Q-1003: a recipe carries the working time of the bases it contains, pro rata of what it takes of their batch; the page says where each minute comes from.
- Q-1004: the target margin rate is set per channel, with the channel.
- Q-1005: the VAT rate is a default on the channel that a product can change; the model stays one rate per product and per channel, and the tool decides no rate.
- Q-1006: the labour switch applies to every screen and is remembered per account.
- Q-1007: the venue also has its weeks worked per year; the production hours of a month are the hours per week × the weeks worked / 12 (30 h × 46 weeks give 115 h, for example), so the weeks of closure are carried by the hours worked.
- Q-1008: a recipe with no working time at all is marked incomplete ("aucun temps de travail") and comes up in "À regarder"; a step without time does not count.
- Q-1009: the margin rate has two colours, green at the target or above, red under it, plus the amber of an incomplete cost and the grey of a recipe not sold on the channel.
- Q-1010: the fixed charges and the price of the kWh are dated too, with their history; the cost always uses the value of the day.

### Mockups of M2

- Bram validated the mockups of the second slice on 2026-12-01: "Oui, validée". The reference is [`../mockups/m2.html`](../mockups/m2.html), in direction J, plum palette, with the answers of lot 10. The tickets of M2 are written from it (Q-603).
- Claude's calls on the independent critique of the tickets of M2, 2026-12-01, Bram can reverse them: a step keeps a name without an appliance when it matches none, so the steps and the tools of M1 keep working, and creating or renaming an appliance links the steps whose name matches; the name and the time zone of the configuration seed the venue and are required only while no venue exists; the preferences of an account (the labour switch, the channel chosen) are not journaled, as they change no object of the venue; removing a selling price removes the product's packaging and VAT rate on that channel. The choices that are Bram's are framing lot 11.
- Settled by the mockups, beyond lot 10 (the list is in [`product/screens.md`](product/screens.md), "Mockups of M2"): Profitability opens on three tabs, Channels, Venue and Appliances; a tile of the list of recipes keeps its size and gains a bar, the full cost, the price including tax and the margin rate; a recipe to look at stays in its category too; a recipe is sold on a channel when it has a price there, and each channel is a card on its page; a price, a VAT rate and a packaging are changed on the recipe page and on the page of the channel; the minimum price is shown including tax, rounded up to the cent; an incomplete cost reads "au moins" and its margin rate "au plus"; the appliance of a step is chosen among those of the venue, and a name typed in M1 that matches none makes its recipe incomplete; a missing setting of the venue makes every recipe incomplete; a fixed charge is typed per month or per year; the name, the time zone and the VAT of the venue are on the Venue tab, so the venue becomes an object; an article resold as it is costs its purchase price plus the costs of the channel.

### Lot 11: after the critique of the tickets of M2

Answered on the decision board on 2026-12-01. Bram followed six recommendations out of seven; Q-1107 goes the other way, and CPT-13.6 carries it.

- Q-1101: a base on the list of recipes is a recipe sold on no channel whose yield is a mass or a volume; it shows its cost per kilogram, without a bar. No setting is added, and a base given a price becomes a tile like the others.
- Q-1102: in M2 only what counts in pieces is sold: a recipe whose yield is a mass or a volume, or an article dosed in grams, is refused on a channel with the rule named. The rule can be lifted later without breaking anything.
- Q-1103: for a venue not subject to VAT, the screens hide everything about VAT: no VAT column, no price excluding tax, a minimum price without "TTC", and the default VAT rate of a channel is optional.
- Q-1104: the list of recipes opens on the channel last chosen, remembered per account, or else the first created; without any channel, the tiles keep their cost and a note invites to create one.
- Q-1105: emptying the price of a product on a channel takes it off that channel, with the undo banner; deleting a channel or an appliance waits for M3.
- Q-1106: without labour, a missing target hourly rate no longer makes a cost incomplete; the cost without labour is complete when nothing else is missing.
- Q-1107: a duplicated recipe takes the selling prices, the VAT rates of its own and the packaging of the original, on each channel (against Claude's recommendation, which was a copy sold nowhere). CPT-07.10 is unchanged, as M1 has no prices; CPT-13.6 extends the duplication once prices, rates and packaging exist.

### Amounts and quantities written as text

- Claude's call on CPT-06.1, 2026-12-01: an amount or a quantity written with a point followed by exactly three digits is refused as ambiguous rather than read as a decimal or as a thousand; the decimal separator of the application is the comma. Bram confirmed it in lot 9 (Q-907).

### The ingredients of a recipe

- Claude's call on CPT-07.1, 2026-12-01: any article that is not packaging can be a component of a recipe, an article resold as it is included, since the glossary defines an ingredient by its use and not by its type. The noun of a piece of a yield ("parts") has no interface word yet: it is chosen with the mockup of the recipe sheet. Bram can reverse it.
- Claude's call on CPT-07.1, 2026-12-01, after the review of its pull request: an article does not become packaging while a recipe uses it as a component, since the recipe would then hold what it refuses to take; the change is refused with the recipes named, as a deletion names what uses the article, and the offers of the article do not prevent it. Bram can reverse it.

### Nested recipes

- Claude's call on CPT-07.2, 2026-12-01: the quantity of a nested recipe is in a unit of the dimension of that recipe's yield, and the yield of a recipe other recipes hold does not change dimension while they hold it. Bram can reverse it.
- Claude's call on CPT-07.2, 2026-12-01, after the review of its pull request: the expanded read of a recipe answers each recipe once, the recipe read first then every recipe it contains, a nested recipe named by its identifier. It is no longer unbounded: its size is bounded by the number of recipes below the recipe read, never by the number of paths that lead to them. Bram can reverse it.

### Categories of recipes

- Claude's call on CPT-07.4, 2026-12-01: a category takes one of the five category colours of the palette, renamed by their colour (amber, gold, copper, rose, lavender) rather than after the example categories; the two other dots of the mockup's picker are the colours of the types of articles and stay theirs, so a category is never mistaken for a type. Its icon is one of the eight the mockup offers. Bram can reverse it.

### The tabs of Purchasing

- Claude's call on CPT-06.5, 2026-12-01: the tab Fournisseurs comes with the screen of the suppliers (CPT-06.6), as an entry of the navigation comes with the first screen of its area; until then the screen of Purchasing shows the articles without tabs, rather than a tab whose panel would be empty. Bram can reverse it.

### The tile of an incomplete recipe

- Claude's call on CPT-07.5, 2026-12-01: an incomplete recipe's tile shows, under its cost, a short visible line of what is missing ("1 ingrédient sans prix"), beside the corner badge the mockup draws, whose reason the mockup gave only on hover: a sighted person reads it without a mouse. Bram can reverse it.

### The screen of the suppliers

- Claude's call on CPT-06.6, 2026-12-02, where the screen leaves the mockup (view 7): the name and the note of the supplier selected are edited in place, each committed when the person presses Enter (Control or Command with Enter for the note) or leaves the field, without the mockup's "Enregistrer" button, as on the page of an article and of a recipe; the note is a text of several lines, as a supplier's note may hold line breaks, and a line of the list shows them; the panel of the supplier selected carries a button that deletes it, which the mockup does not draw, since a supplier without an offer can be deleted (Q-804). Bram can reverse it.

### A desktop application

Decided by Bram in the conversation of 2026-12-02, after a discussion of the options (Tauri, React Native, Electron; a core in Rust or in TypeScript). It replaces the choices of 2026-11-30 on the device, the accounts, the hosting, the processes, the database, the sign-in, the connector's sign-in and the offline use; [`options.md`](options.md) holds the new state.

- Comptoir is a macOS application, offline, installed on one station. Several stations are planned: what is stored from the first version allows a later synchronisation.
- The application is built with Tauri 2, on the model of Bram's application Ranch: the React interface stays, the core is rewritten in Rust (domain, use cases and adapters as crates), and the data is in SQLite on the station. Option A of the discussion, chosen over a core kept in TypeScript (in the webview or in a Node sidecar): a native mobile application, later and offline too, needs the same core on the device, and a Rust library can be embedded in it.
- No account and no sign-in in the first version. The change journal keeps its actors: the person at the station, the system, an assistant.
- The data is saved by a manual export, read back by an import.
- The application is signed and notarized with Bram's Apple account, delivered as a DMG, and updated by signed updates, as Ranch is.
- The assistant reaches the application through a local MCP server delivered with it, as Ranch's `ranch-mcp`, instead of a connector signed in by OAuth.
- Later, a synchronisation server can be set in the application: the same core in a server mode, deployed by whoever runs it, so the application is distributed without running a service. Authentication exists only between the application and that server. No lock for now: the last write wins.
- Later still, a native mobile application, offline, with the same core and the same synchronisation.
- The TypeScript code already merged (contexts, server, web application) becomes the specification of the port: each context is ported with its tests rewritten in Rust, then its TypeScript code is removed. The screens and their tests stay.
- Name and logo: a session of mockups, as was done for Ranch, before the first release.

### Name and logo

Decided by Bram on 2026-12-02 after the session of mockups (`mockups/brand.html`): the name stays Comptoir, and the logo is concept 4, "Le ticket": a counter receipt with lines of costs and the total in raspberry, on the plum tile, with its versions redrawn on the 32 px and 16 px grids. The bundle identifier is `com.bramvanosta.comptoir`, which Bram accepted with the plan of the desktop application. The search of the session found the name crowded (a known tea brand and restaurant software use the word); Bram keeps it.

### Pushing to main

Decided by Bram on 2026-12-02, to go faster: a ticket no longer goes through a pull request. It is checked locally (rebased on `origin/main`, `pnpm check` and the checks it touches, exit codes read), squashed into one commit and pushed to `main`; the review stays, run locally before the push. CI runs on every push to `main` as a safety net, and a red run is fixed before anything else. The repository is private on the free plan, so nothing protects `main`; the ruleset comes with the public repository.

Decided by Bram on 2026-12-03: once the work is on the `main` of the new public repository, a change reaches `main` only through a pull request again, under the ruleset of Ranch (a pull request required, the checks of `ci.yml` passing, no force push, no deletion). Pushing to `main` directly ends there.

Claude's call on 2026-12-03, applying the decision above in the new repository: a ticket is developed on its branch as before, checked locally, then opened as a pull request to `main`; Claude merges it by squash, with the commit title `CPT-NN.M: what changes`, once the jobs `check`, `component` and `desktop` of `ci.yml` passed, which the ruleset "Main" requires. This is the autonomy of 2026-11-30 and "Merging" with GitHub now enforcing the gate that the private repository could not ("Merging", Claude's call on CPT-01.3). [`engineering.md`](engineering.md), "Working on this repository", describes the flow.

### The public repository

Decided by Bram on 2026-12-02. Comptoir becomes public like Ranch and Retake, under the account `Bramvanosta` beside them, and only once the work is done: a README written for a stranger as clean as Ranch's, every private piece of content checked out of the repository, and nothing private left in the history (the framing among others). The macOS runner runs only for a release. Before that, CI leaves the self-hosted runners of the previous repository for GitHub's hosted ones, since a public repository would run the code of a fork's pull request on them.

Decided by Bram on 2026-12-03: the public repository is a new one under his own account `Bramvanosta`, not the organisation `Bram-van-Osta`, and it starts from one fresh commit on `main`, without the history, as Ranch did. The current repository `Bram-van-Osta/Comptoir` is archived once the new one holds the work. Going public is the start of the release work (CPT-18.5 to CPT-18.8): CI and the release run there.

Decided by Bram on 2026-12-03, answering the two questions left open by the decision above:

- The public repository holds everything of the old repository except `framing/`, the decision board and its answers, which stays in the old private repository `Bram-van-Osta/Comptoir`. Bram archives that repository himself, later, with no date: it is not a step before going live. The decision log, the tickets and the analyses are public. [`framing.md`](framing.md) says where the board lives.
- The licence is MIT, as Ranch: `LICENSE` ("Copyright (c) 2026 Bram van Osta"), `"license": "MIT"` in every `package.json` of the workspace, and `license = "MIT"` in the workspace of `src-tauri/Cargo.toml`, inherited by every crate.

Claude's call on 2026-12-03, for the public repository: every job of `ci.yml` runs on GitHub's hosted runners (`ubuntu-24.04`) instead of the self-hosted runners of the previous repository, which belong to the old organisation and must never run the pull requests of a public repository, which may come from a fork. `ci.yml` runs on every pull request and every push to `main`, a new push to a pull request cancelling the run before it, as Ranch's. The names of its jobs, `check`, `component` and `desktop`, are the required status checks of the ruleset of `main` and stay stable. The steps Bram and Claude take to go live are in [`tickets/18-desktop-shell-release/public-repository.md`](tickets/18-desktop-shell-release/public-repository.md).

Decided by Bram on 2026-12-03: the personal facts are removed from the repository before it is published, and the competitor analysis of 2026-11-30 stays in the private archive beside `framing/`, which supersedes "the analyses are public" for that one analysis.

### No more Docker image

Claude's call in CPT-18.9, 2026-12-02, following "A desktop application"; Bram can reverse it. Nothing is deployed from a merge any more, so Q-511 loses its last clause (the image built from the merge starts and answers): a ticket is done when its criteria hold, its named tests were seen failing, the checks are green, its screenshots are attached for an interface ticket, its words are those of the glossary and its docs are up to date. Q-507 becomes the security level of a desktop application, written in options.md ("Security level") and in docs/engineering.md ("Proportion"). CI runs on every push to `main` only, with the jobs `check`, `component` and `desktop`; the workflow that checked the titles of pull requests goes with them.

### The menu bar in French

Decided by Bram on 2026-12-02, asked when CPT-21.1 put "Exporter les données…" in Tauri's default menu, which is in English: the menu bar is entirely in French, built explicitly (Fichier, Édition, Présentation, Fenêtre, Aide), its items found by their ids (CPT-18.10).

### The tickets of the port of M1

Claude's calls on writing the tickets of M1 for the Rust core, 2026-12-02; Bram can reverse each.

- A command keeps the shape of the route it replaces (its fields, the tags of its unions, a ratio as two texts), and a refusal crosses as the typed error of the commands with its kind (the route's code), its message and its data, so that a screen changes its calls and not its logic (CPT-06.16).
- A write unit on SQLite begins with `BEGIN IMMEDIATE` under a busy timeout, so the units of the application and of the MCP server follow each other; the row and advisory locks of PostgreSQL are not ported, their contract tests becoming two units on two connections (CPT-06.14). SQLite defers no unique constraint, so a move of places never holds two rows on one place (CPT-07.20).
- Until the venue is an object (CPT-12.5, M2), today at the venue is the day at the station in the system's time zone, behind a port of the station's time in the kernel, whose adapter on chrono's `Local` lives in the app crate alone, the feature `clock` named there only and the rest held clock-free by the dependency rules (CPT-06.13); the desktop frame shows no name of the venue, and the printed sheet has the date alone at its foot (CPT-07.7).
- The journeys stay in Playwright and run on the Rust core through a shell for tests alone, `comptoir-journeys`, which serves the built interface and the commands over the loopback, never shipped, since Tauri's WebDriver does not reach a macOS application; the sign-in journey goes (CPT-05.7, CPT-05.10).
- The example data becomes a Rust crate that only tests and tools use, its reference cases moving with it; its loader is a binary the release never builds, which loads into a folder it is given (CPT-05.8, CPT-05.2).
- The TypeScript goes in the order the Node server composes it: the material cost with the proposals of a component and the example data, then Recipes, then Purchasing, then the server, PostgreSQL, the HTTP client and the sign-in (CPT-08.6, CPT-07.27, CPT-06.20, CPT-05.9). The kernel's TypeScript stays where the interface uses it.
- On the Activité page the person at this station is said "Ce poste", with the badge "Poste", a default Bram validates on a mockup before CPT-09.6 starts (docs/questions.md); an actor's key is `person:<station>`, `assistant:<station>:<name>` or `system:<name>` (CPT-09.4, CPT-09.6).
- The local MCP server uses rmcp 3.11.0, the latest release published two weeks before, where Ranch pins 1.6.0. Its tools take amounts and quantities as the decimal texts a person types and answer them rounded to the cent beside the exact ratio; a refusal is a result marked as an error with its kind; `destructiveHint` is true for a tool that changes an existing object, as the specification means it, where CPT-10.2 written for the web said false for every write. CPT-10.2 and CPT-10.3 are rewritten in their epic, and the trial with a real assistant moves to CPT-20.2, where Claude Desktop is configured by hand from the documentation.
- The export is a SQLite file made by `VACUUM INTO` with a table of its format; the import rebuilds a database from the application's migrations and copies the rows it knows into it, refuses anything else, then copies those rows into the live database in one unit begun with `BEGIN IMMEDIATE` on a connection the checked file is attached to, never swapping the file, so nothing restarts and the MCP server need not stop; it replaces the station's data (never merges), after a confirmation and a copy kept when the station has data; a restore into an empty station adopts the file's station identifier, an import onto a station that has data keeps its own (CPT-21.2, CPT-21.3); in M1 both are items of the application's menu (epic 21).
- An application that quits with the banner of an undo open sends nothing: the thing stays (CPT-07.12). (Since 2026-12-07 the deletion is written when it is asked, so an application that quits with its banner open leaves it deleted: "A deletion written at once, undone from the journal".)

### The supported Macs

Decided by Bram on 2026-12-02. An Intel Mac on macOS 10.13 High Sierra must stay supported beside the Macs with Apple Silicon; Bram wants both supported, the Apple Silicon version on the latest techniques, and one interface for both if possible. It replaces "Apple Silicon only (`aarch64-apple-darwin`)" of epic 18, which held while the Macs with Apple Silicon were the only ones supported.

- Comptoir runs on the Macs with Apple Silicon and on an Intel Mac on macOS 10.13 High Sierra. It is one application built universal (`universal-apple-darwin`), its `bundle.macOS.minimumSystemVersion` at 10.13. Rust builds `x86_64-apple-darwin` for macOS 10.12 and later since Rust 1.74, `aarch64-apple-darwin` for macOS 11 and later ([platform support](https://doc.rust-lang.org/rustc/platform-support/apple-darwin.html), [the announcement](https://blog.rust-lang.org/2023/09/25/Increasing-Apple-Version-Requirements/)); 10.13 is Tauri 2's default minimum.
- One interface for both. Tauri draws it in the system's WKWebView ([webview versions](https://v2.tauri.app/reference/webview-versions/)), which gets no update of WebKit once Apple stops updating that macOS: on High Sierra it is the WebKit of Safari 13.1.2 (July 2020), when the Safari update is installed, and of Safari 11.1.2 otherwise. The interface's build targets the WebKit of Safari 13.1, the minimum the station must have; Safari 11.1.2 is not supported, so the Intel Mac must have the Safari 13.1.2 update. Vite's default target, `baseline-widely-available`, resolves to Safari 16.4, so the interface as built today is not guaranteed to run there. A mechanical check refuses the CSS and the JavaScript that target lacks (CPT-18.11).
- What a newer macOS offers (native features, window materials) is used by the native shell when the running macOS has it, behind a check of the version, never by a second interface. Some Tauri APIs need a newer macOS (printing a webview needs macOS 11, for example): the shell offers them only where the system has them.
- The assistant needs a macOS its client supports: Claude Desktop asks for macOS 13 or later ([Claude's help](https://support.claude.com/en/articles/10065433)), the ChatGPT app for macOS 14 or later ([OpenAI's help](https://help.openai.com/en/articles/9395554)). The assistant is not available on the High Sierra Mac; the application works there without it. ChatGPT on the web reaches only remote MCP servers over HTTPS ([OpenAI's help](https://help.openai.com/en/articles/12584461)), not the local `comptoir-mcp` (CPT-20.1): it reaches Comptoir with the synchronisation server ("The assistant from ChatGPT on the web" below).
- The cost: the release builds both architectures, which doubles the minutes of its macOS runner; no runner of CI has macOS 10.13, so the interface on the Intel Mac is checked by hand, by Bram, at each release that changes the interface, as CPT-18.11 describes.

### The assistant from ChatGPT on the web

Decided by Bram on 2026-12-02, asked with "The supported Macs". ChatGPT on the web reaches only a remote MCP server over HTTPS ([OpenAI's help](https://help.openai.com/en/articles/12584461)), never the local `comptoir-mcp`; exposing the Mac through a tunnel or a relay would leave the threat model of a desktop application that opens no port.

- The assistant from ChatGPT on the web comes with the synchronisation server (milestone S): that server, which already holds the data of the stations and is reached over HTTPS, serves a remote MCP endpoint with its own sign-in. Nothing of it is in M1, and no tunnel or relay to a station is built.
- The local MCP server stays in M1 (epic 20): the assistant reaches a station through a desktop client on that Mac (Claude Desktop, CPT-20.2).
- The remote endpoint reuses the tools of the local server (CPT-10.2, CPT-10.3), so that both serve the same tools; its sign-in, its actor and its security review are written with the epic of the synchronisation.

### The interface on the WebKit of Safari 13.1

Decided by Bram on 2026-12-02, answering the question that laid out what "The supported Macs" costs once CPT-18.11 was tried (a build for `safari13.1`, `es-check` on the bundle, the lint tools tried): "Garder High Sierra, chantier". The Intel Mac on High Sierra stays supported, with one interface for both Macs, built for the WebKit of Safari 13.1, and all the work that takes is done before the end of M1. It is epic 23, which replaces CPT-18.11 (canceled).

What the trial found, and so what it costs:

- `BigInt` (Safari 14) is syntax in the TypeScript kernel (`packages/kernel/src/ratio.ts`, `money.ts`, `quantity.ts`) and in about fifteen files of the web client that use a ratio or a `bigint` (`formatting/shown-numbers.ts`, `recipes/component-line.tsx`, `purchasing/offer-difference.ts` among them). It can be neither lowered nor polyfilled.
- Base UI 1.x supports the browsers of "Baseline Widely Available" at the time of its last major ([its about page](https://base-ui.com/react/overview/about); its [`.browserslistrc`](https://github.com/mui/base-ui/blob/master/.browserslistrc) starts at Safari 16.4). Its bundle calls `WeakRef` (Safari 14.1, no faithful polyfill) to give the focus back, uses `Object.hasOwn` (15.4) and the `inert` attribute (15.5), which Safari 13.1 ignores.
- Our own code: `String.prototype.isWellFormed`, `crypto.randomUUID` (the kernel), top-level await (`main.tsx`), `Intl.ListFormat` (14.1), `.at()`, `toSorted` and `toReversed`.
- The CSS, about 200 findings: `gap` in flex containers (86), `:focus-visible` (33), the alignment values `start` and `end` in flex containers, `color-mix()`, `inset`, the range syntax of media queries, `:has()`, `dvh`, `:is()`, `field-sizing` (which no Safari of High Sierra has, and Safari only since 26.2), `overscroll-behavior`, `scrollbar-width`, `user-select` without its prefix, `border-inline-width`.
- The tools: Biome's `useBaseline` reads only CSS against a Baseline year, never a browser list ([its rule](https://biomejs.dev/linter/rules/use-baseline/)); `stylelint-no-unsupported-browser-features` misses `inset` and `color-mix()` and sees a flex `gap` only beside `display: flex` in the same rule; `stylelint-browser-compat` is a beta that misses the flex `gap`; [`eslint-plugin-compat`](https://github.com/amilajack/eslint-plugin-compat) catches the globals and the statics, not the methods of an instance held by a variable; [`es-check`](https://github.com/yowainwright/es-check) reads the built JavaScript against a browserslist.

Claude's calls on the work, 2026-12-02; Bram can reverse each.

- **The target in one place, checked mechanically.** The target is the browserslist query `safari >= 13.1`, written once as `browserslist` in the root `package.json`; the Vite configurations derive `build.target` and `build.cssTarget` (`safari13.1`) from it ([Vite's build options](https://vite.dev/config/build-options): a browser version is accepted, the syntax lowered by Oxc, the CSS by Lightning CSS, and nothing polyfilled). Four checks hold it: the stylesheets by a check of `packages/tooling` built on PostCSS and [`@mdn/browser-compat-data`](https://github.com/mdn/browser-compat-data), which knows the context a feature needs (a `gap` is accepted only in a rule whose `display` is `grid`); the built-ins of JavaScript by a TypeScript project of the production code of the interface whose `lib` holds only what Safari 13.1 has (ES2019, the pieces of ES2020 and ES2021 it has, then the DOM) and whose `target` refuses a `BigInt` literal; the Web APIs by `eslint-plugin-compat`, run for that rule alone beside Biome; the built bundle by `es-check` against the browserslist. The checks land first with an allowlist of today's findings, which no later ticket may grow and each ticket of the epic shrinks; the allowlist is empty and removed at the end.
- **The web client does no exact arithmetic.** Bram's rule below ("The interface only shows") makes it a rule; this is how it lands. Every amount, quantity, ratio, cost, share and difference a screen shows comes from the core already computed and already written, and a write sends what the person typed, as a text, for the core to read and refuse on its field, as the tools of the local MCP server already do (CPT-20.1). It supersedes, in "The tickets of the port of M1", "a ratio as two texts" in the shape of a command and "the kernel's TypeScript stays where the interface uses it": the exact ratio no longer crosses to the interface, and the TypeScript kernel leaves the web bundle. `packages/kernel` is then used only by the TypeScript contexts and the Node server, the specification of the port, and goes with them in CPT-05.9, as the port already plans for what the interface no longer imports.
- **The CSS is written for Safari 13.1**, with the look unchanged on the recent Mac, proved by the screenshots of the component tests compared as they are: a flex `gap` becomes margins between the children or a grid, whose `gap` Safari 12 has; `inset` its four sides; the values `start` and `end` of the alignment of a flex container `flex-start` and `flex-end`; `:is()` and `:has()` plain selectors or a class the component sets; `:focus-visible` a `:focus` style that the component limits to the keyboard (the class it sets when focus came from a key); `dvh` a height the shell sets; `color-mix()` tokens of their own in `tokens.css`; the range syntax of media queries `min-width` and `max-width`; `user-select` with its `-webkit-` prefix; the logical borders their physical sides. `field-sizing` has no equivalent in Safari 13.1: the fields that grow with their text (`inline-field.css`, `recipe-page.css`) are sized by the component from a hidden copy of their text, on every Mac, so the look is the same on both. `overscroll-behavior` and `scrollbar-width` have none either; they are dropped, the page bouncing at its ends and the bar of a list drawn by the system, a difference of the recent Mac Bram sees in the screenshots.
- **`overflow-wrap: anywhere` becomes `word-break: break-word`** (Claude's call, 2026-12-03, from the allowlist of CPT-23.1; Bram can reverse it). `anywhere` is Safari 15.4 (`@mdn/browser-compat-data`, `css.properties.overflow-wrap.anywhere`); four rules of `apps/web` use it so that a long name without a space breaks inside its column. `word-break: break-word` has been in Safari since version 3 and, as [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/word-break) says, has the effect of `overflow-wrap: anywhere` with `word-break: normal`; unlike `overflow-wrap: break-word`, which leaves the min-content width as it is ([MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/overflow-wrap)), it lowers it as `anywhere` does, so a grid or flex column keeps its width. The value is deprecated in the specification and kept by every browser for compatibility; CPT-23.17 rewrites the four rules with it.
- **The full height of the window is `100vh`, which no script sets** (Claude's call, 2026-12-03, for CPT-23.17; Bram can reverse it). The call above had the shell set the height that replaces `dvh`. `dvh` differs from `vh` only where a bar of the browser comes and goes, which a window of the Mac never has, in Safari 13.1 or in the recent WebKit; a height measured by a script would come one layout late, which changes pixels elsewhere on the page (CPT-23.16). The shell and its navigation take `100vh`, and the screenshots are unchanged.
- **`::-webkit-scrollbar { display: none; }` replaces `scrollbar-width: none` on the gallery strip** (Claude's call, 2026-12-03, for CPT-23.16; Bram can reverse it). WebKit has had `::-webkit-scrollbar` long before Safari 13.1, and the check of the stylesheets accepts it, so the strip of the gallery keeps no bar and its screenshot is unchanged, where the call above had the system draw the bar. It concerns the gallery of `packages/ui` alone.
- **The runtime dependencies were read against Safari 13.1**, on their docs and their published files (2026-12-02). React 19 states no browser list since the requirements of React 18 (`Promise`, `Symbol`, `Object.assign`, [legacy docs](https://legacy.reactjs.org/docs/javascript-environment-requirements.html); the [upgrade guide of React 19](https://react.dev/blog/2024/04/25/react-19-upgrade-guide) adds none); its production build guards `queueMicrotask` and `reportError` and falls back from `MessageChannel`: kept. React Router states none ([its modes](https://reactrouter.com/start/modes)); `crypto.randomUUID` appears only in its server and session code: kept. lucide-react states none and uses nothing newer: kept. `@tauri-apps/api` is compiled for ES2019 ([its `tsconfig.json`](https://github.com/tauri-apps/tauri/blob/dev/packages/api/tsconfig.json)): kept. i18next 27 and react-i18next 18 target ES2020 and Safari 14 ([i18next's changelog](https://github.com/i18next/i18next/blob/master/CHANGELOG.md), [react-i18next's](https://github.com/i18next/react-i18next/blob/master/CHANGELOG.md)): Safari 13.1 parses ES2020 but for `BigInt`, which they do not use, and `Intl.ListFormat` is reached only by their `list` formatter, which the catalog does not use; they are kept outside their stated target, held by `es-check` on the bundle and by Bram's check, and the catalog moves to a module of its own if a release of theirs breaks it.
- **The check of the bundle runs in `pnpm check`** (Claude's call, 2026-12-03, for CPT-23.18; Bram can reverse it). `pnpm check:bundle` builds the interface with Vite into `node_modules/.comptoir/bundle/` and reads it with `es-check` 9.9.0 and the check of the stylesheets; the build takes a few seconds, so it runs in `pnpm check` beside the checks of the sources, on a developer's machine as in CI, rather than in a step of CI alone. `es-check` finds a method of an instance only on a receiver it can see (`[a, b].at(-1)`, not `dishes.at(-1)`, as its README says of its inference of receivers): the type check of `apps/web/tsconfig.safari.json` holds our own code to the target, and what a dependency calls on a variable is left to Bram's check on the Intel Mac.
- **Safari 13.1.2 is an assumption to verify on the Mac.** Tauri's [table of webview versions](https://v2.tauri.app/reference/webview-versions/) maps macOS 10.13.6 to the WebKit of Safari 11.1.2 and does not say that the Safari update replaces the system's WebKit; "The supported Macs" holds that it does. Bram's check (CPT-23.18) reads the version of WebKit the application's webview reports before anything else.

### The interface only shows

Decided by Bram on 2026-12-02, in his words: "Je suis pour bouger un max vers le cœur rust toute manière. L'interface doit juste afficher bêtement. Si on a des calculs, de l'affichage, c'est le cœur rust qui le fait. C'est une règle."

- The interface shows what the core answers and computes nothing. Every computation is the core's: amounts, quantities, ratios, costs, shares, differences, sorting, comparisons, search. So is every value shown that derives from the data: a number, an amount, a percentage and a day written in French, a quantity with its unit and its plural, a list of names joined as French joins it, the names a refusal says. The interface keeps the layout, the interaction, and the static texts of its catalog (labels, headings, the sentences of a refusal by its kind).
- A write sends what the person typed, as text; the core reads it and refuses it on its field.
- It is held mechanically where it can be: the production code of `apps/web` and `packages/ui` imports nothing of `@comptoir/kernel`, and uses no `BigInt` and no `Intl` (CPT-23.2); the rule is in [`engineering.md`](engineering.md), "Architecture".

### What replaces Base UI

Decided by Bram on 2026-12-02, asked when the work above showed that Base UI does not run on Safari 13.1 ("on a besoin d'une lib tel que base ui ? On peut pas faire sans ? Ou une version légère ?"): "Version légère".

- Base UI is used only inside `packages/ui`, in eleven files (tabs, alert dialog, autocomplete, field, popover, menu, button, radio and radio group, select, and its CSP provider), so the change stays inside that package. Safari 13.1 has no `<dialog>`, no `inert` and no Popover API, so the background of a dialog is hidden from screen readers by `aria-hidden` on its siblings.
- Button, radio group, tabs and field are native elements with the roles, states and keyboard of the [WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/patterns/). Dialog, popover, menu, select and autocomplete are written in `packages/ui`. Only the two hard parts are taken from small libraries, and only if their support of Safari 13.1 holds; otherwise they are written too.
- What was found, 2026-12-02. None of the libraries states a version of Safari. [Floating UI](https://floating-ui.com/docs/autoUpdate) asks for `ResizeObserver` and `IntersectionObserver` to follow the reference, which Safari 13.1 has (13.1 and 12.1); `@floating-ui/dom` 1.8.0 (2026-07-11) and its `core` and `utils` use nothing newer, where `@floating-ui/react` calls `WeakRef` and uses `inert`. [focus-trap](https://github.com/focus-trap/focus-trap) and [tabbable](https://github.com/focus-trap/tabbable) say they focus on desktop browsers, Safari among them, and have dropped only Internet Explorer; their files are ES5, `checkVisibility` is called only where it exists, and focus-trap hides the siblings of the trap with `aria-hidden` when asked (`isolateSubtrees: 'aria-hidden'`, read in 8.2.5), which is what Safari 13.1 needs. The complete headless libraries were read too, and none fits: React Aria states no version ([its quality page](https://react-aria.adobe.com/quality)), Radix, Ariakit and Headless UI state none, Headless UI uses `inert`, Reach UI is no longer maintained ([its repository](https://github.com/reach/reach-ui)).
- Claude's call on that finding; Bram can reverse it: their support holds, since what they state and what they ask is what Safari 13.1 has, their code was read, and the checks of the bundle and Bram's check on the Intel Mac hold them after. `@floating-ui/dom` positions the popups and `focus-trap` (with `tabbable`) holds the focus in a dialog and a menu, at the versions published two weeks before their ticket. Each component of `packages/ui` has its keyboard, takes the focus and gives it back, hides the background from screen readers where it is modal, and has component tests of each (CPT-23.11 to CPT-23.14).

### The actors of the Activité page

Decided by Bram on 2026-12-03, asked whether the default of the open question was kept ("Tu valides ce choix, ou tu veux d'abord voir la maquette ?"): "Ik go".

- The person at this station is said "Ce poste", with the badge "Poste". No mockup of the actors is made before CPT-09.6: the ticket writes it on the mockup of CPT-09.3, the account replaced by the station.
- Claude's call, the same day, for the other question of that mockup; Bram can reverse it: the person of another station, met after an import onto a station that has data (CPT-21.3) and later with the synchronisation, is said "Autre poste" followed by the last four characters of that station's identifier ("Autre poste 00b2", an example), with the badge "Poste", one chip per station. The four characters are in the name the line and the chip show, not in the badge: a badge is an icon alone, whose label only assistive technology hears (`aria-label`), and two other stations must show two chips one can tell apart.

### focus-trap 8.2.6 taken before its two weeks

Decided by Bram on 2026-12-03: "Et pourquoi attendre le 6 décembre ? Go maintenant on bloque rien je veux terminer ce mvp".

- CPT-23.12 takes `focus-trap` 8.2.6 (2026-11-22) now rather than on 2026-12-06, when it would have been published two weeks. It is the release that stops the delayed return of the focus of a released trap from overriding a trap opened since, which the dialog and the popover need; its release notes are read as for any dependency.

### Prune A for the macOS application

Decided by Bram on 2026-12-03, asked which of the three Mac directions the design system is built on: "Pars sur A".

- The macOS application takes the direction Prune A of [`design/mac-proposals/prune.html`](design/mac-proposals/prune.html): the Mac frame (a plum sidebar under the traffic lights, a unified toolbar, an inspector on the right), the system font for the interface and Bricolage Grotesque for titles and figures, the segmented controls drawn the Mac way. Prune B and Prune C are not kept.
- Its screens are rebuilt from a design system of tokens and components rather than drawn screen by screen, Bram having found the hand-drawn mockups uneven in alignment and size: the design system "Comptoir, Prune A" and a canvas of its screens, both artifacts, their sources kept under `docs/design/prune-a/`. The tokens of `packages/ui` change only with the tickets of the slice that takes them, once Bram has validated the screens.

### How a recipe or an article gets its icon

Decided by Bram on 2026-12-03, asked whether the icon is found from the name by a lexicon and chosen by hand, or by AI as well: "Lexique + choix manuel".

- The icon is a value of the recipe or the article, kept with it, out of the catalogue of the design system Prune A (171 icons in nine groups, corrected on 2026-12-04 from "99 in six" to match the catalogue, [`design/prune-a/build/pastry.mjs`](design/prune-a/build/pastry.mjs)). It is not guessed again at each display.
- When a recipe or an article is created, its icon is suggested from its name by a lexicon of French keywords per icon, compared without accents, plurals or capitals; the first word of the name wins when several match, the icon of the category when none does. The core makes the match, as for any calculation (see "The interface only shows").
- It is changed by hand: a click on the badge opens the grid of the catalogue, searched with the same keywords. No AI suggests the icon; the MCP connector can still write it like any other value.

### What the assistant's connector adds

Decided by Bram on 2026-12-03, asked how the assistant would import a recipe found elsewhere (a brioche asked of an assistant, then written into Comptoir), and which of four additions to the connector he wanted.

- **A recipe in one write.** "Oui il faut du changement en lot ! On doit pas faire 20 écritures pour une recette complète". The connector gains writes in bulk: a whole recipe (its yield, category, components, with the articles they need, and steps) is written by one call rather than one call per component and per step. As Q-209 holds for bulk changes, it reaches the application as one request to validate on the Activity page (Q-416), which the person checks and accepts or refuses as a whole.
- **A guided import.** "Oui c'est excellent ça". The server offers an MCP prompt to add a recipe, which leads the assistant to look for the articles that already exist before creating one, to ask the person for what is missing (a price, a weight), and to end with a summary of what it wrote.
- **Every operation.** "On doit tout couvrir alors". The connector covers every operation the application offers, deletions, the order of steps and the categories included, so that what the assistant writes can be corrected through it; deletions stay validated in the application (Q-209).
- **Questions asked by the server.** MCP elicitation, by which the server asks the person through the client, waits: "on le fera plus tard avec l'ouverture du MCP au serveur", with the remote endpoint of the synchronisation server ("The assistant from ChatGPT on the web"). Until then the assistant asks its questions in the conversation.
- The tickets of the connector take these when they are written or rewritten; this entry changes no ticket by itself.

### The technical sheet on paper, and the allergens

Decided by Bram on 2026-12-03, looking at the printed sheets of Prune A (the Impression page of the Prune A canvas, `docs/design/prune-a/build/print.mjs`).

- **Readability before one page.** "si c'est trop long tout le déroulé sur 1 page, on enlève cette contrainte, je préfère la lisibilité". The type of a printed sheet never shrinks to fit; a long method continues on the next page, and a step never breaks across two pages.
- **Two layouts.** A dossier, "page de garde, tout bien séparé": a cover (category, name, yield, the times, a timeline of the method, what to prepare first, the allergens), then one page per group (the mise en place, the method on as many pages as it needs, the allergens). And a tight sheet "à imprimer et mettre dans un classeur": the mise en place in a narrow column, the method in a wide one, continued full width on a second page when it is long. Q-409 still holds: no cost on paper.
- **Allergens on paper.** "il faudrait ajouter les allergènes dans le dossier complet et en PDF seul (à imprimer seul en grand ou petit en mode étiquette)". The fourteen allergens of the regulation, drawn from the ingredients of a recipe and of its bases, appear in the dossier and print on their own, as a poster or as a sheet of labels. Each has an icon of the catalogue (the group "Allergènes"). The catalog idea "Allergens per recipe" (sorted first on 2026-11-30) is therefore wanted; milestone AL carries it ("The order of the milestones after M1").

### What leaves the Mac when a recipe's cost is asked about

Decided by Bram on 2026-12-03, choice G of the proposal of AI inside the application ([`product/analyses/2026-12-03-ai-in-app.md`](product/analyses/2026-12-03-ai-in-app.md)), on the mockups of the panel "Demander": "ok pour G, comme tu recommandes".

- When a question about one recipe is asked in the panel "Demander", its cost breakdown and the other suppliers' offers of its articles are sent with the question, so the answer speaks of the core's figures instead of guessing them. Only that recipe, only from that panel, and Réglages says so.
- The margins, the charges and the journal never leave the Mac. The model still computes nothing: every figure shown is the core's.
- This entry builds nothing by itself. Choice A was answered with "The order of the milestones after M1", choices B to F in "AI in the application, choices B to F".

### Where the AI settings live

Decided by Bram on 2026-12-03, asked whether the settings of the AI inside the application should be a pane of the proposed Réglages window: "Oui, un onglet Assistant dans les Réglages".

- The AI settings (on or off, the Anthropic API key kept in the Keychain, the month's count and its cap, what leaves the Mac) sit in the Assistant tab of Réglages, under the MCP connector, not in a pane of their own. Drawn in the Prune A screens `Reglages-assistant` and `IA-reglages`.

### The name of an appliance in the totals of the steps

Claude's call, 2026-12-03, for CPT-07.9; Bram can reverse it.

- The totals of the steps write each appliance as it was typed (`25 min de Four`), where the mockup writes it in lower case (`25 min de four`): lowering its case would break a proper name, such as the name of a brand of oven. The placeholder of the field suggests it in lower case (`four`).

### What a removal waiting for its banner shows

Bram, 2026-12-03, for CPT-07.12: Claude's proposal, kept as it was built.

- While a removal waits for the core's answer, only what it removes is hidden: the line, the step or the tile. The count of the components, the numbers of the steps and their totals, the cost of the recipe and the counts of the list stay what the core last wrote, and change once the core answered the removal and was read again, since the screen computes and writes nothing (an example: with the second of three steps hidden, the steps show 1 and 3 until the core answered). Since 2026-12-07 the removal is sent at once ("A deletion written at once, undone from the journal").
- The banner lies over the bottom of the screen, beside the navigation on a computer and above its bar on a phone, which the mockup describes ("en bas") and does not draw. It says "Composant retiré : Beurre doux.", "Étape 2 supprimée." or "Recette supprimée : Flan exemple." (examples), with "Annuler" and a close button "Fermer".
- A removal the core refuses or does not answer shows its thing again, at its place, and says why where the banner was, naming it, until the next removal or the next page.
- Supprimer la recette asks no question before it: the banner is its way back, as the mockup has it.

### The technical sheet and its printed page

Claude's calls, 2026-12-03, for CPT-07.7; Bram can reverse each.

- The sheet reads its own command, `read_recipe_sheet`, so the capability of the window gains its permission `allow-read-recipe-sheet` beside `core:webview:allow-print`, where the ticket names the print alone. The foot of the printed page gives the day at the station, which `read_recipe` does not read; the sheet asks the core for it with every value it shows, and asks no cost.
- The bases to prepare and what to weigh keep the order of the components of the recipe, on the screen and on paper, where the two views of the mockup list the bases in two different orders.
- A base takes the badge of its category, as its line in editing does; the mockup draws the badge of the category Bases, which is the category of the bases of the example data.
- The printed page is laid out in pages by the interface: WebKit, which prints the window, repeats on a next page neither the head of a table ([bug 17205](https://bugs.webkit.org/show_bug.cgi?id=17205), open) nor an element fixed in print, as a print of the page by the WebKit of macOS showed. The sheet is drawn out of sight at the width of its pages, its lines and steps measured once the fonts have loaded, and laid out in pages of 186 by 255 mm, each with its title (the head on the first, a band of the name on the next ones) and its foot. That size fits an A4 page as WebKit prints the window, without margins (Tauri gives WKWebView none) and shrunk by 1.25, and as Chromium prints it for the journeys; a page within the larger margins a print dialog may be set to could overflow. Bram checks the print of the window on a long recipe.
- `Imprimer` shows only where the window can print, as the core says (`printAvailable` of the sheet): on macOS, `window.print()` reaches Tauri's command `print` of the webview, which needs `core:webview:allow-print` and runs `printOperation(with:)` of WKWebView, from macOS 11 alone; on the High Sierra Mac it would do nothing, so the button is not there. The core reads the version of macOS through `NSProcessInfo` (`objc2-foundation`, already built for Tauri).

### The order of the milestones after M1

Decided by Bram on 2026-12-03, on Claude's proposal of the same day. After M1 comes R1, the first signed release (the end of D0, CPT-18.5 to CPT-18.8, in the new public repository). Then, in this order:

1. IA1, a recipe read from a photo of its sheet: the first use of AI inside the application (use 1 of the analysis of AI in the application, 2026-12-03), and the first real test of the application by the pastry chef. Choice A of that analysis is answered by it; choices B to F stay open until IA1 is written.
2. The redesign of the interface on Prune A, mocked up by its own session.
3. M2, full cost and margins.
4. M3, suppliers and control of the assistant.
5. M4, forecast, right after M3.
6. AL, allergens and the printed dossier, a new milestone.
7. IA, the other uses of AI in the application (steps from a text, steps rewritten, a recipe reviewed, the palette that reads a sentence, the panel Demander, allergens proposed).
8. M5, invoice reading, on the same crate as the AI.
9. S, synchronisation, with the remote MCP endpoint.
10. Mobile.

The ideas of the catalog outside any milestone (selling, production, the laboratory and compliance, costs, steering) come after, their order decided on their mockups.

### AI in the application, choices B to F

Decided by Bram on 2026-12-03, as recommended by the analysis of AI in the application of the same day ([`product/analyses/2026-12-03-ai-in-app.md`](product/analyses/2026-12-03-ai-in-app.md)), for IA1 and the uses after it:

- B. Claude through Anthropic's API: its larger model for photos and PDFs, its small one for short texts, behind a port of the core so another provider can be plugged. The screens name no model.
- C. Bram's own API key, typed once in the tab Assistant of the Réglages and kept in the macOS Keychain by the core; no relay.
- D. Off until turned on in the Réglages, where what leaves the Mac is said, as each sheet says it; nothing is sent without a gesture of the person.
- E. A write that started as a draft is journaled under the person at the station who confirmed it ("Ce poste"), its source noted in the detail of the entry ("depuis une photo"). The actor "assistant" stays the one of the MCP connector.
- F. Mockups first: the screens of the use are mocked up in Prune A and validated by Bram before its tickets are written.

### IA1, a recipe from a photo

Decided by Bram on 2026-12-03, on the mockup of IA1 (`mockups/ia1.html`, nine views on the current design) and the three questions asked with it:

- The mockup is validated as it stands; its tickets are written on it (epic 24, CPT-24.1 to CPT-24.9).
- A photo comes in by a drop, a paste or the open panel; one taken with the iPhone reaches the Mac by AirDrop. No capture from a camera inside the application for IA1: the WebKit of Safari 13.1 has none, and Continuity Camera needs macOS 10.14 and native code.
- A line of the sheet the core does not understand is shown to review, corrected or left; the creation stays possible, a line not corrected being left out and counted beside the button.

Claude's calls, 2026-12-03, for the tickets of IA1; Bram can reverse each.

- The reading is on exactly while the Keychain holds a key the provider accepted: the switch of the Réglages shows the field of the key, and turning it off removes the key. No setting is kept in the database, so nothing of the assistant goes into an export.
- The settings say the key by its last four characters, not the time it was checked that the mockup showed ("Vérifiée aujourd'hui à 9:12"): the time would have to be kept beside the key and written in French by the core for one line, and a key kept is always one the provider accepted, which the screen's foot already says (CPT-24.1, 2026-12-03).
- The key is checked when it is saved by `GET /v1/models`, which reads nothing and costs nothing; a refused key is not kept.
- The context `comptoir-assistant` holds the key and the ports of the assistant (the key's store and check, the preparation of a photo); Recipes holds the port of the reading of a sheet and the draft, since the draft is made of its words. The calls to Anthropic go through a crate of their own, `claude-api`, which names nothing of Comptoir and can serve another project; the app crate adapts the ports on it and on the Keychain. With no Rust SDK from Anthropic, the client calls the HTTP API through `reqwest`, already in the lockfile through Tauri.
- The photo is made a JPEG whose longer side is at most 1 568 pixels by `sips`, present on every macOS from High Sierra and able to read HEIC, the format of the iPhone; no image crate is added.
- The model transcribes only: it answers the texts of the sheet in a JSON schema, and the core reads every quantity, unit, time and name, matches the names to the articles and recipes and says what it cannot read. The names of the articles and recipes are sent with the photo, as the Réglages say. (Replaced on 2026-12-05 by "The reading of a sheet proposes".)
- The reading asks `claude-opus-5-5` (the larger model, named in the adapter alone) one message, the image in base 64 and the answer held to a JSON schema (structured outputs), every part of the sheet a text, an empty text where the sheet gives none. A refusal of the model, an answer cut at its most tokens or one outside the schema is `photo_unreadable`, never half a sheet. No refusal fallback is asked: Anthropic documents it for its Fable models, and a sheet of a recipe gives the model no reason to decline (CPT-24.3, 2026-12-03).
- A reading is held by the core, one at a time, so the person can leave the screen; the screen asks where it stands every second.
- A drop on the window reaches the page as a file (`dragDropEnabled` false), read as its bytes like a paste; the open panel is the core's.
- The source of an entry is a new nullable column of `change_entry`, from a closed list whose one word is `photo`, given to a unit by the shell as the actor is.

### The release workflow up to an unsigned build

Claude's calls, 2026-12-03, for CPT-18.5; Bram can reverse each.

- A tag is `vX.Y.Z` or `vX.Y.Z-rc.N` and nothing else (no leading zero, `N` from 1), as the ticket names them, where Ranch's `set-version.mjs` takes any pre-release suffix and a tag without its `v`.
- `scripts/set-version.mjs` also prints `product=`, the `productName` of `tauri.conf.json`, which the workflow uses for the application's path and the packed file's name, and finds the app crate's entry of `Cargo.lock` by the name of the `[package]` of `Cargo.toml`: no script and no workflow writes the identity of the application, which the check of CPT-18.2 enforces.
- The environment `release` is on the job `release` alone, which reads the presences of the secrets; `publish`, which holds Ranch's Homebrew key there, needs no secret here. CPT-18.6 adds it to its signing job.
- `scripts/attach-release.sh` takes macOS alone and leaves out Ranch's keeping of an update the feed already serves, which needs the feed and `minisign.mjs`: CPT-18.7 brings it back with them.
- The build is in three steps, as Ranch's: `pnpm tauri build --target universal-apple-darwin --no-bundle -- --locked`, the merge of `comptoir-mcp` with `lipo` into `target/universal-apple-darwin/release`, then `pnpm tauri bundle --target universal-apple-darwin --features desktop --bundles app`. `comptoir-mcp` is a `[[bin]]` that needs no feature, so Tauri's CLI lists it among the binaries of the crate while a universal build merges only the main one, and the bundler may look for it where it is missing; a single-architecture build of CPT-05.2 bundled the main binary alone, which a universal build does not prove, and CPT-20.2 settles how the server joins the bundle. No `--config` turns the updater artifacts off: they are off by default and `tauri.conf.json` sets none. The check in the build job reads the executable `Info.plist` names with `plutil`, requires it in `Contents/MacOS`, and verifies that every binary there holds `x86_64` and `arm64` with `lipo -verify_arch`, whatever the order of `lipo -archs`.
- The packed application is the file attached: the job `attach` checks that the artifact holds it alone and that its sha256 is the build's, and the attestation takes `SHA256SUMS-macos.txt` as its subjects, so it covers the application archive, the one file listed, and not the sums file.
- A re-run of the job `release` finds the release of the tag among all of them, drafts included (`gh release list --json tagName,isDraft`), edits it when there is one, creates it when there is none, and stops on a failure of `gh` or on two releases of one tag, rather than reading a failed `gh release view` as no release.
- `scripts/check-release-commit.sh` stops with its own message when no run of `ci.yml` for the push of the commit to `main` exists after its wait.
- The jobs `attach` and `publish` set up no Node, since they run no Node script, and `publish` checks nothing out. The release notes say how to install, that the build is unsigned and how to verify a file; there is no CHANGELOG to read them from (out of scope).
- The scripts and their `node --test` suites sit in `scripts/`, as the ticket says, not in `packages/tooling`: the jobs around the build run them on a fresh Node 24 that installs nothing. `pnpm check:release` runs the suites, in `pnpm check` after `check:scripts`; the tests that read the workflows import `yaml` 2.9.1, already in the lockfile through `packages/tooling`, now also a development dependency of the root.

### The signature, the notarization and the DMG

Claude's calls, 2026-12-03, for CPT-18.6; Bram can reverse each.

- The signing job is Ranch's `sign-macos` and its scripts are Ranch's `scripts/ci-keychain.sh` and `scripts/sign-macos.mjs`, without the updater archive (CPT-18.7): the keychain named `comptoir-signing.keychain-db`, the product name read from the `productName` of `tauri.conf.json`, never written, and an application handed under another name refused. A `tauri.conf.json` without a product name, with entitlements or with the hardened runtime off is refused before any tool runs.
- In the signing job the packed application is checked against the build's sha256 and unpacked before the step that imports the certificate, where Ranch imports first: a swapped artifact stops the job before any key is on the runner.
- The signing job's artifact is the DMG alone (`macos-dmg`), its sha256 the job's output, and `attach` checks the DMG against it as it checked the packed application, file alone and sha256; `SHA256SUMS-macos.txt` and the attestation then cover the DMG. The packed application `.app.tar.gz` no longer ships.
- The job `release` gives `signed` to the jobs after it, and its notes say how to install the DMG and, by `signed`, either that the application is signed and notarized or how to open an ad hoc build.
- The DMG is made by `hdiutil` as HFS+ and UDZO, as Ranch's, which High Sierra mounts; the hardened runtime and the secure timestamp are kept for an application whose minimum system is 10.13, since the systems before them ignore both.
- The signing job's time limit is Ranch's, 150 minutes, for two notarizations each waited for up to two hours by `notarytool`; it is adjusted once measured.
- A deviation from the ticket's Evidence, which named a run without the Apple set: Bram put the whole set in the environment `release` on 2026-12-03, so the first tag is signed, and the ad hoc path could only be run by removing secrets. It is covered by the tests of the steps and of `sign-macos.mjs`; the first tag proves the signed path (`tickets/18-desktop-shell-release/evidence/18.6.md`).
- Claude's call, 2026-12-03, after the first run of `v0.1.0-rc.1` failed at `notarytool` with `invalidAsn1`: the secret `APPLE_API_KEY_P8` was written as given, and a key pasted from a password manager is not always a clean PEM. `scripts/apple-api-key.mjs` now writes it, from the step's environment, normalized to a PKCS#8 PEM (quotes and spaces, literal `\n`, CRLF, one line, the body alone without its BEGIN and END lines) and checked with `crypto.createPrivateKey` as an EC P-256 key before any notarization; a refusal names what is wrong and nothing of the value. The secret is left as Bram pasted it.

### The signed update archive and its feed

Claude's calls, 2026-12-03, for CPT-18.7; Bram can reverse each.

- `plugins.updater.pubkey` in `tauri.conf.json` is Bram's public key (key id `5CC110C78059111E`), made by `pnpm tauri signer generate` and given on 2026-12-03, so no public key of a test pair ever goes into the configuration, as the ticket foresaw until his: the preflight turns the updates on as soon as the two secrets are there. The tests sign with a throwaway pair made by the Tauri CLI 2.12.6 for them alone (`scripts/fixtures/minisign/`, password `test-password`), and a tauri.conf.json written by the test that trusts it; a test checks that the repository's configuration trusts Bram's key id, not that pair.
- `plugins.updater` holds the `pubkey` and the `endpoints` only, the configuration 18.7 needs; the plugin itself, its registration and its permissions are CPT-18.8's. Tauri reads `plugins` as a free map (tauri-utils 2.10.4, `PluginConfig`), so a configuration without the plugin builds as before. `bundle.createUpdaterArtifacts` is written `false`, where it was left at that default, so that a test can hold it there.
- The archive is `Comptoir.app.tar.gz`, without its version, as Tauri's bundler and Ranch name it: the release and its tag carry the version. Made in the signing job from the application as it ships, also in an ad hoc build when the updater set is there.
- The signing job's artifact is `macos-signed`: the DMG, and the archive with its `.sig` when the updates are on, with the `SHA256SUMS-macos.txt` the job writes, whose sha256 is its output `sums`, in place of the DMG's sha256 of CPT-18.6. `attach` checks that sums file against it, that the artifact holds exactly the files of the run and that the sums list exactly them, then each file, as Ranch's attach does; the attestation then covers the archive and its `.sig` as well as the DMG.
- `scripts/attach-release.sh` gets back Ranch's keeping of an update the feed already serves, as CPT-18.5 deferred it: the published archive is found by its suffix `.app.tar.gz`, verified with `minisign.mjs verify`, so `attach` sets up Node 24. A folder with nothing to attach stops before any call to `gh`.
- `scripts/publish-update.mjs` is Ranch's without its notes from a CHANGELOG, which Comptoir has not, nor its `--notes`: the notes are `Comptoir <version>`, which the dialog of CPT-18.8 does not show anyway. Its keys are `darwin-aarch64` and `darwin-x86_64` alone, the `OS-ARCH` keys of Tauri's updater page (read on 2026-12-03) for the two kinds of Mac; the product name is read from `tauri.conf.json`.
- `scripts/set-version.mjs` switches the endpoint of a pre-release to `rc.json` and stops, before it writes anything, when the stable endpoint is not in `tauri.conf.json` once or is not one of `plugins.updater.endpoints`; a stable tag leaves the endpoint as it is.
- The job `publish` checks out and sets up Node 24 for `publish-update.mjs`, holds no environment and no secret, and takes the `.sig` from the release, which `attach` checked against the signing job's sums. The rule of the workflow's test on Node now reads the scripts a step runs, since `attach-release.sh` runs Node.
- The release notes stay about the DMG: the archive is for the updater, not for a person.


### Updates inside the application

Claude's calls, 2026-12-03, for CPT-18.8; Bram can reverse each.

- The core decides whether the feed's release is an update: the plugin is built with `version_comparator(|_, _| true)`, so it answers the feed's release whatever its version, and `check_for_update` compares it with the running version as semantic versions (`semver` 1.0.28, already in the lockfile through Tauri). The port `Updater` has three operations, the feed, the download (which answers a download failed or a signature refused, told apart by the plugin's error) and the install, so that an archive whose signature does not verify never reaches the install. The update the plugin found is kept by its adapter for the download and the install that follow, so that what is installed is what the dialog named, without a second read of the feed.
- The refusals are `UpdateRefusal`: no update, a feed unreadable, a read-only place (the disk image or App Translocation, one sentence for both, the ticket's), a download failed, a signature refused and an install failed, the last for an archive the plugin could not put in place. The dialog that says a failure has the ticket's title and a fixed sentence by kind ("Le téléchargement n'a pas abouti.", "Sa signature n'est pas celle de Comptoir.", "Comptoir n'a pas pu être remplacé."), what the updater said going to the standard error, as for the commands since CPT-18.3.
- The day of the check is the day at the station (`SystemStationTime`), kept in a file `last-update-check` of the folder of the data rather than in the database: no migration, no export or import holds it. It is recorded once the feed answered, an update or none, so that "Plus tard" waits for the next day and a feed out of reach is asked again at the next start.
- A development build reads no feed, as Ranch's: it runs from no bundle an update could replace. No variable of the environment turns the check off, which Ranch has: a release with no feed reachable only says so on its standard error.
- The alert that offers the update is made with rfd, as the confirmation of an import, so that only a press on "Installer et redémarrer" installs; its default button, the one Return presses, is "Plus tard", because the alert opens on its own at start while a person may be typing in the window.
- The updater's client trusts the roots of `webpki-root-certs` 1.0.12 (2026-11-10) alone, given through the plugin's `configure_client` with reqwest's `tls_certs_only`: the verifier reqwest uses otherwise, rustls-platform-verifier, calls `SecTrustEvaluateWithError`, which macOS 10.14 introduced, and a binary built for 10.13 binds that call lazily, so High Sierra would end the application at its first update check. A root added to Mozilla's list reaches the stations with a release that updates the crate.
- The x86_64 slice of every binary of the bundle may bind `SecTrustEvaluateWithError` lazily only: a bind at load would stop the application from starting on High Sierra. rustc 1.100.1 binds a call of a function of a framework lazily for a target of 10.13 (checked on 2026-12-03 with `dyld_info -fixups` on a small program), but nothing holds it there, so the job `build-macos` checks it on the real bundle, after the check of the architectures, with the `dyld_info` of macOS 15 (`xcrun dyldinfo` is gone from current Xcodes): the step "Check that High Sierra binds nothing it lacks at load", held by a rule of `scripts/release-workflow.test.mjs` and its mutation. The list of the symbols it looks for holds that one, the one a dependency is known to call.
- The read of the feed times out after 30 seconds and the download after 10 minutes. No progress is shown during the download in D0, which has no validated mockup for it: after "Installer et redémarrer" nothing moves until the application starts again or the failure is said, a known limit for Bram's human test.
- The application is opened again with its own arguments, without a `-psn_...` that LaunchServices may have given it.
- The client of the updater installs ring's provider of rustls itself (`rustls` 0.23.46, the version and the feature the plugin resolves), so that it builds whether or not the plugin installed it first. The tests build the errors of a signature with `minisign-verify` 0.3.0 and `base64` 0.23.1, development dependencies at the versions the plugin resolves.
- `tauri-plugin-updater` keeps its default features (rustls with ring, the proxy of the system, zip for Windows alone), as Ranch's. Of what it added to the lockfile, `rustls` was taken at 0.23.46, `zip` at 9.8.0 and `constant_time_eq` at 0.6.1, the latest releases published two weeks before, where cargo took newer ones. No process plugin: the start again is a detached shell of the application's own, and `restart` is Tauri's.
- The ticket's Evidence, a screenshot of the dialog, is taken in Bram's human test: no automated run launches the application.

### When IA1 and the redesign are merged

Decided by Bram on 2026-12-03, after CPT-24.7: "Après avoir terminé cette stack, je veux une nouvelle stack pour le redesign. Dans la foulée on mergera les 2 après la R1."

- The tickets of milestone UI are written once IA1 is developed, and developed as a second stack of branches, its first based on the last branch of IA1 (`cpt-24.9`).
- Neither stack is merged before R1; both are merged after it, IA1 first.

### Tolerating a view of the icons

Decided by Bram on 2026-12-04, asked whether to tolerate the view or to look further: "Tolérer cette vue seule".

- The view `icon-grid-searched` of the gallery may differ from its reference by up to 48 pixels; every other view stays compared exactly, every channel of every pixel. Its runs in CI drew the left corners of the search field and of the highlighted tile in one of two ways, 19 to 33 pixels apart, whatever the branch; drawing the view in one paint once its search answered did not settle it, and the cause was not found.
- Within the tolerance, an update leaves the reference as it is.

### The redesign on Prune A, lot 12

Decided by Bram on 2026-12-04. Asked whether the Prune A reference counts as the validated mockup of milestone UI: "Oui". Then the open points of [`design/prune-a/redesign.md`](design/prune-a/redesign.md), section 7, asked one by one; each answer is Claude's recommendation except P-6.

- P-1. The dark appearance comes, as the last slice of screens, following the system, with the setting Automatique, Clair, Sombre; High Sierra stays light. Q-413 is reversed.
- P-2. Réglages is a window of its own, opened by ⌘,, one instance, with what M1 holds: Général (Apparence), Données (the folder, the last export, Exporter, Importer), Mises à jour. The folder is shown in the Finder by a command of the shell, without a plugin.
- P-3. The Assistant settings that IA1 built as a page of the main window move into that window as its pane Assistant, restyled.
- P-4. The menus take, in this milestone: Réglages… ⌘,, Nouvelle recette ⌘N, Nouvel article ⇧⌘N, Imprimer la fiche technique… ⌘P, Ajouter un composant ⇧⌘A, Ajouter une étape ⇧⌘E, Dupliquer ⌘D, Supprimer ⌘⌫, Rechercher ⌘F, Recettes ⌘1, Achats ⌘2, Activité ⌘4, Fiche technique ou édition ⌘E. The channel, labour, packaging, the new window, the tabs, the help and the journal's undo wait for their milestones.
- P-5. A right click opens a native menu (Tauri's `Menu.popup`); the menu of "…" is drawn in HTML.
- P-6. "Aller à…" (⌘K) is in this milestone, against the recommendation: a palette whose search is the core's, over the recipes, the categories, the articles and the commands.
- P-7. Back and forward sit in the toolbar of a page reached from a list, on the router's history.
- P-8. One main window and Réglages; no new window and no tabs.
- P-9. The appearance setting is a preference of the station, kept by the shell beside the data, not journaled, not exported.
- P-10. The colours and icons of the existing categories map to the new sets by a table written in the core's ticket (CPT-25.8), which the migration applies.
- P-11. The window is at least 1180 by 720.
- P-12. The layout under 760 and the screenshots at 390 are removed, and engineering.md says so.
- P-13. No status card at the foot of the sidebar; the pane Assistant says the last change an assistant made, from the journal.
- P-14. The first group of the list of recipes is "À compléter", the incomplete recipes, until M2 brings "À regarder".
- P-15. The name of a recipe is edited in place in the toolbar's title, its yield in a popover from the subtitle.
- P-16. A recipe or an article is deleted without a question, the banner offering "Annuler", as decided for CPT-07.12; "Supprimer la recette" loses its ellipsis; "Supprimer l'article" goes into the "…" of the article's inspector.
- P-17. The undo banner keeps no time; Prune A's guideline is corrected.
- P-18. The sheet "Nouvel article" holds its first offer, optional, written by the core in one unit with the article.
- P-19. The day of a price is typed as text and read by the core in French, refused on its field when it cannot be read.
- P-20. Every station has the hue `slate` on Activité, its name telling them apart.
- P-21. The copy drafted in the mockups is kept as drawn, the About panel saying "© 2026 Bram van Osta".
- P-22. The interface icons come from the new icon package; `lucide-react` leaves `packages/ui`.
- P-23. The decision on icons is corrected to the catalogue: 171 icons in nine groups.
- P-24. No translucent sidebar: a solid plum on every Mac.
- P-25. An update is downloaded at start without a word and installed when Comptoir quits, a card at the foot of the sidebar offering "Redémarrer"; the window of its notes opens for "Nouveautés" and for "Rechercher les mises à jour…".
- The versions of M1 of the screens that Prune A drew with figures of M2 or M3 are not drawn again for a validation: the tickets describe them, from section 2 of the specification, and their screenshots are compared with the mockup in their evidence.

### The phone drawn as iOS draws it

Decided by Bram on 2026-12-04, in a comment on the mockups of the milestone Mobile: the phone is to look native to Apple. The mockups of the phone (`docs/design/prune-a/build/screens-mobile.mjs`) now take iOS's own chrome: the system font at iOS's sizes, Liquid Glass for the tab bar (a floating capsule), the buttons of the navigation bar (round), the menus and the keyboard, capsule buttons, inset grouped lists, the channel of the margins chosen in a pull-down menu. Comptoir keeps its colours, its badges and its rates. The application of the Mac is not concerned.

### A recipe's allergens and nutrition values, in milestone AL

Decided by Bram on 2026-12-04, on proposals drawn apart the same day. The nutrition values join the allergens in milestone AL: they are no longer an idea for later. The screens are in `docs/design/prune-a/build/screens-al.mjs` and replace the earlier tab "Allergènes":

- An article has its allergens and its values per 100 g, shown together in the table of the articles and its inspector, and typed together in one sheet, "Modifier…".
- A recipe's allergens and values are drawn from its components. They show in the narrow column of the technical sheet, the allergens as tags and a piece's values in four lines. Each has a "Détail…" that opens a sheet: the allergens with the component that brings each, what the recipe does not contain and each component's allergens; the values per 100 g and per piece, and what each component brings.
- A third tab beside "Fiche technique" and "Édition", "Étiquette", keeps every detail: the allergens, the values table, what is still to type, and the product label as it prints.
- "Imprimer…" there offers three formats: the poster of the allergens (A4), the window labels (8 to an A4 sheet) and the product labels with ingredients and values (21 to an A4 sheet). A sheet of labels mixes recipes: the tab's recipe first, others added, each with its number of labels.

### One product label

Decided by Bram on 2026-12-04, on Claude's proposal of the same day. There is one product label: the one milestone AL draws from the recipe (its ingredients by weight, the allergens in bold, the values per 100 g), printed on A4 sheets from the tab "Étiquette". The idea of the labels of the laboratory (the catalog's "Labels for takeaway and grocery") is no second label but this one completed: a name of sale, a net weight, how to store it, the lot and the use-by date of the batch, and the label printer beside the A4 sheets. Its mockups start from AL's label.

### The drinks in milestone M2

Decided by Bram on 2026-12-04: "la partie recettes des boissons devrait arriver rapidement aussi, même avant M4 pour l'intégrer dans le prévi aussi". Asked where to place it, he chose "Dans M2". The order of the milestones does not change.

- A drink is a recipe of one cup, in a category "Boissons", with its full cost and its margin per channel, like any recipe. The forecast of M4 counts the drinks like any recipe.
- As the mockup draws it, to validate with it, a component can be "sur demande, hors coût" (the milk offered with a tea): it is on the recipe and its sheet, its cost is shown, and it is not counted in the recipe's cost.
- The idea mockups of the cost of a cup become the M2 screens `Boissons` and `Boisson-tasse` (`docs/design/prune-a/build/screens-m2.mjs`), validated with the other mockups of M2.

### The tickets of M2 rewritten for the Rust core and Prune A

Claude's calls, 2026-12-04, when Bram asked to rewrite the tickets of M2 at once ("On rewrite M2 de suite"); Bram can reverse each.

- The criteria use the figures of the core's example data; a Prune A mockup gives the layout and the wording, and the evidence compares what both show. The core's exact figures replace the mockups' rounded ones (2,79 € for 2,80 €, 72,2 % for 72,3 %, 16,5 % for 16,6 %).
- The example data change: the citron vert gets an offer at 2,00 € / kg, which makes the tart complete; the entremets takes the role of the incomplete recipe, its purée de framboise without a price replacing the gelatine ("au moins 16,65 €", where the mockup draws 21,40 €); the bases get the induction hob and the mixer on their steps, so that the tart's figures of the mockups hold (3,74 €, 44,93 €).
- No phone and no narrow window (P-12); whatever was per account is per station; the connector's tools are those of the local MCP server; Rentabilité is an area of the sidebar with Canaux, Établissement and Appareils, ⌘3 opening Canaux; a fixed charge has no note.
- The venue is made by the core when it opens a database without one, or imports an export of M1, with the system's time zone, subject to VAT and without a name; a name once given cannot be emptied. The time adapter reads the venue's zone at each reading, so the application and the MCP server agree without a restart.
- A charge that stops gets an amount of zero from its day; deleting a charge is for one typed by mistake, with the banner "Annuler" (P-16).
- No deletion of an appliance or of a channel in M2 (Q-1105). A step whose name matches an appliance, accents and case ignored, uses it.
- A channel is created by its name alone, its VAT, flat amount and target optional. A product with no rate of its own and none on its channel has its price excluding VAT missing. A sold recipe's yield cannot become a mass or a volume, and a sold article cannot become packaging; the refusal names the channels.
- An incomplete cost gives no minimum price, and its channel cards say "au plus" for the margin. "Relier" opens Appareils, "Le saisir" the screen where the missing setting is typed.
- The labour switch is the toolbar button "Main d'oeuvre", remembered by the station, with "Avec la main d'oeuvre ⇧⌘L" in the menu Présentation. "À regarder" replaces "À compléter" in the sidebar.
- A component on demand is set from the right-click of its row, which the mockup does not draw; the table "Ce qu'il y a dans une tasse" shows under a category whose recipes all yield one cup.
- The splits: CPT-11.8, CPT-11.9 and CPT-11.10, CPT-12.7 to CPT-12.9, CPT-13.7 to CPT-13.11 and CPT-14.12 were split by layer from the tickets written for the web, as the port of M1 was; CPT-14.13 and CPT-14.14 are the drinks.

Decided by Bram the same day on the two points left to him: "Rouge comme Q-1009, et le nom seulement sur Établissement". A margin rate under its target is red however close it is, amber staying for an incomplete cost, and the mockups now draw it so; the name of the venue is typed on Établissement alone, and the Réglages lose "Nom de l'établissement".

### The mockups of the drinks, M3 and IA validated

Decided by Bram on 2026-12-04: "M2 : je valide les maquettes boissons. M3 : je valide les maquettes. AI : je valide les maquettes."

- The drinks of M2 (`Boissons`, `Boisson-tasse`), the screens of M3 (`screens-m3.mjs`) and those of IA (the page "IA" of the canvas) are validated. The tickets of M3 and IA stay titled in their epic until the milestone approaches (Q-603).
- The point left in epic 16: a single price change asked by the assistant is not a request. It is applied at once, as Q-209 says, and sits in the journal. The requests keep the deletion, the bulk change of 6 prices and the recipe written in one call, all three covered by Q-209 and "A recipe in one write". `Activite-demandes` now shows three requests and the price in the journal.
- R1 is done (Bram, the same day).

### The exports of M4, every PDF made in the core, the labels of AL and the invoices of M5

Decided by Bram on 2026-12-04, on Claude's recommendations of the same day: "Pour M4, ok pour tes 2 suggestions. Je pense que tout impression PDF (étiquettes, fiches) devrait aussi passer par cet outil pour mieux maîtriser, non ? AL : OK. M5 : OK."

- **The Excel workbook** of the forecast is written by the core with `rust_xlsxwriter`, so the local MCP server can export it too. The version is chosen when CPT-27.15 is written.
- **Every PDF is made in the core with Typst** (`typst` and `typst-pdf`, as a library): the dossier of the forecast, the technical sheet, the poster of the allergens and the labels. Typst lays out the pages, repeats the head of a table and places a label to the tenth of a millimetre, on every Mac, High Sierra included, where WebKit prints nothing before macOS 11 and repeats no table head. The application prints the PDF through the system's print sheet or saves it. The engine is built as its own crate from its first line. This replaces the webview print planned for CPT-07.7 ("Printing" in options.md and the calls on CPT-07.7 above), which is rewritten before it starts; the screens and the layouts drawn stay.
- **AL, the label.** An article has an optional name for the label (a variant of its name, "farine de blé" for "Farine T55"), its name by default. The values per 100 g use the weight of one baked piece, or of the whole cake, typed on the recipe after weighing it once; until it is typed, the values are incomplete. The research of the same day on the rules (Regulation (EU) 1169/2011 and the Code de la consommation, R412-11 to R412-14) is taken as the frame:
  - sold loose, packed at the customer's request or prepacked for direct sale, a product shows its name and its allergens on it or next to it; the poster of the fourteen allergens alone does not do it, and serves the tea room as the written notice of R412-14;
  - a craftsman selling his own products is very likely exempt from the nutrition declaration (Annex V, point 19, no figure given); the values printed are voluntary and then follow its order and rounding;
  - the product label of AL serves direct sale; a product prepacked for any other sale needs the net quantity, the date, the storage and the operator's address, left out of AL;
  - "peut contenir" is voluntary and must not mislead; the text of the product label is at least 1.2 mm high (x-height);
  - the articles of the regulation are checked on EUR-Lex and Légifrance before CPT-26.8 and CPT-26.12 are written.
- **M5.** The mockups are validated. The price kept from an invoice follows the venue: including VAT for a venue without VAT, which cannot recover it, excluding VAT otherwise. A photo from the iPhone arrives as in IA1, by AirDrop then a drop on the window; the menu loses the capture from the iPhone. The files of the invoices are kept beside the database and carried by the export of the data, as the proof of each price.

### The forecast, redrawn from a spreadsheet

Decided by Bram on 2026-12-04, after comparing the proposed mockups of M4 with a forecast he had made in a spreadsheet (charges, investments and turnover in two workbooks, kept private). He followed Claude's ten recommendations and gave his status: no VAT (franchise). The forecast was redrawn in `screens-m4-next.mjs`, shown on the canvas page "En cours" until he confirmed it.

1. Each sale is forecast the way it is sold, chosen per sale: visitors a day times an average basket (the basket made of products, so its cost and time come from the recipes), pieces per product, gatherings (dates times participants times a price, a formula of recipes for the cost), or an amount over the year spread by month (what sells without a fixed product: weddings, private events).
2. The calendar replaces the share of the typical month: the days open each month (a month closed, half days counted) and the season, which sets the visitors a day.
3. Gatherings and amounts over the year as in 1; an amount's cost follows the products of its channel.
4. Investments are a list by category: a low and a high estimate, the amount kept, a status, a note and an optional depreciation period. Depreciation counts in the result, not in the cash plan.
5. Charges: those of the venue, those of each year paid in their month, those in a share of sales (the card payment fee), and those of the start (deposit, starting stock, setting up). A dated charge changes its amount (a rent that rises).
6. The person gives a contribution rate, on turnover or on their pay as their status says, and the net pay they aim for. The screens show the result, the contributions and what is left, against that aim and the target hourly rate. The tool decides no rate.
7. Three years: the first month by month, the next two by a change in % and the dated charges.
8. VAT follows the venue's setting: without VAT nothing says "hors taxes"; with VAT the cash plan shows the VAT paid each month or quarter.
9. A loan has an amount, a rate and a duration; the schedule is computed, the interest in the result, the capital in the cash plan, beside the person's own contribution.
10. Every assumption may carry a note saying where it comes from, carried into the export.

The typical month gives way to a summary of the first year; the scenarios, the incomplete cost and the Excel export stay, the export following a bank's file (income statement over three years, cash plan, financing plan, break-even, assumptions with their notes).

The same day, after the first mockups, Bram took these further choices:

11. A charge has, like an investment, a low and a high estimate, the amount kept, its source and a note. A dated change is set in the charge's own inspector: from a month on, another amount.
12. Staff: a person paid by the hour (an hourly cost with its contributions, hours for each month) or a helper paid at each date of a gathering. Staff is a line of its own in the result and the cash plan.
13. The charges in a share of sales are a list: a rate on some sales (the card) or on all (hygiene and upkeep outside the recipes).
14. Financing is a list beside the person's contribution: loans (a bank loan, an honour loan without interest, each with a rate, a duration and a deferral) and aids, each paid in its month. An aid counts in the cash plan and the financing plan, not in the result.
15. Every assumption carries its source: measured, contract, quote, survey, estimated, to estimate. The summary shows the share of turnover measured on past sales and the share of spending on quotes or contracts.
16. A sale may carry last year's figure for reference, and an amount over the year may take last year's monthly spread. Importing the till's sales history is not planned.
17. The growth of years 2 and 3 is each year on the one before.
18. Besides the Excel workbook for the accountant, a PDF dossier for the bank, in A4 landscape, thirteen pages before any page that goes on: a cover with the key figures; the project, written by the person at export, with the turnover of each month by sale; the sales one by one, then what each brings and keeps and each month; the assumptions written as sentences with their sources, the sales then the calendar and the charges; the charges with their ranges and sources; the income statement and break-even; the cash plan, then the account at the end of each month as a curve with its lowest point, its highest and the year end; years 2 and 3 in brief, money in, money out and the end of each month; the financing; the scenarios, as many as the person keeps, each with its column and its line on the account curve (solid for the base, then dashed, dotted, dash and dot, so they read apart in black and white; with more than one, the figures of each month sit in a row per line under the curve, not on the lines), and what the pay and the cash become if sales vary. The Excel workbook keeps every figure the dossier gives, with a cash sheet for each of the three years, and is laid out to be read as it opens: no gridlines, a tinted head and tinted totals, figures aligned right with their heads, the values the person typed in blue, the same red as the dossier for trouble.
19. A sale by market is forecast either product by product or as one amount per market, its costs following the products of its channel; the person switches at any time.
20. The PDF dossier is written for any reader (a bank, a town hall, a partner): in the third person, never "you", and it does not name Comptoir; its footer gives the date it was drawn up. Each page opens with one sentence to retain, computed by the core. It carries the venue's logo and colour from Établissement: a coloured cover and a thin colour rule on each page, the charts in one colour, and nothing said by colour alone, so it reads the same printed in black and white. Nothing ever runs past a page: a part that does not fit moves whole to the next page, under the page's title and "(suite)", and a table longer than what is left breaks between two rows, its head repeated and its total on the last part; the type never shrinks to fit and a row never breaks. In every table a column of figures is as wide as its longest figure, the months or the years side by side share one width, and the labels or the long text take the rest. A figure that tells of trouble when it is under zero (the cash, the result, the pay) is printed in red with its minus sign, so it still reads in black and white; a charge, negative by nature, stays black, and nothing is printed in green.
21. The assistant serves the forecast in four ways, under the rules of the assistant (nothing leaves the Mac without a gesture, the sheet says what leaves and what it costs, Comptoir computes every figure, what is kept goes through the usual commands): a forecast made in a spreadsheet becomes a draft, each value keeping its cell as source and what does not hold flagged (a total that is not the sum of its lines, a typed payment, sales in a closed month, a charge already counted in the recipes); "Relire" gives remarks, not corrections; the export proposes the presentation text of the dossier; and a sentence in the palette becomes a scenario, with what it gives computed before it is created.

Confirmed by Bram on 2026-12-04: "c'est validé". The redrawn screens replace those of M4 in `docs/design/prune-a/build/screens-m4.mjs`, on the page "Jalons suivants" of the canvas, and the page "En cours" is empty. Epic 27 is rewritten on them, its tickets titled until M4 approaches; the four uses of the AI go with milestone IA (CPT-27.18).

The same day Bram chose how the redrawn forecast keeps the incomplete cost ("Le redessiner", rather than blocking the computation): a sale whose cost lacks a price is computed without it and says so. The costs read "au moins", the margin, the result and what is left "au plus", in the warn tone, and the break-even can only be higher; the summary names what is missing with "Donner un prix", the sale reads "Coût incomplet" in Ventes, and the export stays possible, its sheet saying what is missing and the dossier and the workbook saying it in a note. Mockups `Previsionnel-incomplet`, `Previsionnel-ventes-incomplet`, `Previsionnel-export-incomplet`; ticket CPT-27.9.

### IA1 merged

Decided by Bram on 2026-12-04, once the follow-ups of Prune A were merged: "Tu peux merge la stack IA1 aussi comme ça la pile repart d'un main propre". The stack of epic 24, CPT-24.1 to CPT-24.9, is merged into main by squash, before the pastry chef's test of the flow, which stays a human test of IA1 (`tickets/milestones.md`); the stack of the redesign starts again from main. For IA1 this replaces "When IA1 and the redesign are merged"; the redesign's stack is merged when Bram says.

### The icon of an article and its lexicon

Claude's calls, 2026-12-04, for CPT-25.7; Bram can reverse each.

- The lexicon is the keywords `packages/icons/src/catalogue.json` gives each icon, the words of its name in each of its places (an icon that also stands for an allergen adds the words of that name), read by a crate of its own, `comptoir-icons`, which embeds the catalogue at build. A word and a keyword are compared folded as a search folds a name (accents, ligatures, capitals), each in the singular by dropping a last `s` or `x` from a word of more than three letters, and the little words of French (`a`, `au`, `aux`, `avec`, `d`, `de`, `des`, `du`, `en`, `et`, `l`, `la`, `le`, `les`, `pour`, `sans`) are left out of both.
- When several icons match, the one matched by the earliest word of the name wins; among those, one whose keywords the name holds all, then the one that matches the most of them, then the first of the catalogue. "Pain au chocolat" gives the pain au chocolat and not the bread, "Sucre d'orge" the sucre d'orge, "Thé vert" the tea in leaves.
- An article whose name suggests no icon takes its type's: `wheat` for an ingredient, `package` for packaging, `the` for a product resold as it is, the icons the screens give the types.
- The icon is changed through the field `icon` of `change_article`, the command and the MCP tool, rather than by a command of its own named `change_article_icon`: one change of an article is one entry of the journal, whatever its fields. A new name keeps the icon.
- The migration adds the column, null for the articles kept before it; the application gives each the icon its name suggests, or its type's, as it opens the database after its migrations and as an import brings an export to the current schema, since the lexicon is Rust's and not SQL's. It is not journaled: no person changed the article.
- Activité says a change of the icon on the line "Icône", each icon by its French name.

### The hues and icons of a category

Claude's calls, 2026-12-04, for CPT-25.8; Bram can reverse each.

- The table of P-10 is applied as written: every colour and every icon keeps its key, `layers` the one icon outside the catalogue. The migration (0014) only widens what the table `category` accepts.
- The table keeps checking the colour, now one of eight, and no longer checks the icon: the application checks it against the catalogue it was built with, as it does the icon of an article. A check listing the 171 keys would have to be rewritten by a migration at each change of the catalogue.
- SQLite changes no constraint, so the migration rebuilds the table. A recipe's category is set aside and given back around the drop of the old table, rather than turning the foreign keys off: that cannot be done inside the transaction of a migration, and a foreign key broken by the drop counts even when its check is deferred.
- On the wire the icon of a category is a text, the key, rather than an enum of 172 names; the interface draws a key it does not know as the layers. The form of a new category still offers the eight icons of before, until the grid of the catalogue (CPT-25.18, CPT-25.24).

### The icon of a recipe

Claude's calls, 2026-12-04, for CPT-25.9; Bram can reverse each.

- A recipe given no icon takes the one its name suggests, by the lexicon of the articles, or else its category's, which may be `layers`, or else, in no category, the chef's hat (`chef-hat`, "Toque"), the icon of the catalogue that says a recipe.
- A recipe can be created in a category: `create_recipe`, the command and the MCP tool, takes `categoryId` and `icon`, so that the icon of its category is known at its creation. A category given that no one has is refused (`unknown_category`). The example data creates each recipe in its category rather than creating it and then putting it in one.
- The icon is changed through the field `icon` of `change_recipe`, as for an article, rather than by a command of its own: one change is one entry of the journal. A new name or a new category keeps the icon.
- A copy keeps the icon of its original rather than the one its name suggests: the name of a copy is that of its original with a number, and an icon chosen by hand would otherwise be lost. A recipe from a draft takes the one its name suggests, or its category's.
- The migration (0015) adds the column, null for the recipes kept before it; the application gives each its icon as it opens the database after its migrations and as an import brings an export to the current schema, without a journal entry.

### The counts of the sidebar

Claude's calls, 2026-12-04, for CPT-25.10; Bram can reverse each.

- `read_sidebar` answers every category, in its order, a category without a recipe included with `0`, so that one just created can be reached from the sidebar; the chips of the list of recipes keep only the categories that hold a recipe. The recipes in no category have no entry.
- "À compléter" is always answered, `0` for none; whether the sidebar shows it then is the screen's choice (CPT-25.16).
- A count is a number alone, written as the chips write theirs (`12`), without its noun: the sidebar puts it beside the name of its entry.
- The read reuses the reads of the lists (the recipes with their material costs, the articles, the suppliers) rather than counting in SQL: the counts are those the lists show, "À compléter" depending on the costs. The interface is to ask it again after each write, from the screens of the sidebar.

### The count of each actor of Activité

Claude's calls, 2026-12-04, for CPT-25.11; Bram can reverse each.

- The count of an actor is the number of its entries in the journal, each a change the page lists, written as a number alone (`5`); the system, one actor on every station, counts its entries on all of them.
- `JournalActors` gives each actor as `{ actor, countShown, hue }`, the actor as a change says it, rather than adding the count and the hue to `JournalActor`: a change says its actor without a count.
- The hue of a badge follows the kind of the actor: `slate` for the person of any station (P-20), `blue` for an assistant, `grey` for the system, as the table of the badges of Prune A gives them.
- The port of the journal answers each actor with its count in the same read (`ActorWithItsEntries`), one `GROUP BY` on SQLite. The Activité page keeps its chips without a count until its screen (CPT-25.22).

### The journal read by write

Claude's calls, 2026-12-13, for CPT-16.16; Bram can reverse each.

- A write is told by its lead, the entry the use case names (`Entries::record_lead`), whose identifier becomes the write's; a write that names none keeps the identifier of its first entry, as CPT-16.6 laid down, and older writes stay named by their first entry. The recording order does not change, since the undo of CPT-16.18 reverses it. The lead is the recipe of a recipe created from a photo, after the articles and the category it creates, and the object a multi-entry deletion deletes: the recipe after its components and its steps, the article after its variants and its offers, an offer or a variant after what it carries, a fixed charge after its amounts, a sale stopped after its packagings, the merged article after the offers and the components the merge moved.
- Choosing the packaging of a product, which deletes the packagings it replaces then creates the one chosen, is told by the packaging chosen.
- The detail of a change keeps the fields of the object it is told by, as an entry said them, then the other objects of the write counted by kind in the order of their first entry: a recipe created with a yield says `Rendement : 24 financiers. 4 composants, 2 étapes.`, where `Activite-demandes` draws the counts alone. An object is counted once whatever its entries in the write; the object the change is told by is not counted.
- Each kind is counted by a noun of the glossary where it has one, with its plural (`composant`, `étape`, `offre`, `canal`, `canaux`; production hours as `saisie des heures de production`, `saisies des heures de production`, the glossary's term kept and the noun counted the entry typed, as "non saisi" says it elsewhere), otherwise by the word the screens use (`prix`, as the supplier report counts its prices, `variante`, `vente`), and `objet` for a kind the journal does not tell.
- The mark of the next page is the recording number of the first entry of the page's last write, so a page asked after it starts with the write before; the count of a page added (`3 modifications de plus.`) counts writes.

### The journal searched

Claude's calls, 2026-12-13, for CPT-16.19, taken by the lead on the review of its pull request; Bram can reverse each. The ticket's criteria are amended to match in the same pull request.

- A searched page asks no more statements than a page without a search, and a number that does not grow with the journal: two, the values that name every entry of the journal read in one statement, then the page of the writes found, named from that read, where a page without a search asks the page and one per level of names (three for a page of recipes). Asking as many as a plain page would need the names folded in SQL, which the SQLite of the application cannot do. The first statement reads the whole journal, 0.3 s for 200,000 entries.
- A search follows the rule of the ticket's scope: a write comes when one of its entries names an object, at that entry, by a name that holds the text. An object named by the article searched is found too: a component of a recipe made of it, a variant of it, a sale of it, a packaging made of it. On the example data, "beurre" gives the article Beurre doux 82 %, its offers, its prices and the components of the recipes made of it.

### The undo of a write

Claude's calls, 2026-12-13, for CPT-16.1; Bram can reverse each.

- When several later writes changed the objects of a write, `changed_since` names the latest of them, the one to undo first ("Annule d'abord ce changement-là"), with the first object of its entries that the write is about.
- The later writes net out with their undos, taken by the lead on the review of the pull request: a later write undone by a later undo still in effect no longer counts, nor does that undo, and an undo of that undo puts the later write back, as that undo of the undo. A write is refused only for a later write still in effect, the latest named. So a note changed by A, then by B, B undone: A undoes; B undone then brought back: A is refused, naming the write that brought B back.
- A write undone, whose undo is in effect, has nothing left to undo (`nothing_to_undo`): it comes back by the undo of its undo ("Rétablir le changement"), which then stands as a later write of its own.
- A later entry that names, as its owner, an object the write created is about that object: a price of an offer the write added, a variant of an article it created. Undoing the creation would delete them with it, so the write is refused as changed since. An offer of an article, a variant pinned by an offer, a component of a recipe are left to the deletion's own refusal (an article in use).
- The undo of a change takes back the value each field had before, by the rules of the change of its kind: an article through those of `change_article`, so that it does not become packaging while a recipe uses it as an ingredient, nor change what a channel sells; a supplier through `change_supplier`, a price through `correct_purchase_price`, a variant through the variants of its article, each refused with their refusal or `name_taken`. An offer, which no one change covers in every field, is written back as it was. Once a write is undone, the offers of each article it was about must follow the variants of that article, as an offer added must, or the undo is refused (`OffersOfTheArticle`): the first variants of an article undone after a third was added.
- A write of Purchasing that moved an offer to another article, alone or in a merge, and a write that holds an object of another context, are refused by the undo of Purchasing as `across_contexts`, not `not_undoable`, which stays a write of the system: the undo of a write across contexts (CPT-16.18) lifts it, back through the rules of the move and of the merge. Taken by the lead on the review of the pull request.

### The undo of a write in Recipes

Claude's calls, 2026-12-13, for CPT-16.7; Bram can reverse each.

- A later write that adds a component or a step to a recipe the write created, or puts a recipe in a category it created, is a later change of that write (`changed_since`): its entries name the recipe or the category as their owner (`recipeId`, `categoryId`). A recipe another holds since, and a recipe sold since, are left to the refusal of the deletion of a recipe (`recipe_in_use`, `recipe_sold`), as the ticket asks.
- A recipe created, alone or by a duplication, is undone by the deletion of a recipe, with the components and the steps it was created with, one write led by the recipe; its undo brings them back under their identifiers, as the undo of a deletion does.
- A category created is undone by its deletion when no recipe is in it, the categories after it each moving one place closer with an entry of its place, as a move journals them; the undo of that undo brings it back at its place. No screen and no operation deletes a category otherwise.
- The undo of a move of the steps writes back the order before. A step added to or removed from that recipe since is a later change of the move (`changed_since`), as the order it would write back no longer holds the same steps; a move of a category goes back by the rules of a move, the category that went furthest moved back to its place.
- What a write changed goes back through the use case of its change, refused as that change is: a yield that would change dimension while another recipe holds the recipe, a quantity of another dimension than the yield of the recipe nested, a name taken. The appliance of a step goes back as it was held, by its identifier or as a name without an appliance, never looked up by its name: the undo of a linking of steps gives them back their name, though an appliance of the venue has it, and a name never comes back linked to an appliance it was not.
- A write that points components at another article (a merge) or holds an object of another context, the sales of a copy among them, is refused `across_contexts` until CPT-16.18.
- An undo that would record no entry is refused `nothing_to_undo`, in every context (`unless_it_wrote_nothing`, Purchasing included): what the write did is gone or as it was already, so there is nothing left to undo, which is what that reason says of a deletion already undone; a new reason would tell the person nothing more. A later write that the rule of `changed_since` does not name stays possible, and an undo that writes nothing never says it undid.

### The undo of a write in Profitability

Claude's calls, 2026-12-13, for CPT-16.8; Bram can reverse each.

- A later write that adds an amount to a charge the write created, a packaging to a sale it made, a product sold on a channel it created, or a step that uses an appliance it created, is a later change of that write (`changed_since`): their entries name the charge, the sale, the channel or the appliance as their owner (`chargeId`, `saleId`, `channelId`, `applianceId`). Undoing the creation would otherwise delete them with it, or fail on them.
- A channel or an appliance created is undone by its removal, which no screen and no operation offers otherwise until CPT-16.20 (Q-1105): a product sold on the channel since or a step that uses the appliance since refuses the undo first (`changed_since`), and the stores keep a channel that sells (`ChannelSells`). A Profitability store does not read the steps of Recipes: an appliance a step uses fails on the foreign key of the steps, as an error, until CPT-16.20 brings the port that names the recipes. The undo of that undo brings it back under its identifier with the value every field had, refused as `name_taken` when another has its name since; a channel comes back at its place, its deletion keeping its own position (`position`), the number that orders the channels: it goes back before every channel whose position is greater, so that channels removed come back in their order whatever the order of their undos, a channel that has its position since moving one on; a deletion without it comes back after every channel.
- A charge created with its first amount is undone by the deletion of the charge, one write led by the charge; a sale made by stopping it, led by the sale; a dated value set by its removal; an amount or a packaging added by its removal, refused as those removals are (a charge left without an amount).
- What a write changed goes back through the use case of its change, refused as that change is: a name taken (`name_taken`), a charge left without an amount, a value out of bounds. A dated value goes back on its own date under its identifier, never moved to another date nor merged with one; a dated value or an amount removed comes back on its date, refused as `place_taken` when that date has one since, and a packaging removed after those its sale has, refused as `place_taken` when its article packs the sale since and as `gone` when the sale is gone.
- The ticket's "an appliance linked to a name" is a write of Recipes: the steps linked are `recipe-step` entries, which the undo of Profitability refuses as `across_contexts`, and the undo of Recipes gives them back their name (CPT-16.7, `a_linking_of_steps_undone_gives_them_their_name_back`). An appliance created with the steps of its name linked is a write across the contexts (CPT-16.18).
- The first name of the venue does not undo: a venue keeps a name once it is given, as the change of the venue asks. Its later names undo.
- What a write deleted comes back last, in the order the write recorded it, after what it created was deleted and what it changed changed back; an amount or a packaging deleted with its charge or its sale comes back with it, led by the charge or the sale, as the undo of a deletion brings them back.
- The undo of a deletion from its banner undoes the whole write when that write did more than delete the object with what it carries (a charge's amounts, a sale's packaging): a packaging chosen in the pop-up of a row, which removed the others, goes back whole through `undo_profitability_write`, the one chosen removed and every one removed back. So the journal never tells a write undone that is undone in part, and its other removals stay undoable. Taken by the lead on the review of the pull request.
- `undo_profitability_deletion` gains the removals of an amount, of a dated value and of a packaging, so the banner of each removal can undo it once the commands carry them (CPT-16.9).

### The undo of a write across contexts

Claude's calls, 2026-12-13, for CPT-16.18; Bram can reverse each.

- The app crate undoes every write, of one context or of several, in one unit (`undo_write`): its entries are cut into runs of one context in the order of their recording, and the runs are undone the latest first, each by its context through its own rules. So what was created last is deleted first and what holds another comes back after it: the recipe of a draft before the articles it created, the sales of a copy before the copy, and their undo brings the articles back before the recipe that holds them. The undo of each context alone (`undo_purchasing_write`, `undo_recipes_write`, `undo_profitability_write`) still answers `across_contexts`; CPT-16.9 wires `undo_write` to the commands.
- A move and a merge are undone by taking each offer they changed back as it was, its article, its preferences and its variant, under the rules of a move (`ArticleOffers::taken_back`): an article, or a variant, left with offers and no preferred one, or with two, is refused `preferred_offer_with_others`, and an offer whose pack no longer converts `pack_does_not_convert`. An offer added since to the article a carton was moved to is not a later change of the move, which is about the carton alone, but it would be left the only offer of that article without being its preferred one: the undo is refused rather than giving that article a preferred offer the person did not choose, or the article the carton goes back to two.
- A merge's article comes back first under its identifier, though its deletion is the merge's last entry, then every component the merge pointed names it again by its identifier, its quantity, its note and its pin kept, then its offers go back to it, its preferred offer and the kept article's as they were. The undo of that undo merges them again: the offers back on the kept article, the components pointed at it, the article deleted.
- A component pinned since on an offer that a move or a merge moved is a later change of that write (`changed_since`, `OwnedBy` on `offerId` with `or_changing` on `articleId`): undoing it would leave the pin on an offer of another article.
- A later write that gave an article a draft created an offer leaves it in use: the undo of the draft is refused as the deletion of an article in use is, and the recipe it deleted first in the unit is kept with the rest.

### The undo of a write, its operations and commands

Claude's calls, 2026-12-13, for CPT-16.9; Bram can reverse each.

- Whether a write undoes is read by undoing it in a unit that keeps nothing (`whether_it_undoes`): `read_write_to_undo` answers what `undo_write` would, the rules of each context included, without a second set of rules to keep in step. It is a stated exception to the rule that a read never takes the write lock, never in a write unit ending in `Undo` (engineering.md, the reads of one snapshot): the dry run begins `BEGIN IMMEDIATE`, and while another write runs it waits the busy timeout, then answers `database`, a read that failed, to try again.
- `UndoReason` gains `changed_since`, `not_undoable` and `refused_since`: the last says a refusal of a context by its own rules, an article used since, a recipe sold since, which no other reason names. The undo of one context alone answers `across_contexts`, which no command asks since CPT-16.18: said `not_undoable`. The banner of a deletion answers these reasons too, where it answered `nothing_to_undo`. A refusal of the undo of a write is a kind of its own, `write_not_undone`, with its reason as data, as `deletion_not_undone` is for the banner.
- The sentences of a write that does not undo are written by the core (`notUndone.said`, and `said` beside the reason of `write_not_undone` and of `deletion_not_undone`, which the banner shows): the web keeps no text of a reason. A write with nothing left to undo says `Ce changement est déjà annulé.` when an undo undid it, `Ce qu'il a fait n'est plus là.` when what it did is gone or was put back by hand, `Ce changement n'est pas dans le journal.` for an identifier no write has, the same sentences when `undo_write` refuses as when the sheet reads it, and a deletion already back `C'est déjà revenu.`. A later change names its object as a sentence names it (`Crème citron`, `Le prix de Beurre doux 82 % chez Laiterie exemple`) and its time, with its day when it is not today.
- The sheet's sentence is written for a write of one price of one offer, created, deleted or corrected (a correction, which journals its amount alone, read with the offer of the price as it is now): `Le prix de 9,70 € du 30 nov. est retiré : 9,40 € redevient le prix actuel de Beurre doux 82 %.`, then the recipes whose cost changes counted. Any other write is said by its lead (`Ce qui a été créé est supprimé : …`, `Ce qui a été supprimé revient : …`, `… revient à ce qu'il était`), the other objects counted, then the recipes it reaches counted (`3 recettes sont concernées.`).
- The recipes an undo changes are costed for a write of purchase prices, at the unit price each offer would have once the prices come back (`read_prices_undone` of Purchasing, then `OffersAtAnotherPrice` with the prices after), and for a write that only changed which offer of an article is preferred (`OfferMadePreferred` with the offer preferred before). Any other write names the recipes its objects reach without a figure: a recipe, or the recipe of a component or a step, through the recipes that hold it at any depth, an article, of an offer, a variant or a price too, through the recipes that hold it. An offer left without a unit price once its prices come back (its only price taken away) has no cost to give: its recipes are named without a figure too. A choice of preferred offer in a variant is costed as the variant's, of the article only when its `isPreferred` changed.
- The inspector's value of a price written is the current price before and after the write (`Prix`, `9,40 €` then `9,70 €`), as `Activite-annuler` draws it, rather than the price created alone; any other value is written as the detail of its line writes it.
- The journal marks each change with the write it undoes (`undoes`) and the write that undid it, when that undo is still in effect (`undoneBy`). They are read in one statement after the page (`undos_of`, a recursive read of the undos of the page's writes and of their undos), so the reads the earlier tickets count are unchanged, through a partial index on `undoes_write_id` (migration 0031), which holds the entries of the undos alone. The verb `a annulé un changement de` is a text of the interface, chosen by `undoes`, as the other verbs are chosen by the kind and the action; the detail of an undo line is the detail of its lead entry, written by the core.
- The banner of a deletion of Purchasing undoes the whole write that deleted the object when that write holds more than the object and what its deletion removes with it (a variant of the article, a price of the offer), through `undo_write`, as Profitability's does since CPT-16.8: the banner of the article a merge deleted undoes the merge.
- The banner gains the removals of Profitability alone, `fixed_charge_amount`, `target_hourly_rate`, `production_hours`, `kwh_price` and `packaging`, as `DeletedKind`s.

### Deleting a channel or an appliance

Claude's calls, 2026-12-14, for CPT-16.20; Bram can reverse each.

- A channel is deleted while it sells nothing (`delete_channel`), an appliance while no step uses it (`delete_appliance`), each in one unit and one entry holding every field, a channel's with its position, through the removals CPT-16.8 brought (`remove_channel`, `remove_appliance`). The banner undoes either (`DeletedKind` gains `channel` and `appliance`) through `undo_profitability_deletion`, a channel back at its position, refused as `name_taken` when another has its name since. This supersedes "No deletion (Q-1105)" in the calls of 2026-12-05 for CPT-11.2 (the appliances) and for CPT-13.1 (the channels), and, in the calls of 2026-12-13 for CPT-16.8, "until CPT-16.20 brings the port that names the recipes": the port is here, and an appliance a step uses is refused as a value before the store is asked.
- The recipes whose steps use an appliance come through a port of Profitability (`RecipesUsingAnAppliance`) that the app crate composes on `RecipesAndPurchasing` from the steps of Recipes, read inside the unit that deletes, so that Profitability never reads the store of Recipes. The products a channel sells are read by a port of the sales store (`SaleRepository::products_sold_on_for_change`) in the same unit, only once the removal answered that the channel sells, and named through the products to sell (`ProductsToSell`).
- The refusals are values, `channel_sells` naming the products and `appliance_in_use` naming the recipes, each once. The products are in the order the products of a channel are listed in (their names in French, a recipe before an article of the same name, then their identifiers), the recipes in the order of their names in French then their identifiers. The core writes the sentence (`said_selling`, `said_in_use`: three named, then how many more), and the data carries the list and the names joined as French writes them (`productsShown`, `recipesShown`), as the other refusals that name what they wait on do.
- The full cost still reads the appliances of the steps after the recipes, outside one transaction, and holds a step whose appliance is not found for a store kept corrupted (calls of 2026-12-05 for CPT-11.4): an appliance is deleted only once no step uses it, and no undo puts a step back on an appliance deleted since (below), so a step read never names an appliance that is gone.
- An undo of Recipes that would put a step back on an appliance deleted since, the undo of the deletion of a step or of a recipe, or of a change that took a step off it, is refused as `gone` ("its appliance is gone since"), read inside the unit through the port of the appliances Recipes already has (`Appliances::find_appliance`), rather than bringing the step back without its appliance: the undo would otherwise write a step the venue no longer has the appliance of, which SQLite refuses on its foreign key and memory would keep. Creating the appliance again does not bring it back under its identifier; undoing the deletion of the appliance does, after which the undo of the step goes through.
- The cases of the contract that delete a channel are in the suite of the sales (`sales_contract!`), run in memory and on SQLite (`crates/sqlite/tests/sales.rs`), since they need sales; those that delete an appliance are in the suite of the appliances.

### A day typed in French

Claude's calls, 2026-12-04, for CPT-25.12; Bram can reverse each.

- The kernel reads a day typed in French (`typed_day`): `30 nov. 2026`, `30 novembre 2026`, `30/11/2026`, `30/11`, `30 nov.`, with or without the full stop of an abbreviation, `1er` for the first, whatever the accents and the case of its letters, `fév.`, `févr.` and `février` alike. A day without its year is of this year at the venue. A year is written with four digits: `30/11/26` is refused rather than guessed.
- The form of the wire, `2026-11-30`, is still read, so the assistant's tools and every caller that sends it keep working.
- A text no day is read from is refused on the field of the day with the reason `not_a_day` and the sentence "Écris le jour comme 30 nov. 2026, 30/11/2026 ou 30/11."; a day read but out of range keeps its sentence of before.
- The prices of an offer answer `todayShown` (`30 nov. 2026`), which the field of the day holds, beside `today` as the wire writes it.

### An article created with its first offer

Claude's calls, 2026-12-04, for CPT-25.13; Bram can reverse each.

- `create_article` takes an optional `firstOffer`: its supplier, its pack as typed, the name of the pack, and the amount of the pack before tax as typed. The amount is optional too: an offer can be created without a price, as today. The price is dated today at the venue; another day is set on the article's page.
- The article, its offer, which becomes its preferred one as any first offer, and its price are written in one unit with their three entries in the journal, through the work each use case already does in a unit (`create_article_with_an_offer` in Purchasing). A refusal in the unit, an unknown supplier or a name taken, undoes all of it.
- A refusal of the offer names its field as the form of an offer does (`packSize`, `packSize.value`, `packName`, `amount`); a supplier no one has keeps its kind `unknown_supplier`, the sheet choosing it from a list.
- The MCP tool `create_article` does not take a first offer: the assistant adds an offer with its own tool.

### The export and the import from a page

Claude's calls, 2026-12-04, for CPT-25.14; Bram can reverse each.

- `start_export` and `start_import` start what the items of the menu start, the same function each, and answer once started: the panels and the dialogs that follow stay the shell's, modal on the window, and the page asks `read_last_export` again once the export is said done.
- The last export is kept in a file of the folder of the data, `last-export.json` beside `comptoir.db`, rather than in the database: it says what this station wrote, so an export does not carry it and an import does not replace it.
- Only an export written is kept: one cancelled or refused leaves the last one as it was. A file that could not be kept does not fail the export, already written.
- `read_last_export` answers the day at the station written (`2 déc. 2026`), the file whole and its name alone, or nothing before the first export.

### The search of "Aller à…"

Claude's calls, 2026-12-04, for CPT-25.15; Bram can reverse each.

- `search_everything` answers three groups, in this order: Recettes (the categories found after the recipes, as Prune A draws them, since 2026-12-04: "The gaps of the redesign follow the recommendation"), Articles, Actions, each kept only with a result. A name is found when it holds the text anywhere, whatever its accents, its ligatures and its capitals, as the searches of the lists find it; the names that start with the text come first, then the others, each part in the order of French. A group of recipes, of categories or of articles keeps its first six; every action found is kept.
- The detail of a recipe is its material cost per unit (`3,74 € / pièce`), preceded by `au moins` when it misses something; of a category, `catégorie, 4 recettes`; of an article, its unit price (`0,28 € / pièce`), or `sans prix`. An action has no detail but its keys (`⌘N`), `null` when it has none.
- The actions are those that need no page open: Nouvelle recette (⌘N), Nouvel article (⇧⌘N), Nouveau fournisseur, Exporter les données…, Importer des données…, Réglages… (⌘,), their keys read from the menu bar since CPT-25.27; Nouvelle catégorie is not among them, no screen creating a category but from a recipe (since 2026-12-04, as above). "Saisir un nouveau prix", which the mockup shows, needs an article: it is in the menu Article since CPT-25.27. A result says what it opens or runs (`found`: a recipe, a category or an article by its identifier, or an action by its key); the interface does it.
- An empty text answers the five recipes changed last, read from the journal (the latest entries of the kind `recipe`, each recipe once, those deleted left out), the latest first, then every action. A change of a component or of a step does not count: their entries name the component or the step, not its recipe.

### The list of recipes

Claude's calls, 2026-12-04, for CPT-25.16; Bram can reverse each.

- The sub-entries of Recettes are given to the sidebar by the list of recipes, which reads `read_sidebar` once its own read answered and again with it after a removal is sent; they leave with the list. A list not loaded shows none, as the mockup draws it, and the page of a recipe shows Recettes without them until its screen (CPT-25.17).
- A sub-entry leads to the home page with a parameter, `/?categorie=<id>` or `/?a-completer=`, so that the group shown has its address and the history; Recettes leads to every recipe. The search typed stays when another group is chosen.
- "À compléter" shows in the sidebar while a recipe is to complete, or while it is the group shown, its dot in the hue of the badge of an incomplete cost; a category without a recipe keeps its entry with `0` (CPT-25.10).
- The group "À compléter" holds the recipes whose material cost is incomplete, in the order of their categories, each card in the hue of its own category; such a recipe shows in its category too, as the counts of the mockup imply (its sections hold more cards than the 17 recipes). Its count ("1 recette") is written by the catalog from the number of its cards, the core writing none for it; the count of each category stays the core's.
- A category chosen shows its section alone, without "À compléter"; "À compléter" chosen shows that section alone, read with the filter `toComplete`.
- Where M2 puts the margin rate, the card of an incomplete recipe says "incomplet" in the tone of a warning, as the mockup draws it, and a complete one says nothing. Its foot is "Au moins : " and what the cost misses, the words the core writes before such a cost (`atLeastShown`) and what it misses (`missingShown`), the first letter made a capital by the stylesheet; the cost is the core's figure per unit, its unit written by the core with its slash (`/ pièce`), which `RecipeCard` now takes as written (`per`). A recipe in no category has a grey stripe and badge; an icon this version does not draw is the chef's hat.
- The search shows ⌘F in its field; the key itself comes with the menus (CPT-25.27, "Rechercher ⌘F"). What it keeps is said in a polite live region, shown to the eye only when no recipe matches or when the list could not be read again.
- A recipe created while a category is shown is created in it (`categoryId` of `create_recipe`), its icon then the category's when its name suggests none.
- The empty state shows the badges of the categories, the first five in their order, or the chef's hat in grey with no category; the sentence of the mockup (P-21); "Nouvelle recette" and "Importer des données…", which calls `start_import` and says under the buttons when the import does not start; then the one step of M1, "Les articles et leurs prix" ("Achats, Articles"), whose "Commencer" opens Articles. The toolbar says "Aucune recette" and holds no search.
- The list not loaded is an `EmptyState` in an alert, its red badge, its title and "Réessayer", "Nouvelle recette" staying in the toolbar as drawn; `EmptyState` takes its sentence as optional for it.
- The sheet of a new recipe is 480 wide, with the fields of before; Rendement, Unité and "Nom d'une pièce" share three equal columns, and the hint stays "Au pluriel, comme parts ou entremets.", shared with the page of a recipe, where the mockup says "Au pluriel". It opens empty each time.
- What opens from a control of a `Sheet`, the list of a select, opens inside the sheet: outside it, the list was out of the sheet's hold on the focus, which refused a press on an option, and out of reach of assistive technology under the modal sheet.

### A value edited in place, as Prune A draws it

Decided by Bram on 2026-12-04, asked whether the dotted line kept under a value edited in place was planned: "Oui, retire-le et suis Prune A, je veux du iso maquette, s'il y a un décalage, je tranche".

- A value edited in place (`InlineField`) and a text that opens a popover (`TriggerLook.Text`) are drawn as their text alone, as the mockups of Prune A draw them: no dotted line. Under the pointer the value shows a ground (`--track`), focused it shows the ring; a text that opens a popover takes the colour of the title under the pointer. A refusal keeps its red line under the value.
- Every screen is drawn as its mockup. A difference a ticket cannot avoid is put to Bram, who decides it; it is not a Claude's call.

### The recipe page and its inspector

Claude's calls, 2026-12-04, for CPT-25.17; Bram can reverse each.

- A screen of the routes says it is split (`isSplit`): the shell then gives it no `Content` of its own, and the screen lays out its `Split`, its `Content` and its `Inspector`. The page of a recipe and its sheet are split; the sheet keeps one `Content` until its own ticket.
- The toolbar holds the name of the recipe as a field edited in place, in the title; a name refused says why beside it, as before. Its subtitle is the category and the batch, each a text that opens its popover: the category opens the picker of before until CPT-25.18, the batch the yield. `TriggerLook.Text` is new in the toolbox for them, a text underlined with dots, 24 high. The badge is the icon of the recipe in the colour of its category, grey without one.
- The page of a recipe reads `read_sidebar` and gives Recettes its sub-entries, its category the current one; it reads it again when the category, the incompleteness or the categories change. "À compléter" shows while its count is not `0`.
- A component whose cost is missing says "Sans prix" or "Sans conversion" in the tone of a warning in place of its cost, where the mockup writes "manque": the reason already written by the core is kept.
- The inspector holds "Coût matière": the figure per unit, or, when the cost is incomplete, a callout titled with the core's `atLeastShown`, its first letter made a capital by the stylesheet, its explanation and one line per article missing, each with "Donner un prix", which opens the article whatever the reason (no price or no conversion). The bar of the cost and its legend stay. "Les temps" shows the totals as the one text the core writes (`stepTotals`), or a sentence when no step has a time. The parts of M2 (labour, channels, the full cost) are not drawn.
- The count of the steps is the number of the last step. A step is moved by its grip with the pointer as with the keys: `StepRow` of the toolbox now takes a drop (`onDrop`), its grip following the pointer.
- The adder of a step is the last row of the list, its keys ⇧⌘E shown; the keys of the menu of the recipe (⌘D, ⌘⌫) are shown before the menus that bind them (P-4, as ⌘F in CPT-25.16). The menu of the recipe has no icons and no tone of danger, as drawn.
- The banner of a component removed says "Beurre doux retiré de la recette" (for example), the words of the mockup (P-21).
- A `Figure` writes a space between its value and its unit, so that its text reads "0,77 € par pièce"; nothing changes to the eye.

### The adder and the category of a recipe

Claude's calls, 2026-12-04, for CPT-25.18; Bram can reverse each. Where the screens differ from their mockups, the gaps are asked of Bram, not decided here.

- A proposal of an ingredient answers the key of its article's icon (`icon` of `IngredientProposal`), as a proposal of a recipe already did: the adder draws the icon of each article (redesign, section 5).
- The badge of an article proposed is its icon in the hue the catalogue gives that icon, its type's for a key this version does not draw; a recipe proposed has its own icon in the hue of its category, grey in none, as its line on the page has. `packages/ui` gives the hue of a key (`hueOfIcon`) and the icons of a group of the catalogue (`iconsOfTheGroup`).
- `ProposalField` takes Prune A's look for both its screens, the adder and the line of a draft read from a photo: a value and keys at the end of a proposal, a bare icon in place of a badge, a line above the list and the hints of the keys at its foot.

### The gaps of the adder and the category with their mockups

Decided by Bram on 2026-12-04, asked about the nine gaps of CPT-25.18 with each recommendation: "Oui, toutes".

- The row that creates an article stays under the proposals, whatever they are, so that "Citron" can be created beside "Citron jaune"; the mockup draws it only when nothing matches.
- The menu of the units names them whole ("Gramme"), where the mockup writes "g".
- A new article's badge is the wheat of an ingredient, its icon unknown until it is created; the mockup draws a leaf.
- The category is a chip of the toolbar, as the mockup of the category and redesign 2.2 draw it, not the text of the subtitle the mockups of the adder still show.
- The chip is filled with the accent while its popover is open, as the mockup draws it (`packages/ui`, the trigger drawn as a chip).
- The popover opens from the chip's left edge.
- The row of the current category keeps its pencil beside its check, so that it can be renamed.
- The grid of icons shows every icon of the group until the core's search of the icons proposes eight (CPT-25.24).
- Escape or leaving the field empty puts the adder's row back at rest; ⇧⌘A is shown and bound with the menus (P-4).

Decided by Bram on the same day, asked whether a square badge in a pill chip stays as the mockup draws it: "Rond dans les puces". The badge of a chip is a circle; everywhere else it keeps its square, as the Prune A mockup now draws it (`Chip`, its badge `round`, on design/idea-nutrition).

### Articles and their inspector

Claude's calls, 2026-12-04, for CPT-25.20; Bram can reverse each.

- The unit price of an article and of an offer is also written apart, as a table or a figure draws it: its amount (`amountShown`, `9,40 €`), the word of its reference unit (`referenceUnitShown`, `kg`) and its day as a line writes it beside a price (`sinceBeside`), without its year when it is of the year of today at the venue (`12 nov.`), whole otherwise (`8 sept. 2025`). The interface joins them and computes nothing (kernel `shown_reference_unit`, `shown_day_beside`).
- `read_article_uses` also answers how many recipes use the article, written (`recipesShown`, `6 recettes`), which the inspector says; the interface reads it beside the article and its offers.
- Articles is one element at `/achats` and at `/achats/articles/:id`: a row chosen, by the pointer or the arrows, replaces the address, so the back button leaves Articles rather than walking the rows. An address that names an article the list does not hold, one just created, reads the list again once.
- A change in the inspector that the row of the article shows (its name, its type, its offers, its prices, its deletion) reads the list again; the inspector is keyed by the article, so another row reads its article afresh.
- The sub-entries of Achats are given to the sidebar by each of its two screens, which reads `read_sidebar` once its own list answered and again when its count changes; Fournisseurs keeps its screen without the tabs, which the sidebar replaces.
- A point of `PriceChart` that carries an action draws it over the drawing, a button in a target of 40 points whose mark shows under the pointer, with the focus and while open: the drawing stays an image, its controls apart and named (`actionsLabel`).

### The states of an article and its new sheet

Claude's calls, 2026-12-04, for CPT-25.21; Bram can reverse each. Where the screens differ from their mockups, the gaps are asked of Bram, not decided here.

- "Supprimer l'article" first reads what uses the article (`read_article_uses`): recipes or offers keep it, said in the sheet; otherwise the article is hidden behind its banner and Articles opens at `/achats`, the deletion sent at once, as a recipe is (CPT-07.12, "A deletion written at once, undone from the journal"). A deletion the core refuses brings the article back, the banner saying why.
- The sentence of the sheet takes its form from the number of recipes listed (`Cette recette l'utilise.`, `Ces 6 recettes l'utilisent.`), the count itself the core's (`recipesShown`).
- A `Sheet` of `packages/ui` may have no trigger, for a sheet opened from an entry of a menu: the focus goes back to what had it when the sheet opened.
- A `Field` of `packages/ui` takes what its value is counted in after it (`after`, "€"), drawn at its end and not part of the value, which the core reads without it.
- The amount of a price is refused with the mockup's sentence ("Une virgule avant les centimes, comme 9,40.") when the core says it is ambiguous, in the new price, in the correction of a point and in the first offer of a new article; any other refusal keeps its sentence.
- A point of the chart sends its amount with "Enregistrer" or Enter and closes once the core kept it; leaving it puts a refused amount back.
- The sheet of a new article sends its first offer only when a supplier is chosen; a pack or a price typed without one is refused on the supplier before anything is sent. The unit of the pack is the unit the article is dosed in until another is chosen.

### Suppliers and Activité on Prune A

Claude's calls, 2026-12-04, for CPT-25.22; Bram can reverse each. Where the screens differ from their mockups, the gaps are asked of Bram, not decided here.

- Fournisseurs is a screen of its own at its path, split (`isSplit`): its list in its `Content`, the supplier selected in its `Inspector`. It reads `read_sidebar` once the suppliers are listed and again when their number changes, and gives Achats its sub-entries, Articles and Fournisseurs with their counts, Fournisseurs current; a count of `0` is not shown. The screen of the articles keeps its tabs, the tab Fournisseurs leading to that screen, until its own ticket (CPT-25.20).
- `ListRow` takes `onSelect`: the whole row is then a button, `aria-current` on the one selected, which holds no control of its own; and `isWrapped`, a title and a subtitle that wrap and keep a line break rather than end in an ellipsis, as a long word broke in a line before (CPT-23.17) and as a note keeps its lines (CPT-06.6). `EventRow` takes `isWrapped`, the moment of its time (`dateTime`, a `time` element) and an `id` that a script may focus; a row's badge takes a `label` for assistive technology ("Poste", "Assistant", "Système").
- `JournalActors` writes every entry counted (`countShown`), the count of the chip Tout, the sum the core makes of its actors' counts.
- A sentence of the journal is said by the catalog up to its object, then the name of its object, which `EventRow` draws bold: the object of each kind of change is named by the screen (`said-change.ts`), its name written by the core.

### A recipe from a photo on Prune A

Claude's calls, 2026-12-04, for CPT-25.23; Bram can reverse each. Where the screens differ from their mockups, the gaps are asked of Bram, not decided here.

- The sheet of a recipe from a photo keeps its own address, `/recettes/depuis-une-photo`: the list of recipes is the screen there too, the sheet open over it, so that the menu Fichier (⇧⌘N), the history and the tests reach it as before. Annuler and Escape cancel the reading and go back to the list.
- `Sheet` of `packages/ui` may draw no trigger: an owner opens it from a control of the page (`opener`), which takes the focus back, as "Nouvelle recette" does once its menu opened a sheet; a sheet longer than the window scrolls inside; a sheet 980 wide (`SheetWidth.Wide`) holds a photo beside what was read. `Menu` gives its button to its owner (`triggerRef`) and draws a separator before an entry that asks it (`isSeparated`).
- A line of a draft answers the key of its icon: an article's own, a recipe's own with its category, and for a new ingredient the icon the core will give the article once created, the one its name suggests or the wheat of an ingredient. A name typed in the proposals of a line keeps the wheat, its icon unknown until the core creates it, as in the adder.
- A quantity of a line is edited in place (`InlineField`) and kept when Enter is pressed or the focus leaves it, as every value edited in place; the count of the lines to review follows it then.

### The gaps of the redesign follow the recommendation

Decided by Bram on 2026-12-04: "Pour le moment on va suivre ta reco et je les relirai lors de la recette complète pour potentiellement revenir dessus mais il me faut les screenshots des 2 pour chaque point dans un artefact dédié stp. Et tous les futurs seront traités de la même manière". A gap between a screen of milestone UI and its Prune A mockup is no longer asked of Bram: the ticket follows Claude's recommendation and adds the gap to the registry `tickets/25-interface-on-prune-a/gaps.md`, with the mockup and the screenshot of what was built. A page shows each gap with both images side by side, republished as the registry grows, and Bram reviews every gap at the acceptance of the milestone, where he may reverse any. A recommendation that calls for work (a field the core does not carry, a word of the lexicon) is done in the ticket it names. This replaces, for the redesign, the rule that every gap goes to Bram.

### The icon chosen by hand

Claude's calls, 2026-12-04, for CPT-25.24; Bram can reverse each. Where the screens differ from what Prune A draws, the gaps are listed in evidence/25.24.md, not decided here.

- The core's search of the catalogue is a command of its own, `search_icons`, which answers the first eight icons `comptoir-icons::proposed` gives a text, each by its key and its French name: the icon the text suggests as a name, then those of whom a word of it is a keyword, in the order of its words, then those a search of the whole text finds; an empty text answers the first eight of the catalogue. The interface draws each in the hue the catalogue gives it and leaves out a key this version does not draw. Since the acceptance of 0.1.0-rc.5 it answers every icon it finds, and the whole catalogue for an empty text ("The icon picker as the emoji picker of macOS").
- While nothing is typed the grid asks the search with the object's name, the first icons of the catalogue after its own up to eight; the form of a new category asks it with the name typed, the first icons of its group after them up to eight, the first eight of its group while no name is typed. A new category takes the first icon offered until one is chosen by hand, and again the first when the one chosen is no longer offered. Since the acceptance of 0.1.0-rc.5 the grid holds the whole catalogue after the icons of the name ("The icon picker as the emoji picker of macOS").
- The icon the object has is marked in the grid (`aria-current`, the selected ground) and highlighted when the search answers it.
- The icon chosen is written through the field `icon` of `change_recipe` and `change_article`, as decided for CPT-25.7 and CPT-25.9: no command of its own. The icon the object already has, chosen again, sends nothing.
- `packages/ui` gains a trigger drawn as a badge (`TriggerLook.Badge`), its square and its icon, named by its owner (`Icône : Tartelette`), and the `Toolbar` takes such a control in place of its badge. `iconChoiceOf` gives an icon of the catalogue by its key, with its name and its hue.
- The popover of the icon is one component of the web application (`apps/web/src/recipes/icon-picker.tsx`), which the head of the inspector of an article uses too: it holds `IconSearch` of CPT-25.4, the field keeping the focus, the arrows moving the tile highlighted and Return choosing it.
- A search that answers no icon, or that the core does not answer, says "Aucune icône ne correspond." in the grid's place; a choice the core refuses or does not answer is said in the popover, which stays open.

### "Aller à…", its palette

Claude's calls, 2026-12-04, for CPT-25.25; Bram can reverse each. Where the screen differs from its mockup, the gaps are asked of Bram, not decided here.

- ⌘K is read by the frame from the keys of the window, on every screen, until the menus (CPT-25.27) give it an item. The palette is mounted while it is open and unmounted to close; what had the focus as it opened stands for its trigger in the layer of the popups and takes the focus back, the palette itself standing for it when nothing had the focus.
- The core is asked at once for the empty text as the palette opens, then once the typing rests, as the lists are (`useAskedListing`); an answer to an earlier text that arrives late is dropped.
- A result of the search carries the colour of its category (`colour` of `SearchResult`): a recipe's badge takes the hue of its category, as everywhere else, which the interface could not read from the result alone.
- A result chosen gives back its key, what it opens or runs; the frame opens the page of a recipe, of an article, or the list of recipes on a category, or runs the command: Nouvelle recette and Nouvel article or Nouveau fournisseur open their screen on the creation (a state of the navigation, `creationAsked`), Réglages… opens the Réglages, Exporter and Importer call the shell's commands as the menu does.

### The dark appearance

Claude's calls, 2026-12-04, for CPT-25.26; Bram can reverse each.

- The dark values apply on a screen alone (`@media screen and (prefers-color-scheme: dark)`): the printed sheet stays on the light values in a Mac in dark. `color-scheme: light dark` is said by the page (`index.html`), each theme then naming its own.
- The setting is kept as one word in the file `appearance` of the folder of the data, as `last-update-check` and `last-export.json` are, and applied app-wide at start with `AppHandle::set_theme`, before the window is made, so the window never opens in the other appearance. The ground of the window follows the theme at start and on every `ThemeChanged`.
- The commands `read_appearance` (the appearance chosen, and whether it may be chosen on this Mac) and `choose_appearance` (applied at once, then kept) are given to the main window until the window Réglages (CPT-25.28) takes them. A choice that cannot be written still applies until the application quits, said by the new kind of error `preference_not_kept`.
- On macOS 10.13 the setting answers `choosable: false` and whatever was kept is not applied: the window follows the system, which is light there.
- Every screen is checked by axe and kept in light then in dark by the one function that keeps screens (`checkAndKeepScreenIn`), for the journeys and the component tests alike.

### The menus and the right click

Claude's calls, 2026-12-04, for CPT-25.27; Bram can reverse each. Where the menus differ from their mockups, the gaps are in the registry (`tickets/25-interface-on-prune-a/gaps.md`, G-25.27-1 to 11), not decided here.

- Every item of the application's own, but the export and the import, which the shell runs itself, sends the window one event, `comptoir:menu-item`, with the id of the item as its detail (`menu::MENU_ITEM_EVENT`); the three events of Réglages, Nouvelle recette and the photo go. The window runs what the screen shown does for the item: a screen says so while it is mounted (`useMenuItem` of `apps/web/src/shell/menu-events.tsx`), the one mounted last winning; an item no screen does is left alone.
- The items that wait for a screen are Imprimer la fiche technique…, Ajouter un composant, Ajouter une étape, Saisir un nouveau prix…, Dupliquer, Supprimer, Rechercher and Fiche technique ou édition: built greyed, they are enabled by the command `enable_menu_items`, which the window sends with the actions that apply each time that set changes (`ScreenAction`). The others always apply. A menu Tauri could not change, or a context menu it could not show, is logged, not said on the screen.
- ⌘K is now the shortcut of "Aller à…" in Fichier: the frame no longer reads it from the keys of the window (CPT-25.25).
- "Nouvel article" takes ⇧⌘N, as P-4 and the mockup give it, and "Nouvelle recette depuis une photo…" takes ⌥⌘N, the keys of "Nouvelle fenêtre" in the mockup, which P-8 leaves out; the menu of Nouvelle recette in the list says ⌥⌘N too (G-25.25-7, G-25.27-2). "Saisir un nouveau prix… ⌥⌘P" is in a menu Article, greyed but on an article whose preferred offer takes a price, where it brings the focus to the amount (G-25.25-2).
- The keys "Aller à…" shows beside an action are read from the menu bar (`menu::keys_of`), so the palette and the menu say the same keys.
- The right click on a recipe card is a native menu built by the shell from its description (`menu::recipe_card_menu`) and shown by the command `open_recipe_card_menu` under the pointer (Tauri's `Window::popup_menu`), rather than by `Menu.popup` of the JavaScript API: the window gives the categories, and the item chosen comes back as the event of the menus, which the stage of the component tests can send. "Changer de catégorie" lists every category of the sidebar, the recipe's own checked; choosing it again sends nothing. Imprimer la fiche… opens the sheet, which prints once it shows, as the item of Fichier does from the editing.
- WebKit's own menu is kept from every right click on the window but in a field (an input, a text area or what is editable), where Couper, Copier and Coller stay.
- About shows "Version" and the version of `Cargo.toml`, the build between parentheses, and the copyright, `bundle.copyright` of `tauri.conf.json` ("© 2026 Bram van Osta", P-21), which `build.rs` reads. The build is the abbreviated commit the application is built from, read by `build.rs` from git (`COMPTOIR_BUILD`): the application has no build number of its own; outside a repository About shows the version alone.
- The stage of the component tests answers `enable_menu_items` to every screen (`answerEveryCall`), having no menu bar; a test that reads what a screen told answers the call it expects after it.

### The window Réglages

Claude's calls, 2026-12-04, for CPT-25.28; Bram can reverse each. Where the window differs from its mockups, the gaps are in the registry (`tickets/25-interface-on-prune-a/gaps.md`, G-25.28-1 to G-25.28-10), not decided here.

- The window is the second of `tauri.conf.json`, label `settings`, `create: false`, on the route `/reglages` of the same built interface (Tauri serves `index.html` for a path it has no file for), 600 by 520, not resizable, its title bar in overlay as the main window's. The shell builds it on "Réglages…" (⌘,) and on the command `open_settings`, which "Aller à…" calls from the main window, and brings it to the front when it is open: one window at most. The item is the shell's, as the export and the import are: it is not sent to the main window as the other items of CPT-25.27 are (`menu::is_sent_to_the_window`).
- Its capability, `capabilities/settings.json`, grants only what its panes call: the appearance, the folder of the data, the last export, the export and the import, the entry of the local MCP server, the actors and the changes of the journal, and IA1's three commands of the key, and the drag of its toolbar. The main window loses the appearance, the last export and the key, which only Réglages calls, and keeps the reading of the settings of the assistant, which its "Nouvelle recette" asks.
- The folder of the data is written by the shell from the home folder (`~/Library/Application Support/…`, `read_data_folder`) and shown in the Finder by `open -R` (`show_data_folder`), without a plugin, as P-2 asked.
- The entry to paste into an assistant is written by the shell (`read_assistant_entry`): the server `comptoir` started by `comptoir-mcp` beside the binary that runs, its path written as JSON. "Copier" asks the shell to put that same entry on the pasteboard by `pbcopy` (`copy_assistant_entry`): the page gives no text to copy, so the command copies nothing else, and no plugin is added.
- A request macOS does not carry out (the Finder, the pasteboard) answers the new kind of error `system_refused`, its message the interface's own.
- The export and the import started from Réglages attach their dialogs to Réglages when it is in front, to the main window otherwise. The pane Données reads the last export again each time its window comes back to the front, which it does once the dialogs of an export are closed.
- "The last change an assistant made" (P-13) is read by the pane from the journal with the commands of Activité: the first assistant among the actors, the latest to act first, then the first change of its page, said as "Dernière modification : Aujourd'hui, 14:12" from the day and the time the core writes.
- The tabs of the toolbar are a look of the `Tabs` of `packages/ui` (`TabLook.Toolbar`), an icon above each label; the icon `database` joins the package for Données. The component tests of a screen take the size of its window from its line in `stage.ts`, the window Réglages kept at 600 wide.

### Updates in the background

Claude's calls, 2026-12-04, for CPT-25.29; Bram can reverse each. Where the screens differ from their mockups, the gaps are in the registry (`tickets/25-interface-on-prune-a/gaps.md`, G-25.29-1 to G-25.29-8), not decided here. They replace, for the offer of an update, the native dialog of CPT-18.8 ("Updates inside the application"): its alert at start and its buttons are gone; the feed, the comparison of versions, the refusals, the signature, the TLS of the updater (`tls_backend_rustls` with the bundled roots of `webpki-root-certs`), the timeouts and the start again under the same Dock tile are kept.

- The updates in the background are one object of the core, `updates::UpdatesInBackground`, beside the port `Updater`: where they stand (not checked, checking, up to date, an update found, an update downloaded, a failure with its refusal), when the feed was last read at the station, and the archive downloaded, held in memory until it is installed. The shell keeps it as the application's state with the plugin's updater (`DesktopUpdates`), so that what is installed is what was downloaded and verified, without a second read of the feed. One check at a time: a check asked while one runs answers where they stand.
- At start the feed is read when the build is a release, "Rechercher automatiquement" is on and no check ended today with the running version as the newest; an update found is downloaded at once, its signature verified, without a dialog, and the card shows once it is downloaded. A check is recorded once it ended with no update or with the update downloaded: the file `last-update-check` of the folder of the data now keeps the day, the time at the station and the newest version (`2026-12-03 09:00 0.1.0`, an example), so that a start the same day after the install reads no feed, and one whose install did not happen reads it again. A file of CPT-18.8, a day alone, reads as no check.
- "Rechercher automatiquement" is a preference of the station kept by the shell as one word, `on` or `off`, in the file `automatic-update-check` of the folder of the data, as the appearance is: on until it is turned off, never journaled nor exported. Off, no check runs at start; "Rechercher maintenant" and "Rechercher les mises à jour…" still read the feed. A development build reads no feed, asked or not.
- The update downloaded is installed when the application quits, on Tauri's `RunEvent::Exit`, the run loop waiting for it (`DesktopUpdates::install_at_quit`); the application is not started again. "Redémarrer" and "Installer et redémarrer" install it at once and start the application again by the relaunch of CPT-18.8; the archive is taken before it is installed, so the quit that follows installs nothing. An update found and not downloaded yet is downloaded first. A failure of the install is said in the dialog of CPT-18.8, its title and its reason, and becomes where the updates stand; a failure in the background goes to the standard error and to the pane.
- The window of the notes is the third of `tauri.conf.json`, label `update`, `create: false`, on the route `/mise-a-jour`, 540 by 262, not resizable, its close alone lit, one at most as Réglages. It opens on "Nouveautés" (`open_update_notes`) and on "Rechercher les mises à jour…", which the shell runs itself (`menu::is_sent_to_the_window`): it opens the window, then reads the feed, and the window says the check under way, then its outcome. "Plus tard" and "OK" close it (`close_update_notes`); its capability, `capabilities/update.json`, grants only those, the read of the updates, the install and the drag.
- Every window is sent the event `comptoir:updates` (`updates::UPDATES_EVENT`) at each change of where the updates stand, and reads them again: the main window the update ready (`read_update_ready`, for the card), Réglages and the window of the notes where they stand (`read_updates`). The main window is granted the update ready, the install and the window of the notes; Réglages the read, the check now (`check_for_updates`, which answers once the check ended), the setting (`choose_automatic_update_check`) and the install. The stage of the component tests answers `read_update_ready` with no update to every screen, as `enable_menu_items`.
- The core writes the time of the last check as a sentence ends with it: `aujourd'hui à 09:00`, `hier à 18:30`, `le 28 nov. à 07:05`, the year when it is not this one; the notes of the feed one news a line, without the marks of a list (`updates::notes_of`).
- The card sits in a slot of its own at the foot of the `Sidebar` of `packages/ui` (`foot`), under the entries, which stay a navigation alone; the icon `refresh-cw` of Lucide joins the icon package as `RefreshIcon`, for the card and the tab Mises à jour, as the mockups draw it.

### The redesign merged, and its pre-release

Decided by Bram on 2026-12-05: "Dès que la ci est verte tu merge toute la stack et tu fais une release RC stp. Pendant ce temps tu ajoutes un système de validation + remarque sur la doc des écarts comme le cadrage de lots pour que je puisse y répondre après. Et après la RC lancée je veux que tu enchaînes sur le prochain lot de la roadmap". The stack of epic 25, CPT-25.1 to CPT-25.30, is merged into main by squash once its CI is green, and a pre-release is tagged from that commit of main, `v0.1.0-rc.5`. The stack merged into its base branch `ui-tickets`, one squash commit per ticket, and `ui-tickets` into main as one commit (#17): the commit of each ticket is kept by the tag `ui-history` (CPT-25.1 to CPT-25.30, #18 to #60), not in the history of main. A stack of a later milestone is based on main, so that each ticket reaches main as its own commit. Bram's acceptance of UI follows on that pre-release: the gaps reviewed on their page and the checks on the Mac listed under CPT-25.30. The page of the gaps takes a verdict on each gap (validated, to redo, to discuss) and a remark, kept by the page and read by Claude, as the questions of a framing lot are: a gap to redo becomes work in the milestone under way. M2 starts next, from main, in the order of `tickets/milestones.md`, each ticket a branch stacked on the one before it, merged when Bram says.

### The noun of a piece in the singular

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, asked how a batch of one piece reads ("1 pièces"): "Retirer s ou x". The noun of a piece stays kept as it is typed; where the core writes a number of pieces with it (the batch of a recipe on its card, its page and its sheet, a yield said by the journal), a value French writes in the singular (0 and 1, `1,5` included, as the plural of a unit) takes the first word of the noun without its final s or x: "1 pièce", "1,5 part", "12 pièces" (`shown_with_its_noun` of the kernel). The rule misses the nouns whose singular ends so ("1 entremet" for "entremets") and the words after the first, which Bram accepted. The cost per unit, "/ pièce", is not changed: `questions.md` keeps it open.

### The step of minus and plus

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, asked how to add 1 to a quantity whose plus adds 10: "Selon la valeur + ⌥". The step of minus and plus on the line of a component follows the size of the quantity it moves from, which the core decides (`nudge_of` of `comptoir-recipes`): in grams or millilitres 1 under 100, 10 under 1 000, 100 from there; in kilograms or litres 0,01 under 1, 0,1 from there; one piece. Held with Option, minus and plus take the finest step of the unit, 1 g or ml, 0,01 kg or l, one piece: the `Stepper` of `packages/ui` tells the screen the key was held and the screen sends `fine_down` or `fine_up`. The steps of the mockups, 10 g, 0,1 kg and one piece whatever the quantity, are replaced.

### Popovers on the material of the menu

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, shown a mockup of the popovers of a recipe beside the menu of "Nouvelle recette" ("Dans les menus on a un affichage plus mac natif, là c'est plus de web"): the column "Après, comme le menu", without the arrow ("le menu n'a pas de petit triangle. Sinon c'est très bien"), and for every popover, not only those shown. Every `Popover` of `packages/ui` is drawn on the material of the menu: its translucent ground (`--menu`), no border, its shadow (`--shadow-menu`), a radius of 8, padded 14, no arrow. A control focused in it takes the ring of the system blue (`--focus-ring-system`); the default button stays in the accent. A form in a popover lays its labels on the left of its fields, right-aligned (`ui-fields-beside`), with Annuler beside the default button at the bottom right. A list of choices in it has rows of 24 highlighted in the blue of the system, as the menu's. This replaces Prune A's `pop` (surface, radius 12, shadow of a sheet, padded 16). Without the arrow, what opened a popover says so while it is open, as a button of macOS stays pressed: a text that opens it stands on the pressed ground (`--track-on-soft`), a tag or a badge is darkened and ringed, a chip stays filled with the accent; asked by Bram the same day ("faut quand même pouvoir savoir sur quel action on est ouvert"), the pressed look proposed over a focus ring, which on macOS says where the keyboard is.

### The icon picker as the emoji picker of macOS

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5 ("trop peu d'icônes", and the grid of tiles too wide), on the mockup of the popovers. The popover of an icon is the compact grid of the emoji picker of macOS: nine badges of 28 to a row, with no tile and no name under them, each named under the pointer and to assistive technology; the icons of the object's name first, then the whole catalogue, scrolled under the search, the arrows moving by row. (Replaced on 2026-12-06 by "The icon picker by the groups of the catalogue".) `search_icons` answers every icon it finds rather than the first eight, and the whole catalogue for an empty text. This closes G-25.24-1 (a popover 760 wide). The form of a new category offers seven icons, those of the name typed or the first of its group while none is, then "…" (Toutes les icônes), which opens the same grid of the whole catalogue in a popover of its own beside the form, as Bram asked the same day ("ouvrir un autre popover plutôt que de l'ouvrir dans le même popover mais en dessous"); an icon chosen there comes first in the row, chosen, and the popover of the category stays open. Its labels stand on the left of the name, the hues and the icons, on eight columns of 26 the width of the field; the categories above are rows of a menu, their check on the left, their handle and the button that renames them under the pointer alone.

### Every deletion behind its banner

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, shown that a price, an offer and a supplier still asked "Supprimer… ?" before they went. P-16 extends to every deletion: nothing asks first, what is deleted leaves its place at once, and the banner at the bottom offers "Annuler"; the deletion is sent once the banner closes, is replaced by another, or its page is left, and what the core keeps comes back to its place with why under the banner. (Since 2026-12-07 the deletion is sent at once and "Annuler" undoes it from the journal: "A deletion written at once, undone from the journal".) The banner says "Prix du 4 déc. 2026 supprimé.", "Offre supprimée : Fournisseur exemple, sac de 25 kg." or "Fournisseur supprimé : Fournisseur exemple." (examples). A supplier with offers is not hidden: the core is asked at once and refuses, the inspector naming each offer with the way to its article, as before; for that the core tells the screen whether a supplier has offers (`has_offers` of `ShownSupplier`). The list of suppliers, as those of the articles and the recipes, is read again once the core answered a deletion or its undo. `ConfirmationDialog` stays in `packages/ui`, which no screen of Comptoir uses any more.

### The mode switch stays on the right

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5: the mode switch "Fiche technique / Édition" tried in the middle of the toolbar, as the choice of a view of Calendar ("je ne l'aime pas centré"). It stays among the actions on the right, as the mockups of 25.17 and 25.19 draw it.

### An assistant of Claude said "Claude"

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, shown that Activité named the assistant "local-agent-mode-comptoir", the name its client declared: a name a person reads, the clients known recognised. The journal keeps the name the client declared, in the key of the actor as before; the core writes beside it the name the screen says (`name_shown` of `JournalActor::Assistant`): "Claude" for a client of Claude, whose declared name begins with "claude" or "local-agent-mode" whatever its case (`claude-ai`, `claude-code`, `Claude Desktop`, `local-agent-mode-comptoir`), the name declared otherwise. Activité, its chips and Réglages say that name.

### An assistant named as the person chooses

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, with "An assistant of Claude said "Claude"": an assistant that is no client of Claude may be renamed. Réglages, tab Assistant, lists each assistant of the journal once, by the name its client declared, with a field for the name the screens say; an empty field gives back its name by default ("Claude", or the name declared). The name given comes before "Claude" and before the name declared. It is a preference of the station, like its appearance: kept by the shell in `assistant-names.json` of the folder of the data, outside the database, never journaled, never exported nor imported, so "No setting is kept in the database" holds. The journal keeps the name declared, and the detail of a change by an assistant said by another name opens with it: "Déclaré comme local-agent-mode-comptoir.".

### The screens follow what the assistant writes

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, shown that nothing moved on the screen while the assistant wrote through the MCP server, another process on the same database: the core watches the database and the screens read again, without a notice of who wrote. Every second the application asks its own connection `PRAGMA data_version`, which SQLite changes once another connection committed a change and which reads no data; when it changed, every window gets the event `comptoir:data-changed`. The lists, the sidebar and its counts, "Sert dans", the page of a recipe and its cost, its sheet and the page of an article read again what they show; so do they when the window takes the focus again. A value being typed is kept: a field takes a value read again only when it differs from the one it was given. The application's own writes raise the event as well, a read more, which costs nothing. The steps of a recipe and the settings are not read again. The notice "Mis à jour par l'assistant" was not kept.

### The trial of the assistant on real recipes

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, on the proposals of a session that wrote many recipes through the MCP server and looked prices up on the web:

- An offer pinned on a component of a recipe comes in this pull request, its migration with it. A component without one costs at the preferred offer of its article, as before; a component with one costs at that offer. A pinned offer without a price says so on the line and never falls back on another offer. An offer pinned on a component is not deleted: the refusal names the recipes, as for an article in use. This changes the rule of the material cost (epic 08), which took the preferred offer alone.
- A note on an offer, its brand, its range, its label as free text and the link to the page of the product come in this pull request, once Bram has validated their mockup. The label stays a text until milestone AL.
- The comparison of the offers of an article stays CPT-15.1 of M3, whose mockup was validated on 2026-12-04.
- An alert on a price older than a number of days is mocked up first; it is decided on its mockup.
- A component whose unit needs the weight of a litre or of a piece its article lacks offers to type it on the line, in this pull request. No weight is set by default: a usual one may be suggested in the field, to be checked.
- Moving an offer to another article and merging two articles is CPT-15.4, titled in epic 15.
- The assistant still deletes nothing until M3 (Q-209). It creates, changes and moves categories since entry 35 of the acceptance.

Bram validated the mockups of the note and the details of an offer, and of a price grown old, the same day (docs/design/prune-a/build/proposals-rc5.mjs): both come in this pull request. A price grows old after 90 days by default, a preference of the station set in Réglages, Général; it stays counted in the cost, which says it. He then asked for the card of an offer to be drawn again, its lines cut by its actions, and for a mockup of the offer on a line of a recipe: both are proposed in the same file.
The card drawn again was validated the same day: its name and its actions on one line, what it says on the whole width under it. The mockup of the offer on a line was asked again with the details of the offer, on the line, in the menu and on the technical sheet.
Bram validated that mockup the same day.

The same day, Bram proposed the variants of an article (J): one "Chocolat noir" with its variants 50 %, 64 % and 70 %, each with its offers, its prices and its own conversion, a line of a recipe asking for the article (any variant), for a variant, or for an offer. They come in this pull request, once their mockup is validated (proposals-rc5.mjs, the screens Variante-*). No variant is the default: the preferred offer of the article belongs to one variant and costs a line that asks for any variant; a line that asks for a variant costs at the preferred offer of that variant, and never at another variant's. An article without variants stays as it is.

On 2026-12-05, Bram validated the mockup of the variants (the screens Variante-*): they come in this pull request as drawn.

The same day, on the page that bounced at its ends and drew the ground of the page above and under the sidebar: the main column scrolls on its own and the window never does, on every Mac, rather than `overscroll-behavior`, which Safari 13.1 lacks (this replaces the bounce accepted in "The CSS is written for Safari 13.1").


The price grown old is built as its mockup draws it, on the list of the articles, the inspector and the card of an offer, the line of a recipe, its subtitle, the heading of its components and its inspector, and in Réglages, Général. The core sends how many days old each price the cost is costed at is, down the nested recipes; the screens compare it with the days the station sets, so that the preference of one Mac never reaches the core nor the assistant. The inspector of D0 says "Prix anciens" under the material cost, until the full cost of M2 (gaps.md, G-rc5-3).

The weight a line lacks (G) is built without a mockup of its own, from what was validated: "Sans conversion" on the line opens, where it is, the form of the conversions of the article that the tag of its unit opens on its page, titled with its name. No weight is set; the field of the weight of a litre suggests that of water, 1000 g, to be checked. Once the article has it, the cost is read again.

The same day, Bram asked that the cost of the readings by Anthropic be followed, in this pull request: each reading keeps its day, its model and the tokens it took in and gave out, and its cost at the model's price; Réglages, Assistant says what the month cost ("Ce mois-ci : N lectures, environ X €"). The readings of later uses of the AI keep the same trace.

### The reading of a sheet proposes

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5, shown a brioche read from a photo whose name kept "Recette", whose components stayed in lower case with what followed them, whose steps were copied with their abbreviations and whose times became appliances ("De pétrissage", "Frais"): "On la fait ici, avec petit icône pour montrer ce qui a été repris/interprété par l'IA et ce qui est d'origine." This replaces "the model transcribes only" of "IA1, a recipe from a photo".

- The reading reads what is written and proposes beside it what a technical sheet would say: the name of the recipe alone, with its capital, without "Recette" nor the yield; the name of each component, a known one as the station writes it, a new one with its capital, what follows the ingredient (an arrow, a part set aside) in its note; each step as a sentence of a technical sheet, in the infinitive or the imperative, with its capital, without abbreviation, "+" and "=" written out, never changing a quantity, a time or the order; and a category, one of the station's or a new one.
- The times of a step come sorted: working, resting, and an appliance with its time, each with the words of the sheet it comes from and its whole minutes. The reading is told the appliances of a pastry shop (pétrin, batteur, four, étuve) and that a rest (a rise, a time in the cold, a proof as a rest) is never an appliance. A range is proposed at its upper bound ("1 h à 1 h 15" is a rest of 75 minutes), the words read kept. The core keeps a time only when those words hold it, and guesses no appliance from the text of a step.
- The core matches a category proposed to one of the station by its folded name, or else proposes a new one, created with the recipe in its unit, its icon and its colour those the lexicon gives its name, as the form of a new category offers them first.
- The draft puts what is proposed in its field. Where it differs from what was read, a small mark stands before it, the sparkles of the catalogue, named "Interprété par l'IA" for assistive technology, and what was read is quoted under it ("Lu « Recette brioche »"); a value taken as written has no mark. A category proposed is marked while it is chosen, "à créer" beside a new one. The mockup 25.23 draws no mark (gaps.md, G-rc5-10).
- The recipes created before keep their times and their names: Bram corrects them by hand, or reads the photo again.
Bram validated its mockup the same day (proposals-rc5.mjs, the screen Cout-lectures): a line "Ce mois-ci" under the key, the month's readings and the last one, their cost in dollars as Anthropic bills them, the bill of Anthropic's console being what counts.

On the reading of a sheet, Bram validated the same day that a range of times is proposed at its upper bound ("1 h à 1 h 15" proposes a rest of 1 h 15, what was read kept under it), and that a refusal of the category to create is said as a failure of the form rather than on its field.

### The price history in the inspector of an article

Decided by Bram on 2026-12-05, at the acceptance of 0.1.0-rc.5 (entry 32), shown a mockup of the section "Prix de l'offre retenue" for one price, two or three, and thirty over two years (docs/design/prune-a/build/price-history-rc5.html; assets/rc5/Prix-historique-*.png). It changes the `PriceChart` of mockup 25.20, which labelled every step with its amount and its day:

- The whole section is in the unit of the figure (€ / kg, € / l, € / pièce): the core sends each price in that unit, its change from the one before (way, amount and percentage written) and the days the axis may mark; the line under the figure gives the offer, its pack and the price of the pack ("Grossiste exemple, plaquette de 250 g à 2,23 € HT"). A pack that does not convert leaves the section in the prices of the pack.
- One price: no chart, "Prix inchangé depuis le …"; the figure opens the price to correct or remove it.
- Two prices: no chart, the change under the figure ("▼ -0,18 € (-4,1 %) depuis le 2 déc., avant 4,36 € / l"), a rise in the tone that warns, a fall in the good one; the figure and the price before each open theirs.
- From three prices, a compact chart 124 high titled with its unit: only the current price, the lowest and the highest carry an amount, the other changes are small points that open their price, the axis marks four days at most, and a tooltip says the day and the price of the point under the pointer. A history of more than three prices over more than six months chooses its period ("6 mois", "1 an", the default, "Tout"), and from four prices "Derniers prix" lists the last three, each opening its price, "Voir tout" the rest.

### The venue and today at the venue

Claude's calls, 2026-12-05, for CPT-12.5; Bram can reverse each. Nothing of them shows on a screen yet: the venue has no command until CPT-12.8 and no screen until CPT-12.4.

- The tz database is jiff's, 1.1.0 (2026-12-01), in the kernel alone, without its default features: `alloc` and `tzdb-bundle-always`, so the IANA database (2026f, through `jiff-tzdb` 1.0.0) is bundled in the binary and the same on every Mac, and no feature that reads the clock or the system's zone is built (`std`, `tz-system`). chrono-tz 0.10.4 (2025-07-11) was the other candidate: its database is older and it would add a second crate where jiff was already in `Cargo.lock` through `serde_with`. jiff 1.1.0 rather than 1.0.3 for the fixes of its slim TZif data and their POSIX rules, which the bundled database uses; the release is days old, so the pin is exact and the next bump reads its notes.
- A time zone is refused unless the database knows its IANA name: no offset (`+01:00`), no abbreviation (`CET`), no POSIX rule (`CET-1CEST`), no path. A name is read whatever its case and kept as the database writes it.
- The zone of the system, which the venue is made in, is `TZ` when it names a zone the database knows, else the one the system is set to, read by `iana-time-zone` 0.1.65 (2026-01-28), the crate chrono's `Local` itself reads it with, already in `Cargo.lock`, else UTC. Only the app crate lists it. chrono's `Local` is no longer read: the app crate turns on chrono's `now` alone.
- The core makes the venue in a unit of its own, after the station, at each opening of a database that has none and after an import that left none; the entry's actor is the system named `opening` or `import`. A venue that could not be made after an import is said to the standard error, the import kept, and made at the next opening.
- The venue made by the core and the system's entries on it are not data: a station that only opened stays empty to an import and to the loading of the example data, and an import replaces them with the file's. An entry of a person or an assistant on the venue is data.
- The time at the venue is read again before each operation rather than kept: `StationTime` gains `read_again`, provided and doing nothing, which `VenueTime` implements by reading the venue's zone, and which `Purchasing::ports` and `Journal::ports` await, as the journal already reads the station at each call. The two processes, the application and the MCP server, then agree on today at the venue at their next operation without a restart or a message between them. A read that fails keeps the zone read last; a database without a venue, which the MCP server may read before the application opened it after an update, is read in the system's zone.
- The venue's table holds one row (`only_row = 1`), its zone checked not empty by SQLite and known by the domain when read, as a day is: a zone the database no longer knows reads as a corrupted row.
- The venue is named in the journal by its name, none until one is typed; Activité says its entries with the sentence of an object it does not know (`other`) until CPT-12.4 gives it its own.

### The fixed charges in the core

Claude's calls, 2026-12-05, for CPT-12.1; Bram can reverse each. Nothing of them shows on a screen yet: the charges have no table until CPT-12.7, no command until CPT-12.8 and no screen until CPT-12.9.

- A fixed charge is one object with its amounts (`FixedCharge`), one amount at least, one per day, listed from the latest; the domain refuses a second amount on a day, an amount below zero and a charge left without an amount, and the stores hold the name and the day again, answered as values, as the suppliers' names and the purchase prices' days are.
- Two names are the same charge's when they are equal once folded as a search folds them (`folded_for_a_search`: without accents, in lower case, `œ` as `oe`), wider than the names of the articles and the suppliers, which differ by their accents; the stores keep that folded name, so CPT-12.7 can put a unique constraint on it.
- An amount has no bound on its date: a charge that stops, or a rent that rises, is typed ahead, and counts from its day. Correcting an amount changes its amount and its period, never its date; a wrong date is a new amount, then the wrong one removed.
- An amount is addressed with its charge (`charge_id` and `amount_id` in each request), so a write reads its charge for a change before it writes.
- One outcome for every refusal of a charge or an amount (`FixedChargeOutcome`), each with its field (`name`, `date`, `amount`), rather than one per use case: the refusals overlap and a screen shows them on the same fields. The removal of the only amount is `without_amount`, on the amount; the message says to type an amount of zero from the day the charge stops, or to delete a charge typed by mistake.
- A name another charge has is refused without naming that charge.
- Deleting a charge journals the deletion of each amount, from the latest, then of the charge, as deleting an offer does with its prices.
- The read of the charges gives every charge with all its amounts, in the order of their names in French, and their total per month on the day asked, or today at the venue (`StationTime::today`) when none is; a charge whose first amount comes later counts for nothing.

### The target hourly rate and the production hours in the core

Claude's calls, 2026-12-05, for CPT-12.2; Bram can reverse each. Nothing of them shows on a screen yet: the settings have no table until CPT-12.7, no command until CPT-12.8 and no screen until CPT-12.4.

- Each setting is a history of dated values (`History<TargetHourlyRate>`, `History<ProductionHours>`), one per day, listed from the latest, each value with an identifier of its own (UUID v7), as an amount of a fixed charge has: the journal names a value by it, and a correction or a removal addresses it. The production hours are one value of two fields, the hours per week and the weeks worked per year, changed together from a date, as the mockup shows them on one line.
- The hours per week are an exact ratio, so 37,5 h is typed as it is, above zero and 168 at most; the weeks worked per year a whole number from 1 to 52; the rate an amount above zero. The hours are checked before the weeks, so one refusal names one field.
- A value has no bound on its date: a rise is typed ahead and counts from its day. Correcting a value changes its value, never its date; a wrong date is a new value, then the wrong one removed, as for the amounts of a fixed charge.
- Removing a value is allowed even for the last one of a setting, unlike the only amount of a fixed charge: a venue has no rate and no production hours until they are typed, so a history may be empty, and the setting then reads as missing (`MissingWorkSetting`), which CPT-11.3 and CPT-12.3 turn into a cost said incomplete.
- The history says each value with its first day and its last, the day before the next value (`held_values`), so the screen of CPT-12.4 writes "du 1er sept. au 31 oct." without computing it.
- One outcome for every refusal of both settings (`WorkSettingOutcome`), each with its field (`date`, `amount`, `hoursPerWeek`, `weeksPerYear`); a second value on a day names the setting and the day.
- One port for both settings (`WorkSettingRepository`, `WorkSettingReading`) with the methods of each named for it, as the other ports are, so that CPT-12.7 writes one adapter; the use cases share one body for both through a private trait of the application.

### The hourly cost of the workshop in the core

Claude's calls, 2026-12-05, for CPT-12.3; Bram can reverse each. Nothing of them shows on a screen yet: the hourly cost has no command until CPT-12.8 and no screen until CPT-12.9.

- The hourly cost of the workshop on a day (`WorkshopHourlyCost`) is computed by the domain from the charges and the history of the production hours (`workshop_hourly_cost_on`), not stored: it holds its two parts, the fixed charges per month of that day (`total_per_month_on`) and the production hours of the month of that day (`hours_of_a_month`), and the cost per hour, exact and never rounded, so that the operation of CPT-12.8 carries them and the screen of CPT-12.9 writes "1 035 € de charges fixes par mois ÷ 115 h de production" from the same values that give "9,00 €".
- The two parts are each the value of the day asked: a charge raised or production hours changed from a day count from that day, the days before keeping theirs.
- Production hours missing on the day make the cost missing, answered as the setting missing (`MissingWorkSetting`, `productionHours`, with its day) rather than a refusal or an error, as the read of a setting answers; no fixed charge on the day is not a missing setting, the cost is then zero per hour. The target hourly rate plays no part.
- The division by the hours of a month has no refusal: the production hours are above zero by their rules, so the domain states it rather than carrying an outcome no venue can reach.
- The use case (`read_workshop_hourly_cost`) reads through the two reading ports of CPT-12.1 and CPT-12.2, which share one error type, as the ports of the costs of the recipes do, on the day asked or today at the venue (`StationTime::today`), and answers the day it read with the cost or the setting missing.

### The venue's settings on SQLite

Claude's calls, 2026-12-05, for CPT-12.7; Bram can reverse each. Nothing of them shows on a screen yet: the settings have no command until CPT-12.8.

- Two migrations, one per subject: `0021_create_fixed_charge.sql` with the tables `fixed_charge` and `fixed_charge_amount`, `0022_create_target_hourly_rate_and_production_hours.sql` with `target_hourly_rate` and `production_hours`, one table per object as for the offers and their prices.
- The tables refuse what the domain refuses where SQL can say it: a UUID of the one shape, a calendar day written `YYYY-MM-DD`, an amount of zero or more for a charge and above zero for a rate, hours per week above zero, weeks from 1 to 52, a period `month` or `year`, a name not empty. The dates have no bound of 2000, unlike a purchase price's, since the domain has none. That the hours per week are 168 at most, and that a charge keeps one amount, are held by the domain on each read: such a row reads as a corrupted one, its read failing naming the object and none of its values.
- The ports read a charge with all its amounts and a setting with its whole history, and the domain chooses the value of a day from the day given; no statement reads the date of the database. The list of the charges reads the charges and their amounts in two statements of one read transaction, so a unit committing between them is seen whole or not at all.
- The reads are implemented on `SqliteReadUnit` as well as on `SqliteWriteUnit`, as the venue's are, so that CPT-12.8 composes the read of the hourly cost on either.
- The four tables are data, unlike the venue the core makes: a station holding a charge, a rate or production hours is a station with data to an import and to the loading of the example data, which names their rows by their words of the glossary.
- The composition of these adapters in the app crate comes with the commands of CPT-12.8, at the application's root; the tests of the export and the import write the settings through their use cases on a `SqliteWriteUnit` of the database.

### The operations and commands of the venue and its settings

Claude's calls, 2026-12-05, for CPT-12.8; Bram can reverse each. Nothing of them shows on a screen yet, apart from the sentences of Activité: the screens are CPT-12.4 and CPT-12.9.

- The app crate composes the venue, the fixed charges and the work settings on one `SqliteWriteUnit` at the application's root (`VenueSettings` in `src/venue.rs`, managed by Tauri and held by the journeys' shell), the person at the station its actor, as Purchasing is composed; the reads go through the same unit, which implements the reading ports since CPT-12.7. The operations are generic over the unit, so their tests run in memory (`InMemoryVenueSettings` of `comptoir-profitability`'s testing module) and on SQLite.
- Eighteen commands: `read_venue`, `change_venue`, `list_time_zones`; `read_work_settings` and the set, correction and removal of a target hourly rate and of production hours; `list_fixed_charges`, `create_fixed_charge`, `rename_fixed_charge`, `delete_fixed_charge`, the addition, correction and removal of an amount, and `check_fixed_charge_amount`, which writes nothing. Each write answers what the screen shows next whole, read again after it: the venue, the work settings (the rate, the hours and the hourly cost of the workshop), or the list of the charges with its total and the hourly cost of the workshop. The cost is carried by both answers, since Établissement shows it beside the hours and beside the charges.
- The zones a venue chooses among are the zones of the tz database bundled with the kernel whose name starts with a region (`Africa/` to `Pacific/`), and `UTC`, in the order of their names; the legacy aliases (`US/Eastern`, `Etc/GMT+3`) are left out. Each is said "Europe/Paris, heure de Paris": its IANA name, then the last part of that name, its `_` made spaces, as the database writes it (`heure de Montreal`, without an accent); `UTC` is "UTC, temps universel".
- A typed amount may end with its euro sign ("420,00 €"), which is taken off before the kernel reads it; a typed day is read by the kernel's `typed_day` (CPT-25.12), a day the calendar does not have refused on `date` with the reason `not_a_day`. The weeks of production hours are a whole number, refused on `weeksPerYear` with the new reason `not_a_whole_number`; hours per week above 168 or weeks outside 1 to 52 with the new reason `out_of_range`; a rate or hours of zero with `not_above_zero`. A period is a value of the bindings (`"month" | "year"`), not typed text.
- The refusals of the rules cross as new kinds of the typed error, each with its field: `fixed_charge_name_already_used` (`name`), `date_already_has_an_amount` and `date_already_has_a_value` (`date`, with the day as stored and as said), `charge_without_amount` (`amount`), `unknown_fixed_charge`, `unknown_fixed_charge_amount`, `unknown_dated_value`, and `no_venue` for a station whose venue is not made yet.
- The sentences of the answers follow the mockup: the first of a month is "1er" ("depuis le 1er nov. 2026"), the year left out beside today's ("du 1er sept. au 31 oct."), an amount in a sentence drops cents of zero ("1 035 € par mois", "90 € avant") while a value keeps them ("20,00 €"); the kernel's `shown.rs` gains `said_day`, `said_day_beside` and `shown_amount_in_a_sentence`. A held value is "depuis le", "à partir du" when its day is ahead, or "du … au …" once another follows it.
- Activité names and says the five kinds: `venue` by its name, `fixed-charge` by its name, `fixed-charge-amount` by the name of its charge (the new name `charge` of `namesShown`), `target-hourly-rate` and `production-hours` by their day as a sentence says it ("1er nov. 2026"). Their sentences: "a créé l'établissement", "a créé la charge fixe", "a ajouté un montant à la charge fixe", "a fixé le taux horaire cible à partir du", "a corrigé les heures de production du", and the like. Their details write the time zone, the VAT ("oui", "non"), an amount with its period ("420,00 € par an"), hours "30 h par semaine" and weeks "46 semaines par an".
- A system actor carries its name in French, written by the core (`nameShown`), as a person's does: `opening` is "Ouverture", `import` "Import", `example-data` "Données d'exemple"; its raw name stays the key of its chip.

### Claude's calls, 2026-12-05, for CPT-11.2

The appliances and the price of the kWh in the core. Bram can reverse each. Nothing of them shows on a screen yet: they have no table and no command until CPT-11.8, and no screen until CPT-11.6.

- An appliance (`Appliance`) holds a name, its rated power in kW and its utilisation in percent, each an exact ratio, so that 3,5 kW and 62,5 % are kept as typed; the power is above zero with no upper bound, the utilisation above 0 and 100 at most, 100 when none is given at creation. The utilisation is kept in percent, as the screen shows it, and the domain gives the share of the power it makes (`share_of_its_power`, 3/5 for 60 %) for the energy cost of CPT-11.4. The power is checked before the utilisation, so one refusal names one field.
- Two names are the same appliance's when they are equal once folded as a search folds them (`folded_for_a_search`), as for the fixed charges, so "four VENTILE" is refused while "Four ventilé" exists; a rename that changes only the case of its letters is a change, and the refusal never names the other appliance.
- The power and the utilisation of an appliance are changed by one use case (`change_appliance`) that takes either or both, a field not given keeping its value, and journals only the fields that differ; the name has its own use case (`rename_appliance`), since the stores hold that a name belongs to one appliance. There is no deletion (Q-1105), so neither the port nor the use cases have one. One outcome for every refusal (`ApplianceOutcome`), each with its field (`name`, `power`, `utilisation`). Journaled as `appliance` with `name`, `power` (kW) and `utilisation` (percent), the two numbers in the exact wire form of a ratio. The appliances are read in the order of their names in French.
- The price of the kWh (`KwhPrice`) is a third dated setting of the venue, beside the target hourly rate and the production hours: a `History<KwhPrice>` of values with identifiers of their own, one per day, from the latest, set from a day, corrected with its date kept, removed down to none, the price on a day being the latest dated that day or before, or the price missing (`MissingWorkSetting`, `kwhPrice`). The enum of the settings (`WorkSetting`) gains `KwhPrice`, so its refusals and messages are those of the other settings (`WorkSettingOutcome`, "the venue has no price of the kWh on …"), and its use cases share their body.
- The price of the kWh is an amount excluding tax above zero, exact with as many decimals as a bill gives (0,2516 €); a price of zero is refused, as the target hourly rate's is, so that a price not typed is said missing rather than costed at nothing. Journaled as `kwh-price` with `date` and `amount`.
- The price of the kWh has ports of its own (`KwhPriceRepository`, `KwhPriceReading`) rather than methods added to those of the settings of the work, so that the SQLite adapters of CPT-12.7 stay as they are until CPT-11.8 writes its table and its adapter; the appliances and the price each have a contract suite (`appliances_contract!`, `kwh_prices_contract!`) that CPT-11.8 runs on SQLite. `InMemoryVenueSettings` does not hold them yet: CPT-11.8 composes them with the operations.

### Claude's calls, 2026-12-05, for CPT-11.8

The appliances and the price of the kWh on SQLite, their operations and commands. Bram can reverse each. Nothing of them shows on a screen yet but the sentences of Activité: the screens are CPT-11.6 and CPT-11.7, and the read of Appareils is CPT-11.10.

- Two migrations, one per subject, as CPT-12.7 did: `0023_create_appliance.sql` and `0024_create_kwh_price.sql`. The tables refuse what SQL can say: a UUID of the one shape, a name not empty, a folded name taken, a power, a utilisation and a price above zero, a calendar day, one price per day. That a utilisation is 100 % at most is held by the domain on each read, as the 168 hours of a week are: such a row reads as a corrupted one, its read failing naming the appliance and none of its values.
- The appliances and the price of the kWh are data, as the venue's other settings are: they travel in an export and an import, and an export written before them imports with none, migrated.
- The appliances and the price of the kWh are composed in `VenueSettings` with the venue and its other settings, on one write unit whose actor is the person at the station, and `InMemoryVenueSettings` holds them too, so their operations run in memory and on SQLite; CPT-11.9 composes Recipes with them.
- Eight commands: `list_appliances`, `create_appliance`, `rename_appliance`, `change_appliance`; `read_kwh_price`, `set_kwh_price`, `correct_kwh_price`, `remove_kwh_price`. A write of an appliance answers the appliance as it is after it, rather than a page read again as Établissement's writes do: the read of the screen Appareils, with its counts and its sentences, is CPT-11.10's, and the step that creates its appliance (CPT-11.9) needs the appliance created. A write of the price answers the price read again with its history, as a setting of the work does.
- An appliance is answered with its power and its utilisation written (`6 kW`, `62,5 %`, the number to three decimals at most, its zeros dropped, before a space that never breaks) and as their fields hold them (`6`, `62,5`). A power and a utilisation are typed with or without their unit, whatever its case (`3,5 kW`, `60 %`); a utilisation left blank at creation is 100 %. A change sends only the fields it changes, the name having its own command.
- The price of the kWh is written as its bill gives it, to the cent at least and with its decimals beyond, six at most (`0,25 €`, `0,2516 €`), by the kernel's new `shown_amount_of_a_bill`, so that a price is never shown rounded to another; the journal says it the same.
- The refusals cross as the typed error on their field: a power or a utilisation that is no number (`not_a_number`), of zero (`not_above_zero`), a utilisation above 100 % (`out_of_range`), a day the calendar does not have (`not_a_day`), a price of zero (`not_above_zero`), a day that has a price (`date_already_has_a_value`); two new kinds, `appliance_name_already_used` on `name` and `unknown_appliance`; a price none has is `unknown_dated_value`, as for the settings of the work.
- Activité names an appliance by its name and a price of the kWh by its day as a sentence says it ("1er août 2026"); their sentences are "a créé l'appareil", "a modifié l'appareil", "a fixé le prix du kWh à partir du", "a corrigé le prix du kWh du", "a retiré le prix du kWh du"; their details say "Puissance : 6 kW", "Utilisation : 60 %" and the price as its bill gives it.
- The contract suites in memory of CPT-11.2 run from one file, `appliances_and_kwh_prices_in_memory.rs`, the name the ticket gives, as on SQLite.

### Claude's calls, 2026-12-05, for CPT-11.5

The appliance of a step in Recipes and on SQLite. Bram can reverse each. Nothing of them shows on a screen yet: until CPT-11.9 composes Recipes with Profitability, the application answers that the venue has no appliance, so every step keeps behaving as in M1.

- The appliance of a step is one of two things (`ApplianceOfAStep`): an appliance of the venue held by its identifier, or a name without an appliance. The content a use case writes and the journal carry them as two fields, `appliance` (the name) and the new `applianceId`, never both: a step given both is refused on `appliance`. The new field of the journal has no label, so Activité says nothing new until CPT-11.9.
- Recipes reads the appliances through two ports in its own words (`Appliances<S>` inside a write unit, `ApplianceReading` outside), as it reads the articles; an appliance is its identifier and its name, nothing of its power. A name matches an appliance when both are equal folded as a search folds them (`folded_for_a_search`), so "FOUR VENTILE" uses "Four ventilé". The port is asked after the domain has judged the step, so that a step refused for its text or its times is refused as before, and a change asks it only when it gives an appliance.
- A step whose name matches no appliance keeps its name without an appliance; an identifier the port does not know is refused (`UnknownAppliance`, on `appliance`), with nothing written.
- The addition of a step and the creation of a recipe from a photo's draft (CPT-24.6) write a step through one path (`add_step_in_a_unit`), so a step read from a photo that names an appliance of the venue uses it; an identifier refused in a draft is refused on `steps.N.appliance`.
- Linking a name to an appliance (`link_steps_to_appliance`) changes every step whose name without an appliance matches it, whatever its accents and case, one `recipe-step` entry per step, answered in the order of their recipes' names in French, then their positions. A name that is no name and an appliance the port does not know are refused, nothing written.
- The names without an appliance are read with their steps, each with its recipe, its position and its time, grouped by the name folded as a search folds it and sorted in French; the count of recipes using an appliance counts each recipe once, however many of its steps use it. Both read every step that has an appliance in one read (`steps_with_an_appliance`), whatever the number of recipes.
- The read of a recipe carries the appliances of its steps as the port answers them now, so its steps, its totals and its sheet say each by its current name. An appliance a step holds and the port does not answer is a fault of the adapters, not a case of the domain. The totals keep an appliance of the venue apart from a name without an appliance, even of the same letters, and keep grouping the names without an appliance as before, by their letters whatever their case.
- On SQLite, `recipe_step` gains `appliance_id`, a foreign key to `appliance` (migration `0025_add_appliance_to_recipe_step.sql`), the table made again since SQLite cannot change its checks in place, as `0014` did; a check holds that a step has a name or an identifier, never both, and its time with either. The migration links no step: every step of M1 keeps its name without an appliance, which the person links on the screen of CPT-11.6.
- Until CPT-11.9, the app crate composes a port that answers no appliance (`NoApplianceOfTheVenue`), and the expanded reads of the costs pass no appliance port, since they read no name of an appliance.

### Claude's calls, 2026-12-05, for CPT-11.9

Appliances and steps composed: operations, commands and tools. Bram can reverse each. Nothing of them shows on a screen yet but the sentences of Activité: the screens are CPT-11.6 and CPT-11.7, their reads CPT-11.10.

- The app crate fulfils Recipes' ports of the appliances from Profitability (`AppliancesOfProfitability`): inside a unit, by its identifier or by a name folded as a search folds it; outside any, each appliance a recipe holds read once by its name of now. An appliance a step holds and Profitability does not keep is a fault of the database, which fails the read naming the appliance.
- The creation and the renaming of an appliance link the steps of its name in their own write unit, as Purchasing asks what uses an article: Profitability and Recipes each give a write inside a unit (`create_appliance_in_a_unit`, `rename_appliance_in_a_unit`, `link_steps_in_a_unit`), and the operation runs both through a port of the venue's ports (`StepsNamingAnAppliance`). A write of a step that fails undoes the appliance and every entry with it. A name already used writes nothing, its steps untouched.
- A renaming links the steps of the name it gives even when that name is the appliance's own, so that a renaming is also a way to gather the steps of a name.
- A new command, `link_name_to_appliance`, links a name without an appliance to an appliance; it answers the appliance's name and the steps linked, each with its recipe and its number, in the order of their recipes' names in French, so that Appareils can say what changed. A name that is no name is refused on `name`, an appliance none has on `applianceId`.
- The step commands and the tools take the appliance of a step as an identifier (`applianceId`) or as a name (`appliance`), never both; a change sends `applianceId` only to set one, and removes the appliance by `appliance: null`, as before. Every step answered carries both, `applianceId` null for a name without an appliance, so that a screen knows a linked step from a name.
- `unknown_appliance` is now refused on a field, as every refusal of a field is: `id` for the commands of an appliance, `applianceId` for a step and a link; its message names the appliance.
- Activité says a linked step by its fields of before: the new field `applianceId` still has no label, so a step linked reads "Appareil : « four ventilé » devient rien" until the journal names an appliance by its identifier (question for Bram).

### Claude's calls, 2026-12-05, for CPT-11.3

The working time of a recipe and its labour cost in the core. Bram can reverse each. Nothing of them shows on a screen yet: the full cost that uses them is CPT-14.1.

- The recipes to cost carry the times of their steps in their order: the working time, and the appliance with its time, an appliance of the venue by its identifier or a name without an appliance as it is written (`StepToCost`), so that CPT-11.4 computes the energy from the same read. The resting time is left out, as it costs nothing (Q-304).
- The expanded reads of Recipes (`find_recipe_and_every_recipe_below`, `list_recipes_with_components`) now carry the steps of every recipe, rather than a read of the steps per recipe, which the contract of CPT-07.18 had foreseen: on SQLite, the recipes with their components, then the steps of those recipes, two statements of one read transaction, so one snapshot, whatever the number of recipes. The contract case that held that those reads carry no step now holds that they carry them in their order.
- The working time of a batch is exact, in minutes, never rounded: the sum of the working times of its own steps, a step without one counting for nothing (Q-1008), plus, per component holding a recipe, that recipe's working time times the quantity used over its yield (Q-1003). A recipe held by two components brings its time twice, once per component, as the material cost counts it. What each base brings keeps the base's own working time, so what comes from the bases below it is given at the share of each batch through it (the crème pâtissière brings 2 of the 12 minutes the crème citron brings to the tart), however deep, without being stored per path.
- A recipe has "no working time" when its working time is zero, its bases included: a recipe whose own steps have no time but whose bases do is complete. This cause stays when labour is left out, as the share of the workshop is carried by the same time (Q-1002); only the missing target hourly rate stops being a cause without labour (Q-1106).
- The labour cost is the working time in hours times the target hourly rate of the day, exact. A rate missing on the day gives 0,00 € and the cause naming the setting and the day (`MissingWorkSetting`), as the hourly cost of the workshop does for the production hours; a recipe without working time gives 0,00 € with its cause. The faults of the inputs are those of the material cost (`CostFault`), so the full cost of CPT-14.1 meets one kind of fault.
- The working time and the labour cost are functions of the domain without a use case: the full cost of CPT-14.1 reads the recipes and the rate of the day once for its four parts.

### Claude's calls, 2026-12-05, for CPT-11.4

The energy of a recipe and its cost in the core. Bram can reverse each. Nothing of them shows on a screen yet: the full cost that uses them is CPT-14.1, the words of the screens CPT-11.10.

- A step's appliance reaches the recipes to cost as the appliance itself, with its name, its power and its utilisation as Profitability keeps them (`ApplianceOfAStepToCost::Appliance(Appliance)`), rather than its identifier with the appliances given beside the recipes: the energy is then computed from the recipes alone, as the working time is.
- The app crate reads the appliances from Profitability's own store after the recipes, every appliance in one read, and only when a step read uses one: an appliance a step names was kept before the recipes were read and none is deleted (Q-1105), so a step whose appliance is not found is a store kept corrupted, which stops the read. The ports of the costs carry what reads the appliances (`CostsPorts::appliances`), taken by `CostsPorts::of` where Recipes reads those of its steps. The material cost of the proposals of components reads the recipes without their steps, so that it reads no appliance.
- The energy of a step is its rated power in kW times its time in hours times its utilisation, in kWh, exact; the energy of a batch, its own steps plus, per component holding a recipe, that recipe's energy times the quantity used over its yield, through every level, as the working time is (Q-1003). The energy is kept in kWh, and valued at the price of the kWh of the day apart (`energy_cost_of`), as the working time is valued at the rate: what a step or a base costs is its kWh at that price (`EnergyCost::of_kwh`).
- A step whose appliance is a name without an appliance is left out of the energy and makes it incomplete, naming the recipe that has the step, the number of the step from 1 and the name; a step of a base makes the recipes holding it incomplete with the same cause, given once however many components lead to it. The price of the kWh missing on the day gives 0,00 € and the cause naming the setting and the day (`MissingWorkSetting`), as the target hourly rate does. A recipe that uses no appliance has no energy and is complete: the electricity not computed per step is a fixed charge (CPT-12.1).
- The example data has no appliance before CPT-14.9: the test of AC1 links the name "Four ventilé" of the tart's step to an oven of 6 kW at 60 %, as the application links a name to an appliance.

### Claude's calls, 2026-12-05, for CPT-13.1

The channels in the core. Bram can reverse each. Nothing of them shows on a screen yet: their table is CPT-13.7, their commands CPT-13.8, their screen CPT-13.5.

- A channel (`Channel`) holds a name and three settings, each none until it is typed, as the mockup `Rentabilite-canal-vide` leaves them empty: the default VAT rate and the target margin rate in percent, exact ratios kept as typed (11/2 for 5,5 %), and the flat amount per piece, an `Amount` excluding tax. A rate is 0 % or more and below 100 %, so 0 % is a rate and 100 % is refused; a flat amount of zero is kept, as an amount none typed differs from one typed as zero. The checks run in the order of the fields on the screen (name, VAT, flat amount, target), so one refusal names one field.
- At a venue not subject to VAT (Q-1103) a default VAT rate is neither required nor refused: it is kept on the channel, and `Channel::default_vat_rate_at(venue)` gives none, so that what reads a rate later (CPT-13.3, CPT-14) asks through it; a venue that becomes subject to VAT again finds the rates it had.
- Two names are the same channel's when they are equal once folded as a search folds them, as for the appliances and the fixed charges ("marche" is refused beside "Marché"); a change of the case of its letters alone is a change, and the refusal never names the other channel.
- One use case changes the name and the settings together (`change_channel`, a `ChannelChange` with `Option<Option<…>>` settings: not given keeps, none empties), since the settings of a channel are one row of fields on its page with the name among them; its port writes the name and the settings at once (`ChannelRepository::replace_channel`), answering a name taken as a value as a rename of an appliance does. A creation takes the name alone (`create_channel`), as the mockup `Rentabilite-canal-nouveau` does. No deletion (Q-1105).
- The channels are read in the order they were created, which the read port promises (`ChannelReading::list_channels`) and the store keeps; a change keeps a channel in its place. CPT-13.7 keeps that order on SQLite by the order of insertion, never by name nor by identifier.
- Journaled as `channel` with `name`, `defaultVatRate`, `flatAmountPerPiece` and `targetMarginRate`, the numbers in the exact wire form of a ratio, a setting not typed as `null`; the creation names every field, a change only those that differ.
- The channels have ports, an in-memory store and a contract suite of their own (`channels_contract!`), run in memory here and on SQLite by CPT-13.7; `InMemoryVenueSettings` does not hold them yet, as for the appliances in CPT-11.2: CPT-13.8 composes them with the operations.

### Claude's calls, 2026-12-05, for CPT-13.2

Products and selling prices per channel in the core. Bram can reverse each. Nothing of them shows on a screen yet: their tables are CPT-13.7, their commands CPT-13.8, their composition with Recipes and Purchasing CPT-13.9.

- A sale (`Sale`) has an identifier of its own (UUID v7) and holds its channel, its product (`Product`, a recipe or an article by its identifier), its price of a piece including tax, its VAT rate of its own and its packaging. The rate and the packaging live on the sale now, though their use cases are CPT-13.3's and CPT-13.4's, so that stopping a sale removes them and journals each with its value before, as AC3 asks; a test gives them through the store in memory until then. A price is above zero, a rate of its own 0 % or more and below 100 %, a packaging above zero per piece.
- What may be sold is the product's to say (`ProductToSell::may_be_sold`): a recipe whose yield is a number of pieces, or an article dosed in pieces that is not packaging. An ingredient dosed in pieces may be sold too, since the ticket names packaging alone among the types. "An article dosed in grams" is read as any mass or volume (Q-1102). Each refusal names the product and the rule.
- A sale is made by its price alone (`sell_product`); a product already sold on the channel is refused (`already_sold`) rather than given a second price, its price being changed by `change_selling_price`; a price of zero is refused on both, as emptying a price is stopping the sale (`stop_selling`, Q-1105). The checks run in this order: the price, the channel, the product, whether it may be sold, whether it is sold there already.
- Journaled as `sale` with `channelId`, `productKind` (`recipe` or `article`), `productId`, `price` (euros including tax) and `vatRate` (percent, `null` when none of its own), and a packaging removed with its sale as `sale-packaging` with `saleId`, `articleId` and `quantityPerPiece`, the numbers in the exact wire form of a ratio; a stop journals each packaging in its order, then the sale.
- The products of a channel are listed in the order of their names in French, a recipe before an article of the same name; the channels of a product in the order the channels were created, as Canaux lists them. A channel none has lists no product.
- Recipes and Purchasing each ask where their object is sold through a port of their own (`RecipeSales<S>`, `ArticleSales<S>`), beside `ArticleUses`, rather than through a new kind of `ArticleUse`, since a change of the yield, the type or the unit asks it too. The refusals are new outcomes (`recipe_sold`, `article_sold`) carrying the channels each once in the order of their names in French, their message `... cannot be deleted: it is sold on the channel "Commande", the channel "Marché"` (the kernel's new `said_sold_on`). A recipe held by another is refused for that first; an article in use, or used as an ingredient, likewise.
- Until CPT-13.9 the app crate answers that nothing is sold (`SoldOnNoChannel`), and maps the new outcomes, never met, to the kind of refusal of a use with no data; CPT-13.9 gives them their kind and their data, and regenerates the bindings, so that no command or contract type changes here.
- The contract suite of the sales is written with CPT-13.7, once CPT-13.3 and CPT-13.4 have given the port of the sales its writes of a rate and of a packaging, so that it is written once against the whole port; the use cases run here on the store in memory.

### Claude's calls, 2026-12-05, for CPT-13.3

The VAT rate of a product on a channel in the core. Bram can reverse each. Nothing of them shows on a screen yet: their storage is CPT-13.7, their commands CPT-13.8, the margin that uses them CPT-14.2.

- The rate of a product on a channel (`VatRateOnAChannel`) says where it comes from: of its own (`OfItsOwn`), from the channel (`FromTheChannel`), missing (`Missing`, a `MissingVatRate` naming the channel by its identifier and its name), or none applying at a venue not subject to VAT (`NotSubjectToVat`, Q-1103), rather than missing there, so that CPT-14.2 never counts a rate as missing at such a venue. It is computed from the sale, its channel and the venue (`VatRateOnAChannel::of`), the default of the channel read through `Channel::default_vat_rate_at`, as CPT-13.1 asked.
- The price excluding tax is the price including tax divided by one plus the rate over a hundred, an exact `Amount` never rounded (69/11 € for 6,90 € at 10 %), the rounding to the cent left to what shows it; at a venue not subject to VAT it is the price typed, a rate of its own or of the channel being kept and not used; with no rate it is the `MissingVatRate`.
- A rate of its own is given (`set_product_vat_rate`) and removed (`remove_product_vat_rate`) by two use cases on the sale, through `SaleRepository::replace_sale`, which already keeps the rate; each is journaled as a change of the `sale`, its field `vatRate` alone before and after, rather than as an object of its own, since the rate is a field of the sale (CPT-13.2). The same rate written otherwise (5,50 for 5,5), or a removal from a product without one, records nothing; a rate out of bounds is refused on `vatRate` with the message of CPT-13.2; a product not sold on the channel is refused as `not_sold`. A rate of its own is kept at a venue not subject to VAT, as the default of a channel is.
- The rate is read outside any unit (`read_product_vat_rate`) through the venue, the channels and the sales, giving the sale, the channel and the rate, with the price excluding tax beside it (`VatRateOfAProduct::price_excluding_tax`). A product not sold there is refused as `not_sold`; a station without a venue yet is refused with a new outcome, `no_venue`, and the message of the venue (`NO_VENUE_MESSAGE`), since whether VAT applies is then unknown; the core makes the venue at startup, so only a station not started meets it.

### Claude's calls, 2026-12-05, for CPT-13.4

The packaging of a product on a channel and the costs of a channel in the core. Bram can reverse each. Nothing of them shows on a screen yet: their storage is CPT-13.7, their commands CPT-13.8, their composition with Purchasing CPT-13.9, the full cost on a channel CPT-14.6.

- The quantity per piece of a packaging is counted in the unit its article is dosed in (one box per piece, 5 g of a paper bought by the kilogram), so that it is costed as a component of a recipe is: converted to the unit of the price with the conversions the article holds. The packaging keeps the ratio alone, as CPT-13.2 journals it, and its costs read the unit of the article through the port of the products to sell (`ProductToSellReading`), its price through `ArticlesToCost`.
- Since a quantity means another one once its article is dosed in another unit (5 g would become 5 kg), Purchasing refuses an article used as packaging a change of its unit, as well as a change of its type and its deletion, naming the channels (`article_used_as_packaging`, the kernel's new `said_packaging_on`). The ticket names the type and the deletion; the unit is refused for the same reason.
- Three use cases on the sale (`add_packaging`, `change_packaging_quantity`, `remove_packaging`), the packaging named by its article, which packs a product on a channel once: an article added twice is refused (`already_packing`), its quantity being changed instead, as a product sold twice on a channel is. The checks of an addition run in this order: the quantity, the sale, the article (`unknown_article`), whether it is packaging (`not_packaging`, naming the rule), whether it packs the product already. A packaging of the sale none has is refused as `not_packing`. The article is read through `ProductsToSell` inside the unit, kept from deletion and from any change until it ends, as a product sold is.
- Each write is journaled as `sale-packaging`, as CPT-13.2 journals one removed with its sale: the creation with `saleId`, `articleId` and `quantityPerPiece`, a change with `quantityPerPiece` alone before and after, the removal with each field before. The same quantity written otherwise (4/2 for 2) records nothing.
- The port of the sales writes a packaging apart from its sale (`SaleRepository::add_packaging`, `replace_packaging`, `remove_packaging`), so that CPT-13.7 keeps it in a table of its own; `replace_sale` keeps the price and the rate, never the packaging.
- The costs of a channel for one piece (`channel_costs_of`, read by `read_channel_costs`) are each packaging that has a cost, in its order, then the flat amount of the channel when one is typed, each a part named (`ChannelCostPart`), and their exact total. A packaging without a unit price, or whose quantity does not convert to the unit of its price, is left out and named with the reason of the material cost (`MissingPackaging`, `MissingItemReason`), the costs incomplete. A flat amount none typed is no part; one typed as zero is.

### Claude's calls, 2026-12-05, for CPT-13.7

The channels and the sales on SQLite. Bram can reverse each. Nothing of them shows on a screen yet: their operations and commands are CPT-13.8, their composition with Recipes and Purchasing CPT-13.9.

- Three tables, one migration each: `channel` (0026), `sale` (0027) and `sale_packaging` (0028), the rate of its own on the sale's row as two nullable columns, since it is a field of the sale (CPT-13.3). Every setting, price, rate and quantity is two `TEXT` columns of base-ten digits as in every table; a setting none typed and a sale without a rate of its own keep both columns null together. A rate is checked 0 or more and below 100 on its digits, as the loss of a component is, so the tables refuse every value the domain refuses but a name longer than one line, which the domain judges on each read, as for the other tables.
- The channels keep the order they were created in by a column `position`, unique, the next after every one kept given to a channel created, never by the rowid, which `VACUUM` may renumber, nor by name or identifier, as CPT-13.1 asked. The packaging of a sale keeps the order it was added in the same way, a position per sale that stays when another is removed, as the components of a recipe do.
- A sale names its recipe or its article by a foreign key, exactly one of the two (a check), with one unique constraint per kind of product on the channel; the foreign keys have no cascade, so a channel, a recipe or an article sold, an article used as packaging and a sale that has packaging cannot be deleted under them. Until CPT-13.9 composes the sales with Recipes and Purchasing, nothing writes a sale, so the refusal of Recipes and Purchasing still answers that nothing is sold.
- A name taken and an article packing a sale already are answered by their unique constraint as values (`ON CONFLICT ... DO NOTHING`); a product sold on the channel already is read first under the write lock, since the product is in one of two columns, the unique constraints staying the last word as an error. A packaging is written by its identifier, its sale and its article, so that one of another article is not replaced, as the store in memory answers.
- A sale is read with its packaging in one statement (a `LEFT JOIN`), so at one time outside any unit; a row the domain refuses, a price of zero kept past the checks among them, makes the read fail naming the sale, never its values.
- The contract suite of the sales (`sales_contract!`), left by CPT-13.2 for this ticket, is written once against the whole port: the sales, their rate, their packaging through `add_packaging`, `replace_packaging` and `remove_packaging`, and the use cases with their entries. Its harness keeps the products a sale names (`SalesHarness::keep_product`), which the database asks for by its foreign keys, as the harness of Recipes keeps an article. The case of forty digits above and below is a case of both suites, the channels' and the sales', so it runs in memory too.
- The new tables are data: they travel in the export and the import as every table does, and the loading of the example data names their rows "the channel", "the sale" and "the packaging".

### Claude's calls, 2026-12-05, for CPT-13.8

The operations and the commands of the channels and of the sales. Bram can reverse each. No screen calls them yet: the screen Canaux is CPT-13.5 and CPT-13.10, its reads CPT-13.11.

- They are composed in `VenueSettings` at the root of the application, with the venue, the fixed charges and the appliances, on the same stores of SQLite, the same identifiers and the same actor: a channel is a setting of the venue as the others are, and one composition keeps one write lock per unit. The steps of the recipes those ports carried (`steps`) became `contexts`, the type `StepsOfRecipes` `RecipesAndPurchasing`, since they now also give the products to sell.
- Selling a product asks Recipes and Purchasing what the product is (`ProductsToSell`): it is composed in this ticket, on SQLite, read for a change in the unit that sells or packs, so that the write lock keeps the recipe or the article as it is read. The reverse ports, where a recipe or an article is sold as Recipes and Purchasing ask it (`RecipeSales`, `ArticleSales`), stay CPT-13.9's and still answer that nothing is sold.
- Eleven commands: `list_channels`, `read_channel`, `create_channel` (by its name alone, the settings typed afterwards), `change_channel` (only the fields given, a setting typed blank emptied), `sell_product`, `change_selling_price`, `change_product_vat_rate` (a rate typed blank gives the default of the channel back), `stop_selling`, `add_packaging`, `change_packaging_quantity` and `remove_packaging`. A sale is named by its channel and its product (`SoldProduct`, a kind and an identifier), never by its own identifier, as the screen knows it; a packaging by its article. Each write answers the channel or the sale as it is after it, a stop as it was. No channel is deleted (Q-1105).
- A sale is kept in one unit with its rate of its own and its packaging (`sell_product_with_its_packaging`, a use case of `comptoir-profitability`), each journaled, or nothing is kept: the new sale of the screen gives all three at once. Each article given as packaging is read through `ProductsToSell` before the sale is written. A quantity of the list typed wrong is refused on its place (`packaging.0.quantityPerPiece`) before anything is written.
- A rate is written with its number as its field holds it, a space that never breaks and `%` (`10 %`, `5,5 %`), and read with or without its sign; an amount, the flat amount and the price, to the cent at least with the decimals it has beyond (`0,15 €`, `3,50 €`), as the bills are. Each setting is answered written and as its field holds it, both `null` until typed; a quantity per piece as its field holds it (`0,5`).
- The refusals of the epic are kinds of the typed error: `channel_name_already_used` and `unknown_channel` with the field they are about, `product_not_counted_in_pieces`, `product_already_sold`, `product_not_sold`, `article_not_packaging`, `article_already_packing` and `article_not_packing`; a product none has is `unknown_recipe` or `unknown_article` by the kind asked, an article that is packaging `article_is_packaging`, a missing venue `no_venue`. A rate out of bounds is told below zero or not below a hundred by the rate typed, the domain saying one message for both.
- Activité names a channel by its name, a sale by its channel and its product, and a packaging by the sale it packs and its article. The product of a sale is a recipe or an article by the kind its entry tells (`productKind`), so the journal crate gains a reference of a told kind (`ToldReference`), rather than two references of which one would always be unnamed. Its sentences: "a créé le canal Traiteur", "a mis en vente Limonade exemple sur le canal Commande", "a arrêté la vente de ... sur le canal ...", "a ajouté l'emballage ... à ... sur le canal ...", the changed fields said "Nom", "TVA par défaut", "Forfait par pièce", "Marge cible", "Prix", "TVA" and "Quantité par pièce".

### Claude's calls, 2026-12-05, for CPT-13.9

Channels, Recipes and Purchasing composed in the app crate. Bram can reverse each. No screen shows the new refusals yet: a screen shows them as it shows the others, until its own ticket says them.

- Where a recipe or an article is sold, and where an article is packaging, is read through the stores of the unit that deletes or changes it, from the sales of Profitability: the port of the sales gains two reads for a change (`SaleRepository::channels_selling_for_change`, `channels_packed_with_for_change`), each one statement on SQLite, rather than reading every sale of the product and then each channel, so that a refusal costs two statements whatever the number of channels. Both are cases of the contract suite of the sales, run in memory and on SQLite.
- The app crate composes them as `SalesOfProfitability` (`src/sales.rs`), which replaces `SoldOnNoChannel` and restates a channel in the words of Recipes and of Purchasing (`NamedChannel`). It is a port of its own in the ports of Recipes and of Purchasing (`sales`), beside the appliances and what uses an article, rather than a part of `WhatUsesAnArticle`, so that the operations tested in memory are told where a product is sold (`InMemoryRecipeSales`, `InMemoryArticleSales`) as they are told its uses.
- The order of the checks is the domain's, unchanged: what uses the object first (its offers, then the recipes that hold it), then the channels it is sold on, then those it is packaging on. A unit that deletes or changes a recipe or an article holds the lock of writing from its first statement, so a sale or a packaging made meanwhile from another connection is either kept first and named by the refusal, or meets the object as that unit leaves it: unknown, or no longer sellable or packaging. The foreign keys of `sale` and `sale_packaging` stay the last word, never met by an operation.
- Three new kinds of the typed error, named after the outcomes of the domain: `recipe_sold`, `article_sold` and `article_used_as_packaging`, each with the channels as data (`ChannelsNamed`: each channel by its identifier and its name, each once in the order of their names, and `channelsShown`, their names joined as French writes a list, as `usesShown` is for the uses of a recipe). Their message is the domain's, as the other refusals of a use say theirs.

### Claude's calls, 2026-12-05, for CPT-13.6

The duplication of a sold recipe. Bram can reverse each. No screen changes: the copy opens on its page as it did, with its channel cards once CPT-14.7 draws them.

- The copy of the sales is a method of the port of the sales Recipes already has (`RecipeSales::copy_sales`), beside where a recipe is sold, rather than a port of a second kind: the duplication asks it through the stores and the entries of its own unit, so that the copy, its components, its steps and its sales are kept, or none of them, as one unit. The port is given the identifiers of the duplication, so that the app crate composes it without a generator of its own.
- Profitability copies each sale as a sale a person makes is checked (`sell_in_a_unit`: the channel, the copy as a product to sell, the articles of its packaging, a sale already there), rather than writing the rows as they are: a refusal then says why, in the words of the sales. The channels are copied in the order of their names in French, as the refusals name them, so that the journal reads the same on every run; each sale is journaled with every field, its rate of its own included, then each of its packaging, as a sale made with its packaging is.
- A refusal of the copy of the sales is a refusal of the duplication (`SalesNotCopied`, with the message of Profitability), and the operation answers it as `database`, the failure of the stores, rather than a new kind of the typed error: the copy is a new recipe with the yield of a recipe sold, on channels never deleted, packed in articles kept packaging while they pack, so only a store kept corrupted meets it, and `duplicate_recipe` keeps its shape and its bindings.


### Claude's calls, 2026-12-05, for CPT-14.9

The example data and the reference cases of M2. Bram can reverse each. The figures show on the screens of M2 once they read the core (CPT-14.12 and after); the tart's are those of the mockups.

- The identifiers of the data of M2 share one first digit, 9, the second saying the kind (91 a fixed charge, 92 an amount of one, 93 a target hourly rate, 94 production hours, 95 an appliance, 96 a price of the kWh, 97 a channel, 98 a sale, 99 a packaging), since the first digits 1 to 8 are taken by M1.
- What the mockups do not give is an example of the set, chosen for the figures they do give. The citron vert is bought from the Primeur in a net of 1 kg at 2,00 € (17 November); "Sachet kraft", packaging, from the Emballages in a lot of 500 at 25,00 €, packs the cookie on Marché; "Limonade 33 cl" is bought from the Grossiste in a pack of 24 at 26,40 €, 1,10 € a bottle. The working and oven times of the flan, the cookie, the financier and the paris-brest are those that give the full costs the mockups draw for them (1,92 €, 0,96 €, 0,71 € and 2,88 € a piece); the steps of the entremets say what its components are.
- Événement, which the mockup draws without products, is set at 10 % of VAT, no flat amount and a target of 40 %, as Salon de thé. No product has a VAT rate of its own: each takes its channel's. The paris-brest is sold on Salon de thé at 4,60 €, 31,2 % under its target of 40 %; the entremets on Commande at 48,00 € without packaging, its margin "at most" since its cost is incomplete.
- The loader writes the settings of the venue, then the appliances, before the articles and the recipes, so that a step naming an appliance of the venue is linked to it as it is added (CPT-11.9) and the set's steps keep their names only where no appliance has it ("Four à sole"); the channels and the sales come last. It does not write the venue: the core makes it when it opens a database (CPT-12.5), and the venue is no data the set gives.
- The generator of the loader is given every identifier a use case draws, in its order, rather than one: a fixed charge draws its own then its first amount's, a sale its own then each packaging's. A write that leaves one undrawn fails the load as before.
- `reference-cases.md` keeps one file with two parts, the second after a heading of the first level, read by the same parser, rather than a second file: the cases of the full cost name the material cost of the first part as their part "Material". A figure that no decimal writes exactly is written as a fraction (`7/30 kWh`), so that every line is exact and the tests compare without rounding; a rounded figure says how it is rounded ("rounded to the cent", "rounded up to the cent", "rounded to the tenth").
- A name of the set that is no supplier nor the venue is held to be a common name, a capital at its start alone and no figure (`fictional_only.rs`), since "Four ventilé" or "Loyer du laboratoire" with " exemple" would not be the mockups' words; a brand or a business would bear a capital further on.

### Claude's calls, 2026-12-05, for CPT-14.1

The full cost of a recipe in `comptoir-profitability`. Bram can reverse each. Nothing of it shows on a screen yet: its composition on SQLite and its commands are CPT-14.12, its screens CPT-14.3 and after.

- One computation gives both totals, with labour and without it (`FullCost::with_labour`, `without_labour`, picked by `FullCost::total` with the labour switch), rather than a computation per position of the switch: the switch then changes no read, and each total carries what it misses, the target hourly rate missing being a cause of the total with labour alone (Q-1106). The labour part is always valued with labour included, so that a screen shows what labour would cost when the switch leaves it out.
- What a full cost misses is one list in the order of the parts, material, labour, energy, then the share of the workshop: each article without a price once with every path (the items of the material cost), no working time once, though it leaves both the labour and the share of the workshop at zero, each step whose appliance is a name without an appliance once with every path from the recipe costed to the recipe of the step, and each setting missing on the day with its day. The paths of a step are found through the energies of the bases, so no part reads the recipes twice.
- The use cases read the full cost today at the venue (`StationTime`), the day Purchasing prices the articles on, rather than on a day asked: a material priced on one day and settings read on another would be no full cost of either day. The domain takes the day, so a read on another day needs only articles priced on it.
- The use cases read every port on one error type, as the costs of a channel do; the recipes and the articles to cost kept in memory answer the in-memory error of the other stores (`InMemoryFailure`) rather than none, so that they are read beside the venue's stores in memory.
- The full cost of an article resold as it is (the Limonade 33 cl of the reference cases) is no full cost of a recipe: it waits for the costs of a channel (CPT-14.6) and the margin (CPT-14.2), which take a product. The tests compute every case of a recipe the file writes.
- AC4 is read as two cases: on a venue without production hours, the entremets names its purée de framboise, its step 3 and the setting, every recipe missing the setting the same way, and its batch is 28,80 € at least, the share of the workshop counting zero; on the set's venue, the entremets alone reads at least 33,30 €, as its reference case writes.

### Claude's calls, 2026-12-05, for CPT-14.6

The full cost of a product on a channel in `comptoir-profitability`. Bram can reverse each. Nothing of it shows on a screen yet: its composition on SQLite and its commands are CPT-14.12, its screens CPT-14.7 and after.

- The full cost on a channel is per piece, as a sale is: the full cost per unit of a recipe, whose yield a sale holds in pieces, or the purchase price of one piece of an article resold as it is, plus the costs of the channel for one piece (`channel_full_costs_of`, `ChannelFullCost`). It keeps what it is made of: the full cost of the recipe with its four parts, shared by every channel the recipe is sold on, or the purchase price of the piece (`CostBeforeTheChannel`), and the costs of the channel with their parts (`ChannelCosts`).
- One computation gives both totals, with labour and without it, as the full cost of a recipe does; for an article both are the same, it has no labour.
- The purchase price of a piece is the unit price of the article's preferred offer for one piece of the unit it is dosed in, as Purchasing gives it to cost (`ArticleToCost`), the same price the material cost and the packaging read. An article without a unit price is costed at zero and names its purchase price with its reason (`ChannelFullCostCause::PurchasePrice`), the cost incomplete, as an ingredient without a price is.
- What the full cost on a channel misses is one list: the causes of the full cost of the recipe, in their order, or the purchase price missing, then each packaging left out (`ChannelFullCostCause::Packaging`).
- Two use cases read it today at the venue: `read_full_costs_of_product`, one product on every channel it is sold on in the order the channels were created, none for a product sold nowhere; `read_full_costs_on_channel`, every product of one channel in the order the products of a channel are listed (their names in French, the order of `read_products_of_channel`, now shared), a channel none has refused as `unknown_channel`. The articles to cost are read once for the recipes, the resold articles and the packaging; the recipes and the settings of the venue are read only when a recipe is sold, every recipe for a channel so that the reads do not grow with its products, one recipe and what it holds for a product.
- A sale whose product, channel or article of a packaging is not given, or whose product does not count in pieces, is a fault of the inputs (`CostFault::SoldProductNotGiven`, `SaleChannelNotGiven`, `SoldProductNotInPieces`), which a sale never holds: a product sold is never deleted nor changed to another unit (CPT-13.9).
- The ticket names `tests/channel_costs.rs` for the use case, the file of the costs of a channel of CPT-13.4: the use cases of the full cost on a channel are tested there in a module of their own, `full_cost_on_a_channel`.

### Claude's calls, 2026-12-05, for CPT-14.2

The margin, the margin rate, the target and the minimum price of a product on a channel in `comptoir-profitability`. Bram can reverse each. Nothing of it shows on a screen yet: its composition on SQLite, its commands and the words of its figures are CPT-14.12, its screens CPT-14.7 and after.

- The margin keeps its full cost on the channel, its price including tax, its VAT rate with where it comes from and the target of the channel (`Margin`), then two totals, with labour and without it, each its margin in euros and its rate in percent, exact, its state and its minimum price (`MarginTotal`), as the full cost gives both.
- The minimum price is the one figure the domain rounds: the fewest whole cents including tax that reach the target, the full cost on the channel divided by one minus the target, times one plus the VAT rate, rounded up (`Amount::rounded_up_to_cents`, added to the kernel). A price rounded to the nearest cent could miss the target by a fraction, and a price is typed in cents. At a venue not subject to VAT it is the price excluding tax rounded up the same way.
- The state is incomplete as soon as the cost misses something, whatever the rate, then without a target (`MarginState::NoTarget`) when the channel has none yet, then reached at the target or above, under it below. Without a target no minimum price is given; a channel's target is none until it is typed (CPT-13.1).
- A product whose VAT rate is missing, of its own and on its channel, has no price excluding tax, so no margin: the figures are that missing rate naming the channel (`Margin::figures`), and it counts among the products to look at, as a margin that cannot be known needs a rate typed.
- The products of a channel are read first those to look at, under the target, incomplete or without a VAT rate, then the others, each group in the order the products of a channel are listed; the use case takes the labour switch for that order alone (`read_margins_on_channel`), both totals being given whatever it says. One product on every channel keeps the order the channels were created, as its full costs do.
- The use cases read the venue only when there is a margin to compute, and refuse a station without a venue as `no_venue`, as the VAT rate of a product does, since whether VAT applies is not known.

### Claude's calls, 2026-12-05, for CPT-14.12

The composition on SQLite, the operations and the commands of the full cost and the margins, and the words of their figures. Bram can reverse each. Nothing of it shows on a screen yet: its screens are CPT-14.3, CPT-14.4, CPT-14.7 and CPT-13.5.

- Five commands, each with the labour switch as an argument (`labour`: `included` or `left_out`) rather than both positions in one answer: `read_full_cost`, `list_full_costs`, `read_margins_of_product`, `read_margins_on_channel` and `list_recipe_tiles_on_channel`. Each answers the figures of the position asked, the labour part still valued and shown struck through (`isCounted: false`) when it is left out, as the mockups show it.
- The margins of a product answer every channel in the order they were created, with its target written and the margin `null` where the product is not sold, so that a page lists Événement as not sold without a second read. A margin row carries the product by its identifier and kind, not its name: the screens hold the names already.
- The products to sell are read through the use cases that list the recipes of Recipes and the articles of Purchasing, each only when a sale names one of its kind (`ProductsReadFromRecipesAndPurchasing`). A product sold that neither has is a fault a store kept corrupted alone gives (a product sold is never deleted, CPT-13.9), answered as `database`; the failure is made by a function given with the ports (`not_kept`), so that the same composition runs on SQLite and in memory.
- The tiles of a channel read the margins on the channel and every full cost, two reads that are not one transaction, as the costs read Purchasing and Recipes. A recipe sold shows its full cost on the channel and its rate; a recipe not sold its own full cost per unit of its yield and "Pas vendue ici"; a base, whose yield is a mass or a volume and which no channel sells, its full cost per kilogram or litre, without a rate. The tiles to look at (sold under the target, incomplete, or without a VAT rate) come first, each group in the order Recipes gives them.
- The words, in those of the mockups where they write one: the details of the parts ("9,60 € la fournée, au prix des offres retenues", "1 h 12 de travail à 20,00 € de l'heure", "... de travail, hors du coût" when labour is left out, "... de travail, le taux horaire cible manque", the names of the appliances joined in French as typed, "le prix du kWh manque", "1 h 12 à 9,00 € de l'heure, le coût de l'atelier", "les heures de production manquent"); the shares said in one text ("Matière 21 %, Main d'oeuvre 53 %, Énergie 1 %, Part de l'atelier 24 %"); what is missing by its name and why ("aucune offre", "appareil inconnu, étape 3", "réglage de l'établissement, non saisi"); the notes "À l'objectif de 40 % dès 6,87 € TTC.", "Il faudrait 6,54 € TTC pour atteindre 35 %.", "Marge au plus : le coût est incomplet." and, the VAT rate missing, "La TVA manque : saisissez-la sur le canal ou sur le produit pour connaître la marge.". "TTC" is left out at a venue not subject to VAT; no packaging or no flat amount reads "aucun".
- Where the mockups write a sentence the core cannot know, the core says what it knows: the foot of an incomplete tile names the first of what it misses ("Au moins : Purée de framboise, aucune offre") rather than the mockup's "la purée de framboise n'a pas de prix"; the appliances are named as typed, not shortened as the mockup's "batteur"; a base has no foot yet, the mockup's "Sert dans N recettes" being the list of recipes' own read (CPT-14.4).
- A rate and a target are drawn on a bar of 100 as numbers of SVG (`rateDrawn`, `targetDrawn`), a rate below zero at the start and above a hundred at the end; the cost stack the same way, each part its start and width. A duration is shown to the whole minute, rounded half up.

### Claude's calls, 2026-12-05, for CPT-14.8

The preferences of the station that the costs and the margins read, the button "Main d'oeuvre" and the items of Présentation. Bram can reverse each. Where the screens differ from their mockups, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.8-1 and G-14.8-2), not decided here.

- Each preference is one file of the folder of the data, as the appearance and "Rechercher automatiquement" are: `labour` keeps one word, `included` or `left_out`, `channel` the identifier of the channel last chosen (`station_preferences::StationPreferencesFiles`). A file missing or that cannot be read gives labour included and no channel; a channel kept that the core no longer lists, after an import, reads as none, the file left as it is, so that nothing is written by a read.
- Three commands of the main window: `read_station_preferences`, `choose_labour` and `choose_channel`, each answering the preferences as kept (`StationPreferences`: `labour` as the commands of the costs take it, `channelId` or `null`). A channel none has is refused as `unknown_channel` on `channelId` and nothing is kept; a preference that cannot be written is `preference_not_kept`, and the screen keeps what it showed. Nothing is journaled.
- Présentation says them, built by the shell from `menu::presentation_entries`: "Avec la main d'oeuvre" (⇧⌘L), a check item checked while labour counts, then the submenu "Marge sur le canal" with the channels the core lists in the order they were created, the one chosen checked, greyed while there is none, after "Fiche technique ou édition" as the Prune A reference places them. The bar is built with labour included and no channel, then said again by the shell each time a command reads or keeps the preferences (`desktop::show_presentation`); the frame reads them once it shows, and again after an import, which reloads the window, so the channels follow what the core lists then. A new channel shows in the submenu at the next read of the preferences.
- Their items are sent to the window as the other items of the application are (`comptoir:menu-item`, a channel as `channel:` and its identifier), and the frame chooses as the button and the pop-up do (`StationPreferencesProvider` of `apps/web/src/profitability/station-preferences.tsx`), so that the shell keeps them, the menu and the screens in one place. A check item of macOS turns its own mark when clicked; the shell sets it again from what it kept after each choice.
- The button "Main d'oeuvre" is `Button` of `packages/ui` with the hand of the working time and `aria-pressed`, pressed while labour counts; its name stays "Main d'oeuvre" and its tooltip, its description for assistive technology, says "Les coûts comptent la main d'oeuvre" or "Les coûts sont sans la main d'oeuvre". It is drawn once the preferences are read: in the toolbar of the list of recipes before the search, a separator between them, while the list holds a recipe; on a recipe in Édition after the mode switch, a separator before it, and not on the technical sheet, which shows no cost.
- A screen that shows a cost reads the labour of `useStationPreferences` and asks the core again when it changes. No screen of this ticket shows a cost that depends on it; the stage has a fixture screen of Recipes in the frame that asks `read_full_cost` with it (`LABOUR_COST_FIXTURE_PATH`), and the stage answers `read_station_preferences` to every screen as a station that never touched them, as it answers `enable_menu_items`.

### The appliances of the venue in the reading of a photo, 2026-12-06

Bram validated the mockups `Photo-appareils` and `Photo-appareil-relier`, drawn on the draft of the acceptance of 0.1.0-rc.5. They move from the proposals to the screens of M2, and become CPT-11.11.

- The reading of a photo is told the names of the venue's appliances, as it is told those of the articles; their power and their use never leave the Mac.
- The core matches the appliance of a step read to an appliance of the venue by its name without regard to accents or letter case; the model chooses among the names it is told, the core never guesses.
- A name the venue does not have stays on its step, marked "aucun appareil de ce nom", as an article "à créer"; the recipe is created anyway, and the full cost reports the energy missing. On the draft, the name opens a menu: an appliance of the venue, "Créer l'appareil…", or keep the name.


### Claude's calls, 2026-12-06, for CPT-12.6

Rentabilité in the sidebar, its entries and ⌘3, and the venue's name in the sidebar and at the foot of the printed sheet. Bram can reverse each. Where the screen differs from its mockup, the gaps are in the registry (`tickets/12-venue-settings/gaps.md`, G-12.6-1 to G-12.6-3), not decided here.

- The entries of Rentabilité are at `/rentabilite/canaux`, `/rentabilite/etablissement` and `/rentabilite/appareils`; the entry Rentabilité and its item of Présentation, "Rentabilité" ⌘3 (id `profitability`), lead to Canaux. Until its screen each entry is a toolbar with its name and Prune A's `EmptyState`: the badges of what it will hold in the hues of the mockups (the channels' coffee, bag and store; the hand of the rate, the clock of the hours and the house of a charge; the appliances' flame, pot and snowflake on `signal`) and one sentence on what will be there. Établissement takes the same shape until CPT-12.4. They read nothing from the core.
- The area and its entry are marked current as Achats and its entries are since CPT-25.20: the entry chosen carries `aria-current="page"` and the pill, the area holds the list of its entries under its link, which carries no `aria-current`, so that a screen reader hears one current page in the navigation.
- `read_sidebar` answers `venueName`, `null` while the venue has none or before the core made it, read through the venue's port of the unit Purchasing is composed with. The frame reads it once it shows and again each time the database changes or the window takes the focus back (`useAskedListing`), so that a name typed on Établissement follows; the screens that show counts read the sidebar for them as before. The stage of the component tests answers `read_sidebar` to every screen as a venue without a name and nothing counted, unless the test answers it.
- `read_recipe_sheet` answers `venueName` too. The foot of the printed page keeps "Comptoir" at its left and writes at its right "Pâtisserie exemple, fiche du 30 nov. 2026", or "Fiche du 30 nov. 2026" as before while the venue has no name.
- `Sidebar` of `packages/ui` gains `venue`, drawn as Prune A's brand draws it under the name (12 points on 16, `side-muted`), on one line cut by an ellipsis; the gallery has its view `frame-venue`. The icons `trending-up` (the entry Rentabilité), `coffee`, `shopping-bag`, `store`, `house` and `cooking-pot` join those of `packages/ui`.

### Claude's calls, 2026-12-06, for CPT-12.4

Établissement, the venue and the work. Bram can reverse each. Where the screen differs from its mockup, the gaps are in the registry (`tickets/12-venue-settings/gaps.md`, G-12.4-1 and after), not decided here.

- `read_work_settings` and every write of the rate or the hours answer three texts more, written by the core: `dayShown`, today at the venue as a field of a day holds it ("1er déc. 2026"), which the sheet's "À partir du" holds as it opens; `missing` of the rate and of the hours, the sentence shown in place of a figure never given ("Saisis un taux horaire cible pour compter le travail dans le coût complet des recettes.", and for the hours the sentence of the hourly cost of the workshop); and `explanation` of the hours, the callout of the mockup under "115 h" ("30 h par semaine × 46 semaines travaillées ÷ 12 mois. Les semaines de fermeture ne produisent rien, mais le loyer court quand même : elles comptent dans le coût de l'atelier."), since it writes figures. The sentence under the rate, which writes none, is the catalog's.
- The name is sent as typed when the field is left or Return is pressed, only when it differs from the name the core holds; a refusal is said on the field, which keeps what was typed. The time zone is sent once chosen, the VAT once its way is pressed; each answer is the venue shown from then on. The screen reads the venue and the work again once the database changed or the window takes the focus back, as the lists do.
- The time zone is `Select` of `packages/ui`, which gains an icon before its value (`icon`) and the width of its value (`isFitted`, Prune A's `PopUpButton` by default); the list holds every zone `list_time_zones` answers, its letters moving to a zone as a pop-up of macOS does. `Sheet` gains the width of the mockup's sheet, 580 (`SheetWidth.Setting`); a line's value takes a muted tone (`RowTone.Muted`), for the days of the past.
- The sheet opens with today and the value of today in its fields, the value focused; the production hours take the same shape with "Heures par semaine" and "Semaines par an" in three columns. A value is typed at the end of its field, the rate with its euro sign as the core writes it ("20,00 €"), which the core takes off.
- A line of the history is corrected in place: "Corriger" (the pencil, named with its line) turns it into its field or fields and "Annuler" and "Corriger"; "Retirer" (the bin) sends the removal at once, the figure and the history following the core's answer. The deletion is not behind the banner of P-16: the sheet is modal, and the banner under it could not be reached until it closes. Bram is asked in the report whether he wants an undo inside the sheet instead.
- The screen is split (`isSplit`), its `Content` alone until CPT-12.9 adds its inspector beside it.

### Claude's calls, 2026-12-06, for CPT-12.9

Établissement, its inspector: the hourly cost of the workshop and the fixed charges. Bram can reverse each. Where the screen differs from its mockup, the gaps are in the registry (`tickets/12-venue-settings/gaps.md`, G-12.9-1 and after), not decided here.

- Each amount of a charge carries its line written by the core (`label` of `ShownFixedChargeAmount`, "576,00 € par an"), as a rate carries "20,00 € de l'heure", so that the screen writes no period after an amount; the bindings are generated again.
- The inspector reads the charges with the venue and the work (`list_fixed_charges`), and shows the hourly cost of the workshop of the last answer that carries it: a write of the rate or the hours answers the work with it, a write of a charge the charges with it. "au 1er déc. 2026" is the core's day after "au"; under the figure, the core's sentence, then "Chaque recette en porte sa part pour son temps de travail.", which writes no figure, from the catalog; without production hours, the core's sentence of what is missing in place of both.
- Every charge carries the slate badge of the house, the one CPT-12.6 gave a charge, at 28 points, since a charge has no icon of its own; the charges come in the order of their names, as the core lists them.
- "Ajouter une charge" opens "Nouvelle charge" in the last row; the day is prefilled with today at the venue as the cost of the workshop writes it (`dayShown`), the period on "par mois". The amount per month under "À partir du" is asked of the core (`check_fixed_charge_amount`) each time the amount or the period changes, the last answer alone shown, nothing while the amount is empty or refused. A form opened in the last rows is brought into view whole, then its first field takes the focus.
- A charge opened in place, its row a button, shows in the same form row its name, saved once left or on Return as the venue's name is; "Montants", each line with "Corriger", which turns it into its amount and its period with "Annuler" and "Corriger", and "Retirer", sent at once as in the sheet of a setting; "Nouveau montant" with the same fields as a new charge and "Ajouter le montant", emptied once added; then "Supprimer la charge" at the start and "Fermer" at the end. "Fermer" and Annuler give the focus back to the row of the charge, a charge or a form closed otherwise to "Ajouter une charge".
- "Supprimer la charge" hides the charge behind the banner ("Charge fixe supprimée : Entretien des machines.", an example), as every deletion (P-16); the deletion is sent at once, a charge the core no longer has counted as deleted, and the screen reads the venue, the work and the charges again once the core answered it, so the total and the workshop follow; "Annuler" undoes it from the journal and reads the charges again ("A deletion written at once, undone from the journal").
- A refusal is said on its field in French from the catalog, by its kind and its reason, as on the sheet of a setting, the core's messages being written in English for the log: a name taken, an amount below zero or not read, a day not read or taken; the only amount of a charge kept is said under its amounts, with the way to stop the charge or to delete it.
- The journey of AC2 runs on the example data read on 1 December 2026, the day of the mockup, which the fixture of the example data takes as an option (`exampleDay`), the others keeping the set's today, 30 November.

### Claude's calls, 2026-12-06, for CPT-11.10

The costs of the steps and the screen Appareils, read from the core. Bram can reverse each.

- The costs of the steps are a read of their own, `read_step_costs` (the recipe's identifier and the labour switch), beside `read_recipe` as `read_recipe_cost` is, rather than fields added to `RecipeOnItsPage`: the read of a recipe stays free of the settings of the venue and of the switch, and a screen asks the costs again when the switch or a setting changes without reading the recipe again. Each step answers its labour and its energy written, the line of the computation of its energy, and its unknown appliance with the label of the button that creates it; the heading follows.
- Profitability computes them (`domain/step_costs.rs`: `costs_of_the_steps`, `energy_of_an_appliance_to_create`), pure, exact, rounded only when written: the steps of the recipe itself, never what its bases bring, which the full cost carries. The totals of the heading take each appliance of the venue in the order the steps first use it, its time and its energy summed.
- The times of every name without an appliance are summed under one "d'appareil inconnu" in the heading, whatever the name, as the mockup writes one; the steps say each name.
- A setting missing is said for what it leaves out: "Main d'oeuvre : le taux horaire cible manque", "Énergie : le prix du kWh manque" (with no line of computation), and in the heading the time without its amount. With the labour switch off, no labour is answered, the working time still in the heading.
- The energy of an appliance to create (`check_appliance_energy`) takes the power, the utilisation and the time as typed, 100 % when the utilisation is empty, refused as the creation of an appliance refuses them, on their fields; without a price of the kWh it answers the product with "le prix du kWh manque". It writes nothing.
- The screen Appareils is one read (`read_appliances_page`), its steps read once whatever the number of recipes (`read_steps_with_an_appliance` of Recipes, AC5). Its subtitle says "1 appareil dont…" for one and "Aucun appareil dont…" for none. The computation shown is that of the step of highest energy, the first in the order of the recipes' names then of the positions among equals; without a price of the kWh, none is shown.
- `read_sidebar` counts the appliances under `profitability.appliancesShown`, read from Profitability.
- The journal names an appliance by its identifier: a field of an entry that holds the identifier of another object (`applianceId` of a step) is named by that object's name at the entry, read just before it for the value before and at it for the value after (`ObjectNaming::TheObjectsItRefersToThenBeforeAndAfter`), so that a renaming later changes nothing of what an entry says. Activité says the appliance of a step as one field, "Appareil", the name without an appliance and the appliance linked taken together: a step linked to "Four ventilé" reads "Appareil : four ventilé devient Four ventilé", no longer "devient rien", and a step moved to another appliance after the first was renamed names each as it was then.

### Claude's calls, 2026-12-06, for CPT-11.6

Appareils on Prune A. Bram can reverse each. Where the screen differs from its mockup, the gaps are in the registry (`tickets/11-steps-labour-energy/gaps.md`, G-11.6-1 and after), not decided here.

- `read_appliances_page` answers two texts more, written by the core: `dayShown`, today at the venue as a field of a day holds it ("1er déc. 2026"), which "À partir du" of a new price holds as it opens; and, for each appliance, `utilisationDrawn`, where its utilisation is drawn on a bar of 100 as a number of SVG ("60", "62.5"), as the shares of a cost are drawn. The bindings are generated again.
- `MarginBar` of Prune A joins `packages/ui`: a thin bar filled in its tone (plain, good, warn, bad, signal) to where the core draws it, an SVG whose width is an attribute, since the policy of the page refuses a style; named by its label for assistive technology. Its tick of a target waits for the screen that shows one. The gallery has its view `margin-bar-tones`.
- The screen is one read of the core, read again after every write (an appliance created, renamed or changed, a name linked, a price set), once the database changed or the window takes the focus back, rather than each write's answer merged into it: its counts, its subtitle and its computation are the core's whole read. The count of the sidebar is read on every screen of Rentabilité, the entries given at once and the count once read, and again when the subtitle changes.
- "Modifier…" turns the row into a form of its name, its power and its utilisation, written as the core writes them ("6 kW", "60 %"), which it reads back; only what changed is sent, the name by `rename_appliance`, then the power and the utilisation together by `change_appliance`, the second only once the first went through, so that one refusal is said, on its field. "Annuler" or Escape closes the form, the focus back on the "…" of its row, named "Actions de" and the appliance.
- "Nouvel appareil" gives the focus to the name in the last row; "Créer cet appareil" fills the name and gives the focus to the power. The utilisation of a new appliance starts at "100 %", the catalog's, which the core takes as it takes a blank one. Once created, the form is emptied.
- "Relier à un appareil" shows only while the venue has an appliance, each entry with its power where a menu has its keys; a link the core does not do is said under the name.
- The price of the kWh is set from the inspector alone: this screen has no history of the price and no correction. A day that already has a price is refused on "À partir du" ("Le 1er déc. 2026 a déjà un prix."); without a price, the catalog's sentence stands in place of the figure, and no computation is shown.
- Every appliance carries the flame on the signal hue, the icon of an appliance's time in a step, since an appliance has no icon of its own.

### Claude's calls, 2026-12-06, for CPT-11.11

The appliances of the venue in the reading of a photo. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/11-steps-labour-energy/gaps.md`, G-11.11-1 and after), not decided here.

- The request of the reading ends with "Known appliances:" and the names of the venue's appliances in the French order, joined by " | " as the other names are; every list the venue has empty, the appliances' as the articles', is written "none". The clause of a step's appliance asks for one of those names written as it is when the sheet names it or the step clearly runs on it, else the name the sheet gives with a capital; the former list of examples (Pétrin, Batteur…) is gone. The names alone are sent, never a power nor a utilisation.
- The match is the core's (`recipe_draft.rs` of Recipes): the name read, folded as a search folds it, against the folded names of the venue; a match carries the appliance's identifier and its current name, else the name read with its capital and no identifier.
- The draft's step answers `readShown`, the line under it written by the core: "Lu « … », au batteur mélangeur de l'établissement" when the appliance is the venue's, the name with a small first letter. The screen joins no word of it.
- The kept draft sends a step's appliance by its identifier when it is the venue's or one was chosen or created, else its name, never both; `DraftStepCreation` gains `applianceId`, and an identifier the venue no longer knows is refused on its step (`UnknownAppliance`).
- The appliances of the venue are read by the screen (`list_appliances`) only once a step names one the venue does not have, and again once one is created from the draft; the menu stays on such a step after a choice, so that the choice can be changed, and "Garder" goes back to the name.
- "Créer l'appareil « nom »…" opens its popover once the menu is gone (a task later): the sheet of the draft holds the focus and takes it back as the menu leaves, which closed a popover opened in the same turn. The popover's form stops its submission, since React carries it through the portal to the form of the draft, which would create the recipe.
- The energy said in that popover is the core's, `check_appliance_energy` with the step's minutes, as on Appareils.

### Claude's calls, 2026-12-07, for CPT-14.10

The journeys of the full cost. Bram can reverse each. Where the screens differ from their mockups, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.10-1 to G-14.10-5), not decided here.

- The journey of CPT-08.3 goes on in the same test rather than in a second one: the sablé's material cost is read on its page and in the list as before, then the journey goes back to its page, adds the step of 30 minutes of work and its price on Salon de thé through "Lui donner un prix", and reads the full cost, the card and the tile. A second test would build the same recipe again.
- The figures of the sablé are computed by hand in the head of `recipe-cost.e2e.test.ts` from the settings of the set (20,00 € and 9,00 € an hour): 16,38 € the batch, 1,64 € a piece, 48,5 % at 3,50 € on Salon de thé. With a full cost complete and a rate above its target, the sablé leaves "À regarder", where its material cost alone had put it.
- The rate is changed from the day the sheet opens on, the set's today, without typing the date: the date the sheet proposes is the journey's day.
- Before a screenshot, the content of the sablé's page is scrolled back to its top, as the mockup draws it: after the sheet of the sale the page stays where its card stood, the row of the butter under the toolbar, and the check of the size of the targets counts the link of its name and the field of its note as covered. The pointer is moved off the tart's components before its screenshot, the click on its tile having left it over a line that then offers its note.
- The screenshots the evidence names are kept under the states `full-cost-journey`, `margins-journey` and `journey`; the sheet of the rate, the tart's page and the list after the change are kept too (`journey-rate-today`, `journey-rate-changed`), so that every screen the journeys cross is checked.

### Claude's calls, 2026-12-07, for CPT-14.5

The reading tools of M2 of the local MCP server. Bram can reverse each. Nothing of it shows on a screen.

- Six tools, grouped as the screens read: `read_venue` (the venue, the settings of the work with their history and the hourly cost of the workshop with its parts, the price of the kWh with its history), `read_fixed_charges`, `read_appliances` (the appliances, the names without an appliance with their steps, the price of the kWh of today), `list_channels` (by page, as every list), `read_products_of_channel` (the products of a channel with their margins, the one read that answers both) and `read_full_cost` (the full cost of a recipe and its margin on every channel in one answer, as AC2 reads it). The full cost of every recipe at once and the tiles of a channel are left to `read_full_cost` called per recipe: an assistant reads one recipe at a time, and the tiles are a screen's arrangement.
- "The figures as the core writes them beside their exact values": each tool answers what the command answers, every figure written (`3,74 €`, `40,3 %`), and beside it `exact`, each amount, rate and number of hours as an exact ratio with its `rounded` text, as every ratio a tool answers. The exact values come from the same read as the written figures: each operation has a form `*_with_exact_inner` that the command's `*_inner` calls and keeps the written part of, so the two never disagree and the interface never receives a ratio ("The web client does no exact arithmetic"). The exact types (`contract/exact.rs`) have no TypeScript.
- `labour` is optional, `included` when left out, as the application opens; the preference of the station (CPT-14.8) is not read, the call says which it wants.
- The assistant's venue and settings are composed in the server beside Purchasing and Recipes (`Writes::venue`), with the assistant as their actor, ready for the writing tools of CPT-14.11.
- A development build of `comptoir-mcp` takes `COMPTOIR_MCP_DAY`, the day its clock starts at noon of at the venue, as the journeys' shell takes `--day`, so that the contract test drives the real binary on the example data's today; a release ignores it, as it ignores `COMPTOIR_MCP_SCHEMA_CHECK_MILLISECONDS`.
- The instructions of the server name the settings of the venue, the channels and the margins among what Comptoir holds.

### Claude's calls, 2026-12-07, for CPT-14.11

The writing tools of M2 of the local MCP server. Bram can reverse each. Nothing of it shows on a screen.

- Sixteen tools, those the scope names, each the operation of the command of the same name: `change_venue`, `set_target_hourly_rate`, `set_production_hours`, `set_kwh_price`, `create_fixed_charge`, `add_fixed_charge_amount`, `create_appliance`, `change_appliance`, `link_name_to_appliance`, `create_channel`, `change_channel`, `sell_product`, `change_selling_price`, `change_product_vat_rate`, `add_packaging` and `change_packaging_quantity` (`src-tauri/src/shells/mcp/profitability_writes.rs`). The corrections of a dated value and the renames of a fixed charge and of an appliance are not in the scope and are left to a later ticket.
- `destructiveHint`: false for a tool that creates or adds (a dated value set from a day is a new value of its history, refused on a day that has one, never replacing it; an appliance created links the steps of its name, as its creation does in the window), true for one that changes an existing object, `link_name_to_appliance` among them since it changes steps.
- The packaging of a product is added (`add_packaging`) and its quantity changed (`change_packaging_quantity`); `choose_packaging` of the window is not a tool, since it takes the other packaging off (Q-209, removals are M3). Emptying a setting of a channel or the VAT rate of its own of a product is a change of a field, as `change_supplier` empties a note, not a removal.
- A write answers what the command answers, its figures written by the core without `exact`: the tool that reads them exactly (`read_venue`, `read_fixed_charges`, `read_full_cost`) is called after it, so that a write keeps one read.
- `sell_product` takes the VAT rate of its own and the packaging as optional, left out for the default of the channel and for none, where the command takes them as an empty text and an empty list.
- `ChargePeriod` and `ProductKind` of the contract derive `JsonSchema`, as `ArticleType` does, so that the input schema of a tool says their values; their TypeScript is unchanged.
- The tests of the tools of M2 share their example folder, the station's contexts and the binary on the set's today (`tests/mcp_example_support`).

### Claude's calls, 2026-12-06, for CPT-14.14

The drinks. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.14-1 to G-14.14-9), not decided here.

- A recipe yields one cup when its yield is one piece whose noun, singular, is "tasse"; a category is of cups when it holds at least one recipe and every one of its recipes yields one cup. Nothing is stored for it: the core reads it from the yields, as the ticket says ("a cup is a yield of one piece").
- `list_recipes` answers the table in `RecipeTiles::cups` (`ShownCup`), only when a category is chosen and it is of cups, none otherwise (every recipe, "À regarder", another category). Its lines are the recipes the list keeps, in the order of their cards. Each line is written from the reads of CPT-14.3 and CPT-14.4 on the channel of the list: its material cost and its full cost per unit (with "au moins" when incomplete), the working time of its steps ("aucun" without one), its price including VAT on the channel ("Sur aucun canal", "Pas vendue ici" otherwise) and its rate as its tile has it. The list and its table read the full costs and the margins once (`CostsOfTheList` in `commands/full_costs.rs`).
- What is in a cup is its ingredients and its nested recipes in their order, each "quantity de name" in lower case, the quantity as bought (loss applied) and in the unit typed; a line on demand is left out, as from the cost (CPT-14.13).
- With a category chosen, the toolbar says the count of that category ("4 recettes d'une tasse" for a category of cups, "2 recettes" otherwise) and the recipes to look at in it, and its title is the name of the category, as the mockup of the drinks draws it, for every category.
- `reference-cases.md` writes a line on demand by its cost followed by ", on demand"; the line keeps its cost and is out of the total, as the core counts it. The sales of the example data take their own VAT rate (`ExampleSale::vat_rate`, none for the channel's), the drinks at 10 % on Marché; the loader puts the milk of the tea on demand through `change_component`, as a person does.
- The drinks of the example data are drawn so that the core's figures are those of the mockup where whole minutes allow it: the chocolate at 16,24 € the kilogram and 4 minutes of induction, the matcha at 13,00 € the 100 g box and 3 minutes; the prices on Marché, which the mockup does not draw except for the tea, are examples (3,00 €, 3,80 €, 4,50 €).
- The component tests of the list answer what the core answers on the example data (`apps/web/src/testing/drinks-of-the-example.ts`), drawn from `cpt_14_14_ac2_...` in `src-tauri/tests/recipe_list_operations.rs` with `COMPTOIR_DUMP_THE_DRINKS`. The ticket names `recipe-list.component.test.ts`; the tests are in the existing file of the list, `recipes-list.component.test.ts`. The test of the tea of CPT-14.13 on SQLite reads the tea of the example data instead of creating its own.

### Claude's calls, 2026-12-06, for CPT-14.13

A component on demand, out of the cost. Bram can reverse each. Where the screen differs from its mockup, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.13-1 to G-14.13-9), not decided here.

- Any component can be on demand, an ingredient or a nested recipe: the flag is on the component (`Component::is_on_demand`), not on its article. It is a column of `recipe_component` (migration 0029, `on_demand`, 0 or 1, 0 by default), kept by the export and the import as every column, and set or cleared through `change_component` (`onDemand`) in the commands and the MCP tool, where an absent field keeps it.
- The journal names the field `onDemand`, a yes or no ("Sur demande, hors coût" in Activité); the addition of a component journals it only when it is true, as the variant and the offer.
- In `comptoir-profitability` a line on demand keeps its cost (`CostLine::is_on_demand`) and is left out of the total and of what the cost misses: a line on demand without a price leaves the cost complete. A base's line on demand is out of the base's cost per unit, hence of every recipe that uses the base. The parts of the material in the stack of the page (`parts`) leave it out too.
- The core writes "sur demande, hors coût" on the line (`onDemandShown`, none for a component counted); the row says it after what the component is, its cost on its line as the core writes it.
- The right click on a row asks the shell for a native menu of one item, "Sur demande, hors coût", checked while the component is on demand (`open_component_menu`, `ComponentMenu`, the id `component:on-demand`); the item chosen sends the change, and the page reads its costs and its channels again. `ListRow` of `packages/ui` takes a right click (`onContextMenu`).
- The in-memory `replace_component` of the tests of Recipes keeps the offer, the variant and the flag of the component it replaces, as SQLite does.
- The tests of the screen answer what the core answers for the cup of the mockup on SQLite (`apps/web/src/testing/cup-of-the-mockup.ts`), drawn from `cpt_14_13_the_tea_of_the_mockup_costs_0_66_a_cup_its_milk_on_demand_said_with_its_0_02`; the drinks of the example data are those of CPT-14.14.

### Claude's calls, 2026-12-06, for CPT-14.4

The signals on the home screen. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.4-1 to G-14.4-5), not decided here.

- The list is one read of the core, `list_recipes`, which now takes the filter (`RecipeTilesFilter`: the search, "À regarder", a category), the channel chosen and the labour of the station, and answers `RecipeTiles`: the lines of M1 (`list_shown_recipes_inner`, its search and its order unchanged), each recipe with its tile on the channel (the tiles of CPT-14.12), what the toolbar says ("10 recettes, 2 à regarder sur Salon de thé", without "sur" at a station without a channel, the count alone with none to look at), the counts of "À regarder", the channel shown (the one asked, or else the first created) with its target as the bar says it ("objectif 40 %"), and every channel for the pop-up. The web app reads the channel and the labour from the preferences of the station (CPT-14.8) and asks again when either changes.
- A recipe is to look at when it is sold under its target on the channel, sold there without a VAT rate, or incomplete; an incomplete recipe is to look at on every channel and at a station without one, and its tile says "incomplet" in amber with the foot of what its cost misses first ("Au moins : Purée de framboise, aucune offre"), even where it is not sold. A recipe sold without a VAT rate has no rate and the foot "La TVA manque", in amber. At a station without a channel each recipe in pieces says "Sur aucun canal" (`TileOnAChannel::NoChannel`); a base, its cost per kilogram or litre alone.
- The tile gains the figure alone (`amountShown`) and the unit (`perShown`, "/ pièce", "/ kg"), whether its foot is a warning, and whether it is to look at; the bar is drawn where the core draws the rate (`rateDrawn`), with the tick of the target (`targetDrawn`), on a scale of 70 (`MarginBarScale.Seventy`), as Prune A's `RecipeCard` fills its bar at 70 %; it stands where the foot would, which a tile with a bar does not have.
- `read_sidebar` takes no argument and reads the channel and the labour from the files of the station, as the Tauri command of the preferences does, so that the count of "À regarder" follows them; the web app reads the sidebar again when they change. The journeys of the shell dispatch both commands the same way.
- The preferences of the station read as never chosen (labour included, no channel) when their read fails, so that the list still shows, on the first channel.
- `packages/ui`: the `PopUpButton` look of a trigger gains a muted prefix ("Marge sur"), its space kept in the name it reads; a `RecipeCard` gains its bar (`bar`); a `SearchField` can be 232 points wide (`isWide`), as the toolbar of Recettes draws it in M2. The gallery gains `recipe-card/margins` and `menu/pop-up-prefixed`, with their references in light and dark.
- The component tests of the list answer what the core answers on the example data (`apps/web/src/testing/recipe-tiles-of-the-example.ts`), generated once from it; the tiles at a station without a channel are those the core writes on the example without its channels, set in the lines of its categories, the example in memory having none. The recipes of the mockup of M1 become tiles (`recipe-tile-builder.ts`).

### Claude's calls, 2026-12-06, for CPT-14.7

The channels on the page of a recipe. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.7-1 to G-14.7-5), not decided here.

- The section is one read of the core, `read_channels_of_recipe` with the recipe, the labour and the channels whose sale waits for its banner (`stopping_on`): every channel in the order they were created, its target as the card and the sheet say it ("Objectif 40 %", "objectif 40 %"), the margin of the recipe and its sale where it is sold, whether the venue is subject to VAT, what the toolbar says after the batch ("vendue sur 3 canaux", "vendue sur 1 canal", "coût incomplet" when the cost misses something, nothing for a recipe sold nowhere) and what the section says after its title ("prix saisis TTC, marge et taux de marque hors taxes", "prix saisis, marge et taux de marque" without VAT, "sans main d'oeuvre, prix saisis TTC" with labour left out, "marges au plus, le coût est incomplet"). A channel named in `stopping_on` reads as not sold, so the card and the count of the toolbar follow the banner without the web app counting anything.
- The sheet asks the core the margin of the sale as typed, `read_margin_of_a_sale` with the channel, the sale (`SaleCreation`, as `sell_product` takes it) and the labour, each time what is typed changes once a price is typed: it reads the price, the rate and the packaging as the writes do and refuses them on the same fields (`price`, `vatRate`, `packaging.0.quantityPerPiece`), computes the full cost on the channel and the margin as `read_margins_on_channel` does, and writes nothing. A read for an earlier change that answers after a later one is dropped; one refused keeps the lines last read.
- Saving reads that margin once more, so that a refusal lands on its field before anything is written. A channel where the recipe is not sold gets one `sell_product` with its price, its rate and its packaging. A sale changes through the commands of CPT-13.8 and CPT-13.10, each only when its field changed, in this order: `change_selling_price`, `change_product_vat_rate`, `choose_packaging`, `change_packaging_quantity`; a write refused or not answered stops the others and is said on its field or under the form.
- An emptied price of a sold card takes the recipe off as a removal waiting for its banner (CPT-25.17, Q-1105), as a row of Canaux: "Retiré de Commande : Tartelette citron meringuée." (an example), `stop_selling` sent at once, the focus back on the card when "Annuler" gives the sale back from the journal (`undo_deletion`, "A deletion written at once, undone from the journal").
- The price is prefilled as the core writes it ("5,50 €") and read by the core with or without its euro sign; the fields of a figure are written on their end (`isFigure` of `Field`). The sheet is 560 points wide (`SheetWidth.Sale`), as the mockup draws it.
- `packages/ui` gains `ChannelCard` and `ChannelGrid`, with their views in the gallery (`channel-card/sold-and-not`, `channel-card/under-and-at-most`) and their references in light and dark; `MarginBar` draws on a scale of 60 with the tick of the target (`scale`, `target`); `RowTone.Bad` colours a value of a `Line` in red; `CalendarIcon` names the event.
- The tests of the screen answer what the core answers on the example data loaded on SQLite (`apps/web/src/testing/recipe-channels-of-the-example.ts`), generated once from it; the tart of the mockups moved to `apps/web/src/testing/tart-of-the-mockup.ts`, shared with the tests of the page of a recipe.

### Claude's calls, 2026-12-06, for CPT-14.3

The cost panel on the page of a recipe. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/14-full-cost-margins/gaps.md`, G-14.3-1 and after), not decided here.

- Every word of the panel is the core's: `ShownFullCost` gains the figure alone (`amountShown`), the sentence of the batch (`batchSaid`, "… la fournée de 12 pièces, avant les coûts de chaque canal."), the label of the total ("Par pièce", "Au moins, par pièce"), the title of the callout (`atLeastSaid`), its sentence (`incompleteSaid`) and the causes (`causes`), each a label, a detail and what its button does (`CauseAction`: `give_price` with the article, `link` with the name a step holds, `type_setting` with the setting, or `none`). Each part gains its label ("Matière connue" while the material misses something). The former `missing` stays for the readers of CPT-14.12.
- The words of the material come from `material_cost` as it is, never computed again: the batch "au prix des offres retenues", or "sans" and the articles it misses, then the offers chosen and the variants asked on the recipe ("2 offres choisies sur la recette"). An article missing under an offer chosen without a price says "offre sans prix", under a variant asked without an offer "aucune offre" (G-rc5-2, G-rc5-8); one without any offer "aucune offre, donc aucun prix".
- The sentence of the callout names the cause when there is one ("Le prix du kWh manque : l'énergie de chaque recette n'est pas comptée.", likewise the hourly rate, the hours of production, the offer without a price and the variant without an offer), else counts them ("Deux choses manquent pour un coût complet."), in words up to ten.
- "Les temps" is `read_step_costs` with the labour of the station: its answer gains `times`, the total of the work and what it costs the batch (or "hors du coût"), each appliance with its energy, the unknown appliance and the rest "non compté", written by the core.
- The panel reads the full cost and the costs of the steps together, with the labour of the station, again when the labour changes, when what the core last answered of the components or of the steps changes (one text the page writes of them, so that a change of a quantity, a yield or a step asks once), and on each change of the database; a read for an earlier change that answers after a later one is dropped.
- The stack is `CostStack` of `packages/ui`, an SVG of four rectangles where the core draws them, with a gap of two points cut by a mask, since the policy of the page refuses inline styles. A `Line` gains its swatch and its line struck through. The bar of the components of CPT-07.6 AC3 and its legend are gone from the inspector: the cost of each component is on its line.
- A line of a component without a price says "manque", as the mockups of rc.5 write it (G-rc5-8).
- "Donner un prix" opens the article in Articles; "Relier" opens Appareils with the name of the step in the state of the route, which scrolls to that name and gives it the focus; "Le saisir" opens Appareils for the price of the kWh, Établissement for the hourly rate and the hours of production.
- A recipe without a working time, one just created for one, has its full cost: the duration of the work is said only when the steps have one, and a time that rounds under a minute or over 30 days shows as a minute or as 30 days, where the panel of CPT-14.12 failed on it (`full_costs_on_sqlite.rs`, `cpt_14_3_a_recipe_just_created_without_a_component_nor_a_step_has_its_panel`).
- The inspector of the page takes the focus itself (`Inspector` of `packages/ui` gains `isFocusable`), so that the keyboard scrolls it: an incomplete cost with "Les temps" is taller than the window at 800 points, and a cost may hold nothing else that takes the focus, which the rules of accessibility refuse. Its ring is drawn on `:focus`, `:focus-visible` being later than Safari 13.1.

### Claude's calls, 2026-12-06, for CPT-11.7

The costs of the steps on the page of a recipe. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/11-steps-labour-energy/gaps.md`, G-11.7-1 and after), not decided here.

- The costs of the steps are the answer of `read_step_costs` that the cost panel of CPT-14.3 already reads with the labour of the station: `useFullCost` keeps it beside the full cost and gives each step its labour, its energy, the line of its energy and its unknown appliance, and the steps' heading. The steps read nothing of their own, so the panel, the heading and the tags never disagree; before the first answer the heading counts the steps alone.
- A step sent with an appliance by its identifier asks the full cost again (a counter of the steps, `linked`), since the times the page writes of the steps do not change when only the appliance does.
- The appliance is chosen in a popover on a pop-up (`PopUpTrigger` of `packages/ui` gains its icon and its warning, drawn by the gallery's `popover-pop-up`): the venue's appliances read by `list_appliances` each time it opens, filtered in the screen by the name folded as a search folds it, then "Créer l'appareil « … »" when the name typed is none of theirs. A step with an appliance sends the choice at once with its identifier; a step without one keeps it until a duration is typed and the form is saved, since the core refuses an appliance without its time.
- A duration of the appliance left empty removes the appliance with it (`appliance: ""`), as the hint of the form says.
- The form that creates an appliance with its power, its utilisation and the core's energy of the step is one component, `profitability/appliance-creation.tsx`, shared by the reading of a photo (CPT-11.11) and the steps; its texts moved to `profitability.applianceCreation`.
- The form of a step keeps "Enregistrer" and "Annuler" under its fields; Escape in the popover closes the popover alone, Escape in the form closes the form, the focus back on its tags. A time is written with "min" at the end of its field.
- The search of the popover reads the composition from its own events, never `isComposing`, as `ProposalField` does.

### Claude's calls, 2026-12-06, for CPT-13.11

What the screen Canaux reads beside the channels. Bram can reverse each. No screen reads them yet: CPT-13.5 and CPT-13.10 draw them.

- The count of the channels comes with them: `list_channels` answers `ShownChannels` (`channels` and `countShown`, `4 canaux de vente`, `1 canal de vente`) rather than a list alone, so that the toolbar reads both at once; no screen read the list before. The sidebar counts them under Rentabilité as it counts the appliances (`channelsShown`, `4`).
- The products to sell are searched as a component is (CPT-07.23): the same judgement of the search (two characters at least once folded) and the same folding, the recipes first, then the articles resold as they are, each kind in the order of French and twenty at most, since a tea room sells its recipes first. What may be sold is the domain's rule (`ProductToSell::may_be_sold`, Q-1102) and what is sold there already is left out, both in the use case `read_full_costs_to_sell_on` of `comptoir-profitability`, which costs the products given; the app crate lists the recipes, their categories and the articles once each and keeps those whose name holds the search.
- The full cost a product would have on a channel is that of a sale without packaging (`full_costs_to_sell_on`, `FullCostToSell`): what it costs before the channel plus the flat amount of the channel, with the labour switch as an argument. Its detail says what it is made of: `son prix d'achat, sans main d'oeuvre ni atelier` for an article, `son coût complet par pièce` for a recipe, `, sans main d'oeuvre` after it when labour is left out, and ` et le forfait de 0,15 € du canal` before the comma when the channel has one. What it misses is said as a margin says it (`missing`).
- The subtitle of an article is `Revendu tel quel, 1,10 € la pièce`, its purchase price for a piece, `sans prix` without one; that of a recipe `Recette, Tartes et flans`, its category, `Recette` alone for a recipe in none, rather than its cost, which the line of the full cost already gives.
- The choices of VAT are the channel's default rate first (`5,5 %, celle du canal`, sent empty so that a product takes it again), then every other rate typed at the venue, as a default of a channel or as a rate of its own of a sale, each once, from the lowest; the rate a product has is chosen, the channel's for one without a rate of its own or not sold there. A channel without a default rate has no first choice. The rates of their own the sales hold are one read of the port of the sales (`SaleReading::vat_rates_of_their_own`, a case of `sales_contract!`), so that the choices cost four reads whatever the number of sales. A venue not subject to VAT has none, as it shows no VAT (Q-1103).
- The choices of packaging are every article of the type packaging in the order of French, each with its unit price today at the venue (`0,28 € la pièce`, for another unit `2,50 € / kg`, `sans prix` without one), then `aucun`; each article packing the product there is chosen, `aucun` when none is.
- The tests take the lemonade off Commande first: the example data set sells it there, and the mockup `Rentabilite-canal-article` draws Commande without it. The set is unchanged, since its reference cases (CPT-14.9) count that sale.

### Claude's calls, 2026-12-06, for CPT-13.10

Selling on a channel from its page. Bram can reverse each. Where the screen differs from its mockup, the gaps are in the registry (`tickets/13-channels-prices/gaps.md`, G-13.10-1 to G-13.10-6), not decided here.

- The pop-up of packaging sends one command, `choose_packaging` (`PackagingChosen`, an article or none): in one write the article chosen packs the product alone, at one per piece, or keeps its quantity when it packs it already, and none takes every packaging off; each packaging added or removed is journaled. The commands of CPT-13.8 add or remove one packaging at a time, which would have left a sale half changed between two calls.
- Each product the core lists on a channel carries the identifier of its sale (`saleId` of `ProductSoldOnChannel`): it names the row and the removal waiting for its banner, so that a product sold again after it was taken off is never hidden by the old removal.
- The VAT and the packaging of a row are the texts of their cells, as the mockup draws them, each the trigger of a menu of the choices the core answers (`list_vat_rate_choices`, `list_packaging_choices`, CPT-13.11), the one the product has checked. The choices are read when the pointer or the focus reaches the cell, and again when the menu opens. A choice the product has already sends nothing; a change the core refuses or does not answer is said under the table.
- The price of a row is edited in place, sent as typed once Return is pressed or the field is left; a refusal is said on its field, which keeps what was typed: "Écris un prix au-dessus de 0,00 €." for a price at zero, "Écris un prix en euros, comme 3,50 €." for a text the core cannot read.
- An emptied price takes the product off as a removal waiting for its banner (CPT-25.17): its row hidden at once, "Retiré de Marché : Flan vanille." (an example), the sale stopped at once, a sale the core no longer has taken for stopped. "Annuler" gives the sale back from the journal (`undo_deletion`) and puts the focus back on its price once the products are read again; the banner closed puts it on the row to sell ("A deletion written at once, undone from the journal").
- The row to sell becomes the search in place: a field without border in the row under the table (`add.search` of `Table`, `search` of `ListAddRow`, `isBare` of `ProposalField`), its proposals those of `list_products_to_sell`, dropping out of the table, which no longer clips while it searches. Escape or leaving the field empty puts the row back.
- A proposal chosen opens the popover against the row, under it or above it when the window has no room under it (`isUnderTheAnchor` of `Popover`). It sells without packaging, the packaging chosen afterwards in the row, since the mockup has none in it. Its VAT is a pop-up of the core's choices, the channel's first and chosen. A refusal of the price or of the rate is said on its field, any other in the popover.
- The answers of the tests of the screen are those of the core on the example data loaded on SQLite (`apps/web/src/testing/channel-sales-of-the-example.ts`), generated once from it, and those of CPT-13.5 for Marché.

### Claude's calls, 2026-12-06, for CPT-13.5

The screen Canaux. Bram can reverse each. Where the screen differs from its mockups, the gaps are in the registry (`tickets/13-channels-prices/gaps.md`, G-13.5-1 to G-13.5-6), not decided here.

- The products of a channel are one read of the core, `read_products_sold_on_channel` with the channel and the labour: the margins of `read_margins_on_channel` in their order, each with what its row says (the name, the icon, the subtitle, the names of its packaging joined in French, the cell of the margin and that of the rate, "au plus" before a figure that is a ceiling, and whether the row is to look at), the count said in the header, and whether the venue is subject to VAT. The margins alone carry no names, and the screen joins no word of a cost or a margin.
- The count says "aucun" for none, the number alone when nothing is to look at, "5, dont 1 sous l'objectif" when every product to look at is under its target, and "5, dont 2 à regarder" when some lack a full cost or a VAT rate.
- The subtitle of a recipe is its category, "Recette" for one in none; of an article, "Revendu tel quel"; ", coût incomplet" follows when its full cost misses something. A row is to look at when it is under its target, its cost is incomplete or its VAT rate is missing, and its rate takes the tone of its state: red under the target, green at it, amber when incomplete, plain without a target or a rate.
- The channel shown is the one chosen on the screen, else the one the station keeps (CPT-14.8), else the first. Choosing a channel tells the station. A channel created is chosen and shown at once, after the others, until the core lists it, so that its products are read and not those of the first.
- A setting is sent as typed once its field is left or Return is pressed, only when it differs from what the core holds; a refusal is said on its field, which keeps what was typed. Once changed, the channels and the products are read again.
- The row to sell is drawn as the mockups draw it and opens nothing until CPT-13.10.
- `packages/ui` gains `FigureCell`, a figure of a table in the display face in its tone, `TextCell`, a text with a muted figure after it, or muted alone, and the columns of a `FieldGrid` for a name and three settings or a name and two, each with its view in the gallery (`table-figures`, `field-grid-name-and-three`, `field-grid-name-and-two`) and its references in light and dark.

### Claude's calls, 2026-12-06, for the stepper value and the toolbar title

Two defects Bram saw on the page of a recipe, each measured before it was fixed. Bram can reverse each.

- The quantity of a line stood a pixel high in its stepper. An input centres its line in its content box, and the room of the underline of a refusal (a transparent border of 2 points under it) left that box 22 points of the 24 of the field, from its top. A single line input of `InlineField` now has as wide a transparent border on top, so its text is in the middle of its 24 points; the underline of a refusal is where it was, under the field, and a text area, which does not centre its line, is unchanged. A field aligned on the baseline of its line keeps its text on it: the box moves round the text, which makes the first line of a component a point shorter, the note no longer reaching under the name. The title of a toolbar takes back the room on top, so that it is drawn where it was.
- The name of a recipe in the toolbar lost its last letters while the toolbar had room for it. Its field reaches 2 points past the text on each side, by negative margins, so the title, as wide as what it holds, was as wide as the text alone; and the field, held to the width of its place, was 4 points narrower than the input needed, which cut the end of the name. The field of a title of a toolbar is no longer held to the width of the title (`max-width: none`): it is the title and its 4 points, so a name that fits is shown whole. A name longer than the toolbar ends with an ellipsis (`text-overflow` on its input), the title still clipping it before the chip of its category. Only the toolbar of a recipe holds an `InlineField` as its title; the titles of the inspectors are text areas that wrap, not concerned.

### The icon picker by the groups of the catalogue

Decided by Bram on 2026-12-06, at the acceptance of 0.1.0-rc.6 ("Il me semblait que sur la maquette on mettait les icônes par catégorie comme un sélecteur d'emoji ?"): the grid follows the validated mockup of the popovers. While nothing is typed, the popover of an icon, of a recipe, an article or a category ("…"), shows the whole catalogue of `@comptoir/icons` by its nine groups, each under its name pinned at the top of the grid while it is in view, with no title above the search; the icon the object has is marked, highlighted and scrolled into view. Under the grid, past a line, a bar has the icon of each group: a press scrolls the grid to it, and the group in view is pressed. The arrows move by row within a group and from one group to the next. A text typed is searched by the core, its icons in one grid without groups nor bar, as the emoji picker answers a search. The suggestions of the name stay in the row of seven of the form of a category (gaps.md, G-rc6-1).

### A text for assistive technology alone stays at the top of what holds it

Decided on 2026-12-06, at the acceptance of 0.1.0-rc.6, shown that the whole window, its sidebar included, scrolled up past a long recipe and left a blank under it. A text said to assistive technology alone (`visually-hidden`, the status of a field of proposals or of the palette) is placed out of the flow; with no ancestor placed and no place given, it stayed where the flow put it, at the foot of the page, and stretched the document under the window as long as the page. Such a text is now placed at the top left of what holds it (`top: 0; left: 0`), and the document is never taller than the window. Placing the window and the main column instead would have clipped the menus they hold. It was not the bounce of WebKit at the end of the column, as first thought.

### No ground set on a window before macOS 10.14

Decided on 2026-12-06, from the report of 0.1.0-rc.7 closing at launch on the Intel Mac on High Sierra (macOS 10.13.6): a segmentation fault in `WebPageProxy::close()`, from the `WryWebView` released while wry built the main window. Since the redesign on Prune A (0.1.0-rc.5), `tauri.conf.json` gives each window a ground (`backgroundColor`), which wry sets through the key `drawsBackground` of `WKWebViewConfiguration`; WebKit added it to the configuration in 2018 ([WebKit bug 187665](https://bugs.webkit.org/show_bug.cgi?id=187665)), after the WebKit of High Sierra, and the same failure was reported to wry for 10.13 ([wry 0.54.2](https://v2.tauri.app/release/wry/v0.54.2/)). Before 10.14, the windows are built without a ground, and the ground never follows the theme: the window is shown once its page has loaded, so its white is not seen, and the appearance cannot be chosen there anyway. No runner of CI has High Sierra: the fix is checked on the Mac, by Bram.

### The interface shipped as a classic script, not a module

Decided on 2026-12-06, from the report of 0.1.0-rc.9 staying blank on the Intel Mac on High Sierra (macOS 10.13.6, Safari 13.1.2): the check of the start (`apps/web/public/startup-check.js`) wrote that the WebKit refused to load `tauri://localhost/assets/index-….js`, the module of the application, while the classic script of the check and the stylesheet, from the same scheme and under the same policy, loaded. The WebKit of High Sierra does not load a module from the `tauri://` scheme. The build of the desktop application (`vite build`, outside the mode `journeys`) writes one classic script, run after the page is read (`defer`, as a module would be), and one stylesheet beside it: Vite would else write the styles from the script, in a `<style>` that the policy of the window refuses (`apps/web/classic-script.ts`). The check of the bundle (`pnpm check:bundle`) refuses a page that loads a module. The build of the journeys keeps its modules: it loads a second chunk and runs in a recent browser. No runner of CI has High Sierra: the fix is checked on the Mac, by Bram.

### The interface on the WebKit of Safari 11.1

Decided on 2026-12-07, from the reports of 0.1.0-rc.9 and 0.1.0-rc.10 on the Intel Mac on High Sierra (macOS 10.13.6), whose Safari is 13.1.2. The window of the application lacks `Promise.allSettled` (Safari 13), `ResizeObserver` and `String.prototype.replaceAll` (Safari 13.1), and stops on a syntax error at the first `?.` (Safari 13.1): the windows of an application there run the WebKit of the system, the one of Safari 11.1.2, whatever version of Safari is installed. This corrects "The supported Macs" and "The interface on the WebKit of Safari 13.1", which held that the Safari update gave the windows its WebKit. The target becomes `safari >= 11.1`, in the root `package.json`, and the checks hold it as they held Safari 13.1:

- The syntax is lowered by Oxc from the target, and the CSS prefixed by Lightning CSS (`-webkit-sticky`, `-webkit-text-decoration-color`).
- The gaps of a grid are written by their older names, `grid-gap`, `grid-row-gap` and `grid-column-gap`, which every browser keeps.
- What the interface and its packages call that Safari 11.1 lacks is installed where it is missing by `apps/web/polyfills.js`, which the build writes at the top of the script, after the minifier so that it keeps its form: `Array.prototype.flat` and `flatMap`, `Object.fromEntries`, `Promise.allSettled`, `String.prototype.replaceAll`, `queueMicrotask`, and the plural rules of `Intl` that i18next asks for, reduced to French (one for 0 and 1). The check of the bundle credits them (`checkForPolyfills` of es-check, and the installations on `Array.prototype` it does not credit itself).
- The check of the stylesheets takes a few lacks with their reasons (`LACKS_TAKEN` of `compat-data.ts`): the ones the build prefixes, `color-scheme` and `prefers-color-scheme` (the Mac has a dark appearance from 10.14 only), `touch-action` (no Mac has a touch screen), and `display: flow-root`, a box that is a block there.
- The TypeScript project of the interface (`tsconfig.safari.json`) keeps the `lib` of Safari 13.1: the bundle is what es-check reads against Safari 11.1.

No runner of CI has High Sierra: the fix is checked on the Mac, by Bram.

### The guide of the connector in milestone M2

Decided by Bram on 2026-12-07, after the 0.2.0-rc.1 was published. Asked whether a tool that describes the connector and all it can do was a good idea, Claude recommended it and Bram placed it: "ok maintenant faisant partie de m2". The local MCP server gains a reading tool, `guide`, by topic: where to start and in which order to fill in what a full cost needs, the rules every tool follows, and each domain (purchasing, recipes, profitability) with what its tools do and what they do not do yet. The instructions of the server say to call it first, since a client may not show the instructions to its model. Its text is held to the tools: a tool it names is a tool the server lists, and every tool the server lists is named in it (CPT-14.15).

### The choices of the tickets of M3

Decided by Bram on 2026-12-07, on the recommendations given with the tickets of M3 ("Ok pour ta reco"):

- The supplier report reads since the first day of one of the last twelve months, two months back by default (1 September on 30 November), and a change since that day is measured from the price that counted that day, or the first price after it when the offer had none then (CPT-15.6, CPT-15.8).
- The suppliers are ordered by their count of preferred offers, then their latest price, then their name; "dont N sous l'objectif" counts on the channel the station shows, as the list of recipes does; a section the core answers empty is left out; one supplier's page draws a curve only for a price that changed, as decided on 2026-12-05 (CPT-15.3, CPT-15.8, CPT-15.12).
- What a price's change did names every margin under its target after the change that the change lowered, whether it fell below it or was already under it, as `Article-hausse` draws the paris-brest; after a fall, titled "Ce que la baisse a changé", it names the margins the fall raised to their target (CPT-15.2, CPT-15.9).
- The inspector of an article with two offers or more gains "Comparer les offres", drawn with the mockup of CPT-15.13; when the offer selected is the preferred one, the comparison shows no "Retenir cette offre" (CPT-15.1).
- Moving an offer and merging two articles start with the refusals of the tickets (an article with variants, two types, an article sold or packing on a channel, the preferred offer or an offer a component is pinned on moved), loosened when a need shows; a recipe holding both articles keeps its two lines; the screens are drawn by Claude and validated by Bram before CPT-15.13 is written (CPT-15.4, CPT-15.16).
- A write undoes with no time limit, until a later write changed one of its objects, the same object rather than the same field; the writes of the system (the example data, an import) do not undo (CPT-16.1).
- An actor of Activité counts its writes, not its entries, which reverses "The count of each actor of Activité", and the segmented control "Qui" shows no count, as the mockup draws it (CPT-16.16, CPT-16.4).
- A request to validate is accepted or refused by a person in the application alone, never expires, can only be refused once its object changed since, and is checked against its operation's rules when it is asked; the write of an accepted request is the person's, the request's entry keeping the assistant and the time it asked; undoing that write leaves the request accepted (CPT-16.2, CPT-16.11).
- The request of a merge takes the inspector of the request of a deletion with the preview of the merge; a channel and an appliance are deleted from their "…" menu, as a supplier is; both are drawn and validated before their screens (CPT-16.21, CPT-16.20).
- The other operations of the connector, duplicating a recipe, moving a step, the corrections and the renames, stay in M3 ("Every operation", CPT-16.15).

### Labour counted or not, chosen in Réglages

Decided by Bram on 2026-12-07, in the acceptance of 0.2.0-rc.1: whether the costs count labour is chosen rarely, so it leaves the toolbars for Réglages, pane Général, a switch "Compter la main d'oeuvre". It changes how Q-405 is shown: the full cost is still broken down, labour still the station's choice (Q-1006), but the switch is no longer on the screens.

- Removed: the button "Main d'oeuvre" of the toolbars of the list of recipes and of a recipe, the segmented control of Canaux, and "Avec la main d'oeuvre" (⇧⌘L) of Présentation, the choice being in one place.
- Kept: what says a figure is without labour, "sans main d'oeuvre" in the subtitles and "hors du coût" on the line of labour of the breakdown.
- The switch applies at once: the shell tells the main window, which reads the preferences again and its costs with them.
- No mockup of its own: the row follows the switches of Réglages ("Vérifier automatiquement", "Lecture par IA").

### The selling price on the tile, the bar told on hover

Decided by Bram on 2026-12-07, in the acceptance of 0.2.0-rc.1 ("on voit X % mais on a que le coût pièce et pas le prix de vente"): the tile of a recipe sold on the channel shown gave its full cost per piece and its margin rate, and a bar that said nothing of what it showed, but not the price the rate comes from.

- The tile of a recipe sold says its selling price as typed on the channel, under its cost: "Vendue 6,90 € TTC", "Vendue 6,90 €" at a venue not subject to VAT. A recipe not sold there, at a station without a channel, or a base, has none.
- The bar stays. Hovering it shows, in the tooltip of the system, what it says to assistive technology, on two lines: the price, the channel, the full cost and the margin ("Vendue 6,90 € TTC sur Salon de thé, coût complet 3,74 €, marge 2,53 €"), then the rate, the target and where the rate stands ("Taux de marque 40,3 %, objectif 40 % : objectif atteint"; "sous l'objectif", "coût incomplet", "pas d'objectif sur ce canal"; without a VAT rate, "Taux de marque inconnu : la TVA manque").
- The core writes both on the tile (`soldAtShown`, `marginSaid`), as every word and figure of the tile. The target of the channel the list sent for the bar (`targetSaid` of `ChannelOfTheList`) goes, and the two texts of the bar leave the catalog.
- No mockup of M2 draws them: the gap is G-rc1-1 of the gaps of M2.

### A deletion written at once, undone from the journal

Decided by Bram on 2026-12-07, at the acceptance of 0.2.0-rc.1, after the MCP server read a price that had just been deleted on the screen: the deletion reached the core only once its banner closed, so the MCP server and any other reader saw the old value until then. Of the two ways put to him, Bram chose the first (option A). It replaces "the deletion is sent once the banner closes" of CPT-05.4, CPT-07.12, "Every deletion behind its banner" (P-16), CPT-12.9, CPT-13.10 and CPT-14.7, and brings forward the undo of a deletion from CPT-16.1.

- Every deletion of a screen is sent to the core as soon as it is asked, which writes it and journals it at once: a price, an offer, a variant, an article, a supplier, a recipe, a component, a step, a fixed charge and a sale (a product taken off a channel). What is deleted leaves its place at once, and the banner is the same: its texts, "Annuler", its close button and its focus rules. Closing the banner, the next removal, leaving the page or quitting the application sends nothing any more, and what was deleted stays deleted.
- "Annuler" asks the core to undo the deletion (`undo_deletion`, the kind and the identifier of what was deleted). The core reads the unit of the deletion from the change journal, the entries of one write that share its time, its station and its actor, and writes back every row it deleted, with the same identifiers and the values the journal kept, in one unit: an article with its variants, an offer with its prices, a recipe with its components and its steps, a fixed charge with its amounts, a sale with its packaging; a step at its place, the steps after it moving back. The restore is itself journaled, each row back as a creation by the person at the station, so the journal tells the deletion and its undo apart.
- The core refuses an undo that would break what holds since: the name taken by another (`name_taken`), something it depends on deleted (`gone`, an offer whose supplier is gone, a price whose offer is gone, a component whose article is gone), its place taken (`place_taken`, a price on a day priced since, a preferred offer of a variant that has one since, a nesting that would make a cycle, a channel that sells the product again), nothing left to undo (`nothing_to_undo`, the object back already or not deleted last), or a journal it cannot read back (`unreadable`). The screen shows the thing as the core keeps it and says why under the banner: "La suppression n'a pas été annulée. Son nom a été pris depuis." (an example).
- The undo is the deletion's: categories, channels and appliances, which no screen deletes in M2, have none. The connector has no deletion tool (Q-209): it now reads what a screen deleted as deleted from the moment it is asked, and gains no undo tool, the undo of an assistant's writes staying with the Activité page of M3 (CPT-16.1).
- A list that shows what was deleted reads itself again once the core answered the deletion or its undo, as it did once a deletion was sent; what came back takes the focus once it is drawn again, when the banner had it.

### The screens of M3 drawn for its tickets

Validated by Bram on 2026-12-07 ("Je valide"), drawn by Claude after "The choices of the tickets of M3" in `docs/design/prune-a/build/screens-m3.mjs`: "Comparer les offres" beside "Ajouter une offre" in the inspector of an article with two offers or more (`Article-comparer-bouton`, CPT-15.1); "Déplacer vers un autre article…" in the menu "…" of an offer, and its sheet, which says what the move changes before writing (`Article-offre-menu`, `Article-deplacer-offre`), which brings a preview of a move to the core (`preview_offer_move`, CPT-15.11); "Fusionner avec un autre article…" in the menu of an article, and its sheet with the article kept and what the merge changes (`Article-menu-fusion`, `Article-fusionner`, CPT-15.13); the request of a merge on Activité, on the inspector of the request of a deletion (`Activite-demande-fusion`, CPT-16.21); a channel deleted from the menu "…" of the toolbar of Canaux, behind its banner, or refused in a sheet that names its products, and an appliance from its own menu "…" (`Canal-menu-supprimer`, `Canal-supprime`, `Canal-suppression-refusee`, `Appareil-menu-supprimer`, CPT-16.22). The mockup draws the menu of an article on its row; the application keeps it in the inspector, where "Supprimer l'article…" already is (CPT-25.20).

### The total weight of the ingredients of a recipe

Decided by Bram on 2026-12-10, in the acceptance of 0.2.0-rc.1: the page of a recipe said how many components it holds, not what they weigh together.

- The heading of the components says, on its line and pushed to its end, in the small text of the count, "Poids total 1,24 kg" (an example): in grams under a kilogram, in kilograms from one, written as every quantity of the application.
- What one weighs into the bowl, not the yield: an ingredient in a mass counts its quantity, its loss not applied; one in litres or in pieces its quantity converted with the conversions its cost converts with (the weight of a litre or of a piece of the variant of its preferred offer, else of the article). A nested recipe counts its quantity when it is a mass, otherwise the weight of its own ingredients for its yield, times the quantity used. A component on demand counts in no weight, as it counts in no cost.
- A component whose weight is not known (pieces or litres without a conversion, a nested recipe whose own weight misses a component) is left out and said: "Poids total 850 g, sans 1 composant", "sans 2 composants". A recipe without a component, or whose components all miss their weight, says none.
- The core computes it with the material cost (`IngredientsWeight` of Profitability) and writes it on the cost the page reads (`ingredientsWeightShown`); the connector does not change.
- No mockup of M2 draws it: the gap is G-rc1-2 of the gaps of M2.

### The requests to validate in the core

Claude's calls, 2026-12-14, for CPT-16.2; Bram can reverse each.

- A request is checked when it is asked by running its operation in a unit that keeps nothing (`ask_request`), so that it is refused at once by exactly the rules of its operation, each context's refusal included, without a second set of rules to keep in step. It is the second stated exception, after `whether_it_undoes`, to the rule that a read never takes the write lock (engineering.md, the reads of one snapshot), at the same cost: the dry run begins `BEGIN IMMEDIATE` and waits the busy timeout while another write runs.
- A request is stale, and accepting it refused `changed_since` with nothing written and the request still waiting, when an entry recorded after the last entry the journal held at its check is about what it is about, its write still in effect. What it is about: the object of a deletion and the objects its operation changed or deleted at the check, by kind and identifier; the identifiers what it asks names (the supplier and each offer of prices, both articles of a merge and its preferred offer), whatever their kinds; an entry that names one of these objects or identifiers by a field by which a context deletes it with its owner (`OwnedBy`, such as a component added since to a recipe whose deletion is asked, or a price added since to an offer whose price is asked); and the identifiers its operation named by a field of an identifier, in an object it created or as the value after in one it changed (a recipe's category, a step's appliance, a component switched to another article), of which only the object itself counts: another recipe created since in that category, or a step put on that oven, is no change of the request. The objects the check created are left out: their identifiers are made again at the acceptance. The reference is read inside the check, so that a write between the check and the keeping of the request counts. A write and its undo net out, as for the undo of a write (`WriteToUndo::undoable`): a change undone since no longer makes the request stale, and the undo of that undo does again.
- What a request asks (`Asked`): the deletion or removal of one object by the kind the journal names it with and its identifier; the prices of offers of one supplier from one day, each an offer and its amount; a recipe written whole, kept as the JSON value its tool sends (CPT-16.12), which its operation reads; the merge of an article into another, with the offer the kept article prefers when the assistant chose one, as `MergeArticlesRequest` takes it.
- The asking is journaled as a `request` created by the assistant, with `state` `waiting`, `asks` (`deletion`, `supplier-prices`, `whole-recipe`, `merge`) and the fields of what it asks (`objectKind` and `objectId`; `supplierId`, `day` and `prices`; `recipe`; `mergedArticleId`, `keptArticleId` and `preferredOfferId`). A decision is journaled by the person as the `request` changed, `state` from `waiting` to `accepted` or `refused`, with `askedBy` and `askedAt` kept, the same before and after, which Activité says ("Demandé par Assistant exemple à 15:40."). The entry of an acceptance comes after the operation's, in its write, so that the write is told by its object.
- Only an assistant asks a request (`not_an_assistant`: a person writes at once), only a person accepts or refuses one (`not_a_person`), and a request accepted or refused already is refused `no_longer_waiting`, so that two acceptances, or an acceptance and a refusal, decide it once.
- The undo of an acceptance's write is to undo the operation and leave the request accepted, as the ticket says; `undo_write` refuses an entry of a kind no context keeps as `unreadable`, so CPT-16.11 gains it: the undo skips the request's entries of that write (its step 3 and AC6).

### The requests to validate on SQLite

Claude's calls, 2026-12-14, for CPT-16.10; Bram can reverse each.

- The row of a request names no person: only the person at the station decides a request, which the domain keeps without a name (`RequestState`), and the entry of the decision names who decided, as every entry names its actor. The ticket's scope, which said "its state with its person", says so now.
- What a request asks is kept as a word of a closed list (`asks`) and a JSON object (`asked`) the adapter reads back field by field, refusing a field missing, unknown or of another shape; what it is about as three JSON lists (`objects`, `named`, `referenced`). They are read whole with their request and never queried inside, so no column of their own; the table checks that they are JSON of the right type, the application their members.
- The requests asked at one time are ordered by a `position` the adapter gives, the next after every one kept, never by the rowid, which `VACUUM` may renumber, as the channels are.
- The table refuses, by triggers, that a request decided changes, that what a request asks changes, that a request is removed, and that one replaces another: a request accepted or refused never waits again, even removed and kept again. The import onto a station with data drops these triggers and creates them again inside its unit, as it does those of the journal: the requests and the journal are the tables kept for good, and a test holds that no migration makes a trigger on another table.
- What the acceptance reads of the journal is read on indexes from the recording number of the check on: two indexes of the journal, by object identifier and by kind, each with the recording number (migration 0033), beside those of the writes and of the writes undone (CPT-16.6, CPT-16.9), so that a large journal is never scanned at an acceptance.

### The requests to validate, their operations and their commands

Claude's calls, 2026-12-14, for CPT-16.11; Bram can reverse each.

- Each operation of a request runs through the use case of its context, inside the unit of the request: the app crate lends that unit's stores and entries to the use case as a write unit of its own (`WithinTheUnit`), so that the operation and the request are one write and no context gains a second entry point. A refusal of the operation is the typed error its command answers, written by the same function as the command's (`article_not_deleted`, `merge_refused`, `draft_refused`...).
- The prices of a supplier are refused whole on their place in the list, counted from 0 on the wire (`place`, `prices.2.amount`) and from 1 in the sentence the core writes ("Le prix 3 de la liste est refusé : son offre a déjà un prix ce jour-là."), a new member of the typed error (`price_of_the_list_refused`); the refusals of a request are members of their own (`not_an_assistant`, `not_a_person`, `unknown_request`, `no_longer_waiting`, `changed_since`), the last three with the sentence the core writes (`said`).
- The line of a request says its object as the journal named it at the asking, so that a request reads the same once its object is renamed or gone; the detail says what the core knows without running the operation again: what a deletion deletes with its object counted by kind, the articles of the prices (three named, the others counted) and their day, the components, the new articles and the steps of a recipe written whole, the article a merge keeps, then "Demandé à 15:52.", the day before the time when it is not today. What a request would change, in figures ("8 parts par fournée, vendue sur 2 canaux", "1 recette repointée"), is computed by CPT-16.17, which the ticket now asks to feed to the detail of each line of `list_requests` too (its step 3 and AC5), not to the inspector alone. The articles of the prices are said as the mockup writes them, the first with its capital and the others in lower case ("Sucre semoule, oeufs entiers liquides, poudre d'amande et 3 autres").
- The verbs: a deletion "demande de supprimer la recette", "l'article", "le fournisseur", "le canal", "l'appareil", "la charge fixe", the objects without a name of their own by what they belong to ("demande de retirer un composant de", "une étape de", "un prix de", "un montant de", "demande de supprimer une offre de", "une variante de", "demande d'arrêter de vendre" a product "sur" a channel); "propose de changer 6 prix de" a supplier, "propose de créer la recette", "propose de fusionner"; a refusal "a refusé de" with the same infinitive, the noun of a kind with a name of its own left out ("a refusé de supprimer" Pâte sucrée (copie)), as the mockup `Activite-demande-refusee` says it.
- The journal tells a change of a request by a verb the core writes (`verbShown`, `null` for any other change) and the new member `request` of `JournalSaid`. The ticket's "the journal says an asking" is read as the validated mockups show it: an asking is never a line of the day. A request waiting shows only under "À valider"; once decided, its decision's line says it, a refusal by "a refusé de" and an acceptance by its operation. The askings are left out of the journal's read itself (`ChangeEntry::is_an_asking`, an object of the kind `request` created): its pages, their marks and the day they continue, its search and its actors' chips and counts, so that every reader sees the same writes, a page holds fifty changes shown and an assistant that only asked has no chip; an acceptance is told by its operation, its detail opened by "Demandé par Assistant exemple à 15:40." and the request not counted among its other objects.
- A request is decided, never undone. The undo of an acceptance undoes its operation and leaves the request accepted. A write that holds a request alone, its asking or its refusal, is refused `not_undoable`, with a sentence the core writes: "Une demande ne s'annule pas : elle s'accepte ou se refuse." for an asking, "Un refus ne s'annule pas : la demande reste refusée." for a refusal.
- `ask_request_inner` answers the identifier of the request kept; the tools of CPT-16.3, CPT-16.12 and CPT-15.14 call it and no window does, so it has no Tauri command and no binding.
