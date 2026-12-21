# 27 Forecast

The forecast of a venue over three years, built on the costs of M1 to M3: each sale forecast the way it is sold, on the days the venue is open, its costs coming from the recipes; the charges, the staff, the investments and their financing; the contributions and what is left to pay the person, against the net pay they aim for. The income statement, the cash plan and the financing plan over three years, the scenarios, an Excel workbook for the accountant and a PDF dossier for the bank ([`../../product/catalog.md`](../../product/catalog.md), "Forecast and steering"; [`../../decisions.md`](../../decisions.md), "The forecast, redrawn from a spreadsheet").

Milestone: M4, forecast.

## Notes

The mockups were redrawn from a forecast made in a spreadsheet and validated by Bram on 2026-12-04: the page "Jalons suivants" of the Prune A canvas, milestone M4, built from [`../../design/prune-a/build/screens-m4.mjs`](../../design/prune-a/build/screens-m4.mjs). The example is fictional, in a venue without VAT. The forecast is a fifth area of the sidebar, "Prévisionnel", with Synthèse, Ventes, L'année, Charges, Investissements, Financement, Trésorerie, Sur 3 ans and Scénarios.

The tickets are written in full, one file each, on 2026-12-21 for the Rust core and the Prune A mockups, each mockup a capture of the reference taken with `docs/design/prune-a/build/shot.mjs` into `assets/27.N/`, then rewritten the same day on the findings of an independent read. Their criteria use the figures of the core's example data, a forecast of four sales on the products of the set, every figure redone by hand in the fourth part of `reference-cases.md` ([CPT-27.19](27.19-example-data-and-reference-cases-of-m4.md)). The set's venue is subject to VAT and the mockups are without it: every criterion that reads the forecast's figures first makes the venue not subject to VAT, and the VAT of a venue subject to it has its own case ([CPT-27.7](27.7-the-cash-plan-and-the-financing-plan.md)). Where a mockup draws other figures, or something no mockup draws is built, the gap is in [`gaps.md`](gaps.md).

Forecast is a bounded context of its own, `comptoir-forecast`, which reads the cost of a product on a channel and of a recipe from Profitability through a port the app crate fulfils. The workbook and the PDF engine are packages of their own, `comptoir-workbook` on `rust_xlsxwriter` and `comptoir-typeset` on Typst, which know nothing of the forecast.

The order inside the epic:

1. The example data and the reference cases of M4: [CPT-27.19](27.19-example-data-and-reference-cases-of-m4.md).
2. The core on in-memory adapters: the forecast, its settings, the sources and the notes, [CPT-27.1](27.1-the-forecast-in-the-core.md); the sales, each the way it is sold, [CPT-27.2](27.2-the-sales-each-the-way-it-is-sold.md); the calendar and the sales month by month, [CPT-27.3](27.3-the-calendar-and-the-sales-month-by-month.md); the charges and the staff, [CPT-27.4](27.4-the-charges-and-the-staff.md); the investments and their financing, [CPT-27.5](27.5-the-investments-and-their-financing.md); the result over three years, [CPT-27.6](27.6-the-result-over-three-years.md); the cash plan, the financing plan and the VAT, [CPT-27.7](27.7-the-cash-plan-and-the-financing-plan.md); the scenarios and the sensitivity, [CPT-27.8](27.8-scenarios-and-sensitivity.md); an incomplete cost, [CPT-27.9](27.9-an-incomplete-cost-in-the-forecast.md).
3. SQLite, the ports fulfilled from Profitability, the forecast of the example data and the options of its loader: [CPT-27.20](27.20-the-forecast-on-sqlite.md).
4. The operations and the commands: the forecast, its sales and its calendar, [CPT-27.21](27.21-the-forecast-its-sales-and-its-calendar-on-the-commands.md); the charges and the staff, [CPT-27.22](27.22-the-charges-and-the-staff-on-the-commands.md); the investments and the financing, [CPT-27.32](27.32-the-investments-and-the-financing-on-the-commands.md); the computed forecast, [CPT-27.23](27.23-the-computed-forecast-on-the-commands.md); the scenarios and the sensitivity, [CPT-27.24](27.24-scenarios-and-sensitivity-on-the-commands.md).
5. At any time: the logo and the colour of the venue, [CPT-27.25](27.25-the-logo-and-the-colour-of-the-venue.md), its row on Établissement drawn and validated before its second step; the PDF engine of the core, [CPT-27.26](27.26-the-pdf-engine-of-the-core.md).
6. The screens: the area and its summary, [CPT-27.10](27.10-the-area-previsionnel-and-its-summary.md); the sales, [CPT-27.11](27.11-the-screens-of-the-sales.md); the market and the gatherings, [CPT-27.27](27.27-the-market-and-the-gatherings-on-ventes.md); the year, [CPT-27.12](27.12-the-year-month-by-month.md); the charges, [CPT-27.28](27.28-the-charges-and-the-staff-on-charges.md); the investments and the financing, [CPT-27.13](27.13-the-investments-and-the-financing-screens.md); the cash plan and the three years, [CPT-27.29](27.29-the-cash-plan-and-the-three-years.md); the scenarios, [CPT-27.14](27.14-the-screen-of-the-scenarios.md).
7. The exports: the Excel workbook and the export sheet, [CPT-27.15](27.15-the-excel-workbook.md); the PDF dossier, its tab of the sheet and its first pages, [CPT-27.16](27.16-the-pdf-dossier-its-sheet-and-its-first-pages.md); its pages from the income statement to the scenarios, [CPT-27.33](27.33-the-dossier-from-the-income-statement-to-the-scenarios.md); a part that does not fit, [CPT-27.30](27.30-the-dossier-when-a-part-does-not-fit.md).
8. The assistant and the export of the data: the forecast read, [CPT-27.17](27.17-the-forecast-read-by-the-assistant.md); written, with the export of the forecast, [CPT-27.34](27.34-the-forecast-written-by-the-assistant.md); in the export of the data, [CPT-27.35](27.35-the-forecast-in-the-export-of-the-data.md).
9. The journeys: [CPT-27.31](27.31-journeys-of-the-forecast.md).
10. With milestone IA: CPT-27.18, the AI in the forecast, still titled below.

The titled list of 2026-12-04 was split by layer, as M2, M3 and M5 were: CPT-27.1 to CPT-27.9 kept the core on in-memory adapters, and gave SQLite to CPT-27.20 and the commands to CPT-27.21 to CPT-27.24 and CPT-27.32; CPT-27.10 to CPT-27.14 kept their screens, the market and the gatherings going to CPT-27.27, the charges to CPT-27.28 and the cash plan and the three years to CPT-27.29, so that each screen ticket stays one or two screens; CPT-27.15 and CPT-27.16 kept the exports, the dossier's last six pages going to CPT-27.33 and a part that does not fit to CPT-27.30; CPT-27.17 kept the reading tools, the writing tools going to CPT-27.34 and the export of the data to CPT-27.35. CPT-27.19 is new for the example data, as CPT-29.11 was in M5, CPT-27.25 for the logo and the colour the dossier needs and the venue does not hold, CPT-27.26 for the PDF engine no crate holds yet, and CPT-27.31 for the journeys. No ticket was canceled.

The points that were a choice were decided by Bram on 2026-12-21 ([`../../decisions.md`](../../decisions.md), "The choices of the tickets of M4"); each ticket says what applies to it.

CPT-27.18 stays titled until milestone IA approaches (Q-603):

- **CPT-27.18 The AI in the forecast.** Milestone IA, on what epic 24 brings and the palette of CPT-28.5. Four uses:
  - a forecast made in a spreadsheet becomes a draft, each value keeping its cell as source and what does not hold flagged;
  - "Relire" gives remarks, not corrections;
  - the export proposes the presentation text of the dossier;
  - a sentence in the palette becomes a scenario, with what it gives computed before it is created.

  Mockups `Previsionnel-ia-import`, `Previsionnel-ia-relire`, `Previsionnel-ia-texte`, `Previsionnel-ia-demander`. "Relire", "Depuis un classeur" and "Proposer un texte", which the mockups of M4 draw, are not shown before it.

Settled on 2026-12-04 ([`../../decisions.md`](../../decisions.md), "The exports of M4, every PDF made in the core, the labels of AL and the invoices of M5"): the workbook is written by the core with `rust_xlsxwriter`; the dossier is a PDF made by the Typst engine of the core. The technical sheet of M1 was printed by the webview (CPT-07.7), so the engine is built for the dossier, CPT-27.26, and the technical sheet takes it later.

Left out of M4: real sales entered or imported and compared with the forecast, importing the till's sales history, the link with a till, and real cash tracking ([`../../product/catalog.md`](../../product/catalog.md), sorted later).
