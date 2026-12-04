# 27 Forecast

The forecast of a venue over three years, built on the costs of M1 to M3: each sale forecast the way it is sold, on the days the venue is open, its costs coming from the recipes; the charges, the staff, the investments and their financing; the contributions and what is left to pay the person, against the net pay they aim for. The income statement, the cash plan and the financing plan over three years, the scenarios, an Excel workbook for the accountant and a PDF dossier for the bank ([`../../product/catalog.md`](../../product/catalog.md), "Forecast and steering"; [`../../decisions.md`](../../decisions.md), "The forecast, redrawn from a spreadsheet").

Milestone: M4, forecast.

## Notes

The mockups were redrawn from a forecast made in a spreadsheet and validated by Bram on 2026-12-04: the page "Jalons suivants" of the Prune A canvas, milestone M4, built from [`../../design/prune-a/build/screens-m4.mjs`](../../design/prune-a/build/screens-m4.mjs). The example is fictional, in a venue without VAT. The forecast is a fifth area of the sidebar, "Prévisionnel", with Synthèse, Ventes, L'année, Charges, Investissements, Financement, Trésorerie, Sur 3 ans and Scénarios.

The tickets are only titled until M4 approaches (Q-603). Then they are written in full, one file each:

- **CPT-27.1 The forecast in the core.** A new context: the forecast of the venue over three years, holding its sales, its calendar, its charges and staff, its investments and financing, the contribution rate and the net pay aimed for. Every value carries its source (measured, contract, quote, survey, estimated, to estimate) and may carry a note. Stored, journaled, read and written through the commands.
- **CPT-27.2 The sales, each the way it is sold.** Four ways, chosen per sale:
  - visitors a day by season times an average basket made of products;
  - pieces per product, at the prices of the channel; a market forecast product by product or as one amount per market, switched at any time;
  - gatherings: dates, participants in winter and in summer, a price, a formula of recipes for the cost, a helper paid at each date;
  - an amount over the year, spread by month or by last year's spread.

  The costs come from the recipes; an amount's cost follows the products of its channel. A sale may carry last year's figure. Depends on CPT-27.1 and epic 14.
- **CPT-27.3 The calendar and the year month by month.** The days open each month, half days counted and a month closed, and the season that sets the visitors a day; each sale and what is left, month by month. Depends on CPT-27.2.
- **CPT-27.4 The charges and the staff.** A charge has a low and a high estimate, the amount kept, its source and a note. A charge changes its amount from a date. Its kind decides when it is paid:
  - those of the venue, each month;
  - those of each year, in their month;
  - those in a share of sales, a rate on some sales or on all;
  - those of the start: deposit, starting stock, setting up.

  Staff: a person paid by the hour (an hourly cost with its contributions, hours for each month) or a helper paid at each date of a gathering, a line of its own. Depends on CPT-27.1.
- **CPT-27.5 The investments and their financing.** Investments by category, with a range, the amount kept, a status and a depreciation period; the depreciation of each year. The needs at the start, then what pays them: the person's own contribution, each loan with its rate, duration and deferral and its schedule computed, each aid in its month. Depends on CPT-27.1.
- **CPT-27.6 The result over three years.** The income statement as an accountant reads it, the contributions at the given rate, what is left against the net pay aimed for and the target hourly rate, the break-even with and without pay, the self-financing capacity. Years 2 and 3 follow a growth on the year before and the dated charges. Depends on CPT-27.3 to CPT-27.5.
- **CPT-27.7 The cash plan and the financing plan.** The three years month by month: the start in the first month, the aid in its month, the sales, the costs, the staff, the charges paid in their month, the contributions, the loan payments and the drawings. The lowest point, the highest and each year end. With VAT, the VAT paid each month or quarter. The financing plan, year by year. Depends on CPT-27.6.
- **CPT-27.8 Scenarios and sensitivity.** A scenario is a copy of the base with what it changes. The person keeps as many as they want, each compared with the base line by line, each change removable. What the pay and the cash become if sales vary by 10 and 20 %. Depends on CPT-27.6.
- **CPT-27.9 An incomplete cost in the forecast.** A sale whose cost lacks a price (an article with no offer in one of its recipes, or among the products of its channel) does not stop the forecast: it is computed without it and says so. The costs read "au moins", the margin, the result and what is left "au plus", in the warn tone, and the break-even can only be higher. The summary names what is missing with "Donner un prix", the sale reads "Coût incomplet" in Ventes, and the export stays possible, its sheet saying what is missing and the dossier and the workbook saying it in a note. Depends on CPT-27.6. Mockups `Previsionnel-incomplet`, `Previsionnel-ventes-incomplet`, `Previsionnel-export-incomplet`.
- **CPT-27.10 The area Prévisionnel and its summary.** The fifth area of the sidebar, the first forecast with the status and the contributions, the summary of the first year. Mockups `Previsionnel-vide`, `Previsionnel-synthese`.
- **CPT-27.11 The screens of the sales.** The list of the sales, a sale of each way, a new sale. Mockups `Previsionnel-ventes`, `Previsionnel-ventes-montant`, `Previsionnel-ventes-rdv`, `Previsionnel-ventes-volumes`, `Previsionnel-ventes-volumes-montant`, `Previsionnel-vente-nouvelle`.
- **CPT-27.12 The screens of the year and the charges.** Mockups `Previsionnel-annee`, `Previsionnel-charges`, `Previsionnel-charges-personnel`.
- **CPT-27.13 The screens of the investments, the financing, the cash plan and the three years.** Mockups `Previsionnel-investissements`, `Previsionnel-financement`, `Previsionnel-tresorerie`, `Previsionnel-trois-ans`.
- **CPT-27.14 The screen of the scenarios.** The scenario picked in the toolbar of every screen, compared with the base. Mockup `Previsionnel-scenario`.
- **CPT-27.15 The Excel workbook.** For the accountant, every figure of the dossier: a summary, the assumptions with their notes, the income statement, a cash sheet for each year, the financing plan, the break-even, the depreciation and the loans. It opens ready to read: no gridlines, a tinted head and tinted totals, the values the person typed in blue, red for trouble. Mockups `Previsionnel-export` and the `Previsionnel-xl-…`.
- **CPT-27.16 The PDF dossier.** For the bank, in A4 landscape:
  - thirteen pages before any page that goes on, written in the third person, the venue's logo and colour from Établissement;
  - one sentence to retain on each page, computed by the core;
  - nothing ever runs past a page, and red only for trouble, so it reads the same in black and white.

  Mockups `Previsionnel-export-pdf` and the `Previsionnel-pdf-…`, `Previsionnel-pdf-debord` and `Previsionnel-pdf-debord-suite` for what goes on.
- **CPT-27.17 The forecast for the assistant and in the export of the data.** The tools of the local MCP server read the forecast and write its sales, charges and scenarios; the export and the import of the data carry it.
- **CPT-27.18 The AI in the forecast.** Milestone IA, on what epic 24 brings and the palette of CPT-28.5. Four uses:
  - a forecast made in a spreadsheet becomes a draft, each value keeping its cell as source and what does not hold flagged;
  - "Relire" gives remarks, not corrections;
  - the export proposes the presentation text of the dossier;
  - a sentence in the palette becomes a scenario, with what it gives computed before it is created.

  Mockups `Previsionnel-ia-import`, `Previsionnel-ia-relire`, `Previsionnel-ia-texte`, `Previsionnel-ia-demander`.

The order: the core (CPT-27.1 to CPT-27.8), the incomplete cost (CPT-27.9), the screens (CPT-27.10 to CPT-27.14), the two exports (CPT-27.15, CPT-27.16), the assistant (CPT-27.17), and the AI with milestone IA (CPT-27.18).

Settled on 2026-12-04 ([`../../decisions.md`](../../decisions.md), "The exports of M4, every PDF made in the core, the labels of AL and the invoices of M5"): the workbook is written by the core with `rust_xlsxwriter`; the dossier is a PDF made by the Typst engine of the core, the one the technical sheet brings in M1 (CPT-07.7).

Left out of M4: real sales entered or imported and compared with the forecast, importing the till's sales history, the link with a till, and real cash tracking ([`../../product/catalog.md`](../../product/catalog.md), sorted later).
