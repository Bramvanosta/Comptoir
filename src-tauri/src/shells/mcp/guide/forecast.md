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

## What the tools do not do yet

The tools read the forecast; none writes it. When the person wants a sale, a charge, an
investment, a loan or a scenario added or changed, or the forecast started, say they make it on
Prévisionnel in the application. None exports the workbook or the dossier either: the person
exports them from Prévisionnel.
