# 27 Forecast

The forecast built on the costs of M1 to M3: the volumes a person expects to sell, per product, channel and month, priced at the selling prices of the channels and costed with the costs the application computes. What is left after the fixed charges is what pays the person, read against the target hourly rate over the production hours. A typical month, the year month by month, the cash plan, the scenarios and the Excel export ([`../../product/catalog.md`](../../product/catalog.md), "Forecast and steering").

Milestone: M4, forecast.

## Notes

The screens are mocked up on the Prune A canvas, page "Jalons suivants", milestone M4, built from [`../../design/prune-a/build/screens-m4.mjs`](../../design/prune-a/build/screens-m4.mjs); Bram validates them before the tickets are written (Q-603). The forecast is a fifth area of the sidebar, "Prévisionnel", with Mois type, Volumes, L'année, Trésorerie and Scénarios.

The tickets, only titled until then:

- **CPT-27.1 The forecast in the core.** A new context: a forecast holds the volumes per product, channel and typical month, the months of the year as a share of the typical month, the starting cash, the investments and the drawings. Stored, journaled, read and written through the commands.
- **CPT-27.2 The typical month and the break-even.** Computed by the core from the volumes: turnover, variable costs (material, packaging, energy, flat amounts of the channels), the margin on variable costs, the fixed charges, what is left to pay the person, the hours of work needed against the production hours, and the break-even. Depends on CPT-27.1 and epic 14.
- **CPT-27.3 An incomplete cost in the forecast.** A product whose cost is incomplete gives a range, "au moins" and "au plus", names what is missing and leaves the break-even waiting; "Donner un prix" from there. Mockup `Previsionnel-incomplet`.
- **CPT-27.4 The year month by month.** Each month a share of the typical month, by season, a month closed or a channel absent shown as such. Depends on CPT-27.2.
- **CPT-27.5 The cash plan.** The account at the start and the end of each month, with the investments and the drawings; the months that go below zero said on top. Depends on CPT-27.4.
- **CPT-27.6 Scenarios.** A scenario is a copy of the base with what it changes (a price from a date, a selling price, a volume); compared with the base, line by line, and each change removable. Depends on CPT-27.2.
- **CPT-27.7 The screens of the typical month and the volumes.** The area Prévisionnel and its first forecast; the typical month with the break-even; the volumes per product and channel, with what a product brings and what to produce. Mockups `Previsionnel-vide`, `Previsionnel`, `Previsionnel-volumes`.
- **CPT-27.8 The screens of the year and the cash plan.** Mockups `Previsionnel-annee`, `Previsionnel-tresorerie`.
- **CPT-27.9 The screens of the scenarios.** The scenario picked in the toolbar of every screen, a new scenario, a scenario compared with the base. Mockups `Previsionnel-scenario`, `Previsionnel-scenario-nouveau`.
- **CPT-27.10 The export of the forecast.** An Excel workbook, one sheet per part, for the accountant or the bank. Mockup `Previsionnel-export`.
- **CPT-27.11 The forecast for the assistant and in the export of the data.** The tools of the local MCP server read the forecast and write its volumes and scenarios; the export and the import of the data carry it.

The order: the core (CPT-27.1, CPT-27.2, CPT-27.3), then the year, the cash plan and the scenarios (CPT-27.4 to CPT-27.6), their screens (CPT-27.7 to CPT-27.9), the Excel export (CPT-27.10), and the assistant last (CPT-27.11).

To settle before the tickets are written:

- **The library of the Excel workbook.** Chosen and checked when CPT-27.10 is written.
- **The VAT.** The mockups count in euros excluding VAT; the cash plan may need the VAT paid and collected.

Left out of M4: real sales entered or imported and compared with the forecast, the link with a till, and real cash tracking ([`../../product/catalog.md`](../../product/catalog.md), sorted later).
