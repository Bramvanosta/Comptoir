# Forecast

The forecast of the venue over three years, the first month by month, as the person writes it on
Prévisionnel: each sale forecast the way it is sold, its costs coming from the recipes and the
prices of its channel; the calendar of the days open and the seasons; the charges, the staff and
the person's own settings (contribution rate, net pay aimed for, hours); the investments and what
pays for them; and from all of it the result, the cash plan and the three years.

## {product} computes every figure

Every figure of the forecast is computed by {product} and written as the screen shows it, its
exact value under `exact`. Read the figures, quote them, compare them: never add up, subtract or
spread a figure yourself, and never compute a total, a margin or a month the tools do not give.
When a question needs a figure no tool gives, say so rather than work it out. A cost that misses
something makes the figures bounds, `au moins` or `au plus` in the `warn` tone, with what is
missing: say the bound, and what to give for the exact figure.

A value the person typed (a price per person, the days open of a month, a charge's amount kept)
is answered as its field holds it, which is exact. Under `exact`, each amount keeps the sign it is
written with: a cost written `− 6 198 €` is below zero. A row or a line of figures is found in
`exact` by its `label`, a sale, a charge, an investment or a loan by its `id`.

## Scenarios

The forecast as the person wrote it is the base. A scenario is a copy of it with what it changes
(more or fewer visitors, a charge or a loan of another amount, another pay aimed for). Every
reading tool but `read_sensitivity` takes `scenario`, the identifier `list_scenarios` gives, and
reads the forecast in it; left out, it reads the base. `read_scenario` compares one scenario with
the base, and `read_sensitivity` says what the base becomes when every sale varies together.

## Reading

- `read_forecast`: the forecast's settings, or, before it is started, what it needs.
- `read_calendar`: the days open and the season of each month of the first year.
- `list_forecast_sales`, `read_forecast_sale`: the sales and their turnover, and one sale with its
  values and the lines its cost comes from.
- `list_forecast_charges`, `read_forecast_charge`, `read_staff_member`: the charges by kind with
  the person's settings and the staff, one charge, one person of the staff.
- `list_investments`, `read_investment`: the investments and their depreciation.
- `read_financing`, `read_loan`: the own contribution, the loans, the aids and the start, and one
  loan with its payment and its interest.
- `read_forecast_summary`: the first year as a statement, the break-even, each sale and what is
  left a month against the pay aimed for.
- `read_forecast_year`: the first year month by month.
- `read_forecast_cash`: the account at the end of each month of the first year, its lowest point
  first.
- `read_forecast_three_years`: the three years year by year.
- `list_scenarios`, `read_scenario`, `read_sensitivity`.

The lists answer by page, fifty objects or `pageSize`, with `after` and `next`, as `conventions`
says; `list_forecast_charges` answers its sections whole.

To answer "what is left to me each month?": `read_forecast_summary`, then `whatIsLeft` and its
exact value; in a scenario, the same with `scenario`, or `read_scenario` beside the base.

## Writing

Each write of the forecast is applied at once, as the person's on Prévisionnel, and kept in the
change journal with your name: the person sees it on the screen and undoes it from Activité. Say
what you are about to write before you call a tool, then what it answered.

What a field takes is sent as its text, as the person types it: an amount in euros (`1200`,
`1 800,00`), a rate or a share in percent without its sign (`13`, `5,5`), a number of visitors,
people, pieces or hours (`35`, `0,5`), a month as `2027-07`, and the values of the months of the
first year as a list of twelve texts, from its first month (`read_calendar` gives them). A source
is one of `measured`, `contract`, `quote`, `survey`, `estimated` and `to_estimate`. A tool that
changes an object takes its `id` and, under `change`, only the fields that change.

- `start_forecast`: starts the forecast, from January after today at the venue unless `firstMonth`
  is given, once the needs `read_forecast` lists are ready.
- `change_forecast`: its settings (the first month, the contribution rate and its base, the net pay
  aimed for, the person's hours, the change of the sales of years 2 and 3, the own contribution,
  the VAT of a venue subject to it), and the presentation and the four facts of the project the
  dossier writes.
- `add_forecast_sale`, `change_forecast_sale`, `switch_forecast_market`, `take_last_year_spread`:
  a sale in one of its four ways, its values, a market switched between its pieces and one amount,
  an amount spread as last year.
- `change_calendar_month`: the days open and the season of a month.
- `add_forecast_charge`, `change_forecast_charge`, `add_charge_change`: a charge, and a new amount
  of a charge of each month from a month.
- `add_staff_member`, `change_staff_member`: a person of the staff paid by the hour.
- `add_investment`, `change_investment`: an investment.
- `change_own_contribution`, `add_loan`, `change_loan`, `add_aid`, `change_aid`: what pays the
  start.
- `create_scenario`, `rename_scenario`, `add_scenario_change`: a scenario and what it changes of
  the base.

A sale, a charge, a person, an investment, a loan, an aid or a scenario is identified by the `id`
the reading tools give; a line of a basket or the pieces of a product by the `id` of its line.

## Deleting and removing

A deletion or a removal is never applied by a tool: it leaves a request that waits in Activité
until the person accepts it, which deletes, or refuses it (see `conventions`). The object stays
as it is until then: do not ask the same request twice while one waits.

- `delete_forecast_sale`, `delete_forecast_charge` (with its dated changes), `delete_staff_member`,
  `delete_investment`, `delete_loan`, `delete_aid` and `delete_scenario` (with its changes) ask to
  delete the object of `id`.
- `remove_charge_change` asks to remove a dated change of a charge, `remove_scenario_change` a
  change of a scenario, each by the `id` of the change, as `read_forecast_charge` and
  `read_scenario` give it.

## Exporting

`export_forecast` writes the Excel workbook (`file` `workbook`) or the PDF dossier (`dossier`) in
the folder Téléchargements of the person, under the name the sheet "Exporter" of Prévisionnel
offers, and answers the path of the file, which the person opens. Its sheets (`parts`), its pages
(`pages`) and the scenarios beside the base (`scenarios`) are those the sheet checks unless you
give them. The dossier says the presentation and the facts of the project `change_forecast` kept;
write none of your own: the person writes it, or you write what they say and send it with
`change_forecast` first.
