//! The calendar of the forecast through its use cases (CPT-27.3 AC1 and AC4): proposed when the
//! forecast starts, read, a month changed, refused and undone, on the store in memory holding the
//! forecast of the example data and its sales, the products of the set in memory. Every figure is
//! an example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_forecast::testing::{InMemoryForecast, InMemoryProducts, InMemoryVenue, a_forecast};
use comptoir_forecast::{
    ChangeForecastOutcome, ChangeForecastPorts, ChangeForecastRequest, ChangeMonthRequest,
    DAYS_MESSAGE, Forecast, ForecastChange, ForecastChanging, ForecastField,
    MONTH_NOT_IN_THE_YEAR_MESSAGE, Month, SaleFigures, SaleId, SalesOfTheYear, SalesOfTheYearPorts,
    Season, StartForecastPorts, StartForecastRequest, UndoForecastWritePorts,
    UndoForecastWriteRequest, change_forecast, change_month, read_forecast, read_sales_of_the_year,
    start_forecast, undo_forecast_write,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder, WriteId};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Ratio, Refusal};
use support::{
    brunch, gouters, marche, salon, the_forecast_id, the_forecast_of_the_set,
    the_products_of_the_set, the_sales_of_the_set,
};

/// The venue's today in these cases, 21 December 2026, at 10:00 in Paris.
const NOW: &str = "2026-12-21T09:00:00Z";
/// Paris is one hour ahead of UTC in winter.
const PARIS_IN_WINTER: i32 = 1;

type TheForecast = InMemoryWriteUnit<InMemoryForecast>;
type Changed = Result<ForecastChanging, Refusal<ChangeForecastOutcome>>;

fn month(year: i32, month: u32) -> Month {
    Month::of(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
}

/// The store, empty or holding the forecast of the set and its sales, the unit whose journal it
/// reads, the products of the set and the time at the venue.
struct Given {
    unit: TheForecast,
    products: InMemoryProducts,
    station_time: FixedStationTime,
}

impl Given {
    fn holding(store: InMemoryForecast) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: store.unit(recorder),
            products: the_products_of_the_set(),
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    fn the_set() -> Self {
        let store =
            InMemoryForecast::holding(the_forecast_of_the_set()).with_sales(the_sales_of_the_set());
        Self::holding(store)
    }

    fn forecast(&self) -> Forecast {
        at_once(read_forecast(&self.unit))
            .unwrap_or_else(|e| panic!("the forecast: {e}"))
            .unwrap_or_else(|| panic!("a forecast"))
    }

    fn the_year(&self) -> SalesOfTheYear {
        let ports = SalesOfTheYearPorts {
            forecast: &self.unit,
            products: &self.products,
            venue: &InMemoryVenue::default(),
        };
        at_once(read_sales_of_the_year(ports))
            .unwrap_or_else(|e| panic!("the year: {e}"))
            .unwrap_or_else(|| panic!("a forecast"))
    }

    /// The figures of a sale in August 2027.
    fn in_august(&self, sale: SaleId) -> SaleFigures {
        let year = self.the_year();
        let found = year.sale(sale).unwrap_or_else(|| panic!("the sale {sale}"));
        found.months[7].1.clone()
    }

    fn start(&self) -> Forecast {
        let venue = InMemoryVenue::default();
        let ports = StartForecastPorts {
            writes: &self.unit,
            station_time: &self.station_time,
            ids: &IdsInOrder::default(),
            venue: &venue,
        };
        let request = StartForecastRequest {
            id: the_forecast_id(),
            first_month: None,
            actor: Actor::Person,
        };
        at_once(start_forecast(ports, request))
            .unwrap_or_else(|e| panic!("the start: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn change_month(&self, of: Month, days_open: Ratio, season: Option<Season>) -> Changed {
        let ports = ChangeForecastPorts { writes: &self.unit };
        let request = ChangeMonthRequest {
            month: of,
            days_open,
            season,
            actor: Actor::Person,
        };
        at_once(change_month(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn change(&self, change: ForecastChange) -> Changed {
        let ports = ChangeForecastPorts { writes: &self.unit };
        let request = ChangeForecastRequest {
            change,
            actor: Actor::Person,
        };
        at_once(change_forecast(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn undo(&self, write: WriteId) {
        let ports = UndoForecastWritePorts { writes: &self.unit };
        let request = UndoForecastWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_forecast_write(ports, request))
            .unwrap_or_else(|e| panic!("the undo: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    }

    fn latest_write(&self) -> WriteId {
        let recorded = self.unit.recorded();
        let latest = recorded.last().expect("an entry");
        latest.entry.write().expect("the write of the latest entry")
    }

    fn entries(&self) -> usize {
        self.unit.recorded().len()
    }
}

/// The calendar of a forecast, month by month: the days open and the season.
fn calendar_of(forecast: &Forecast) -> Vec<(Ratio, Option<Season>)> {
    (forecast.days_open().iter().cloned())
        .zip(forecast.seasons().iter().copied())
        .collect()
}

/// The refusal of a change, as its outcome and its message.
fn refused(changed: Changed) -> Option<(ChangeForecastOutcome, String)> {
    changed
        .err()
        .map(|refusal| (refusal.outcome, refusal.message))
}

// AC1: the calendar read and proposed.

/// AC1: the calendar of the set opens 251 days over eleven months, January closed, winter from
/// February to April and from October to December, summer from May to September.
#[test]
fn reads_the_calendar_of_the_set() {
    let given = Given::the_set();

    let forecast = given.forecast();

    assert_eq!(forecast.days_open_in_the_year(), Ratio::from(251));
    assert_eq!(forecast.months_open(), 11);
    let (winter, summer) = (Some(Season::Winter), Some(Season::Summer));
    let expected: Vec<(Ratio, Option<Season>)> = [
        (0, None),
        (20, winter),
        (22, winter),
        (21, winter),
        (24, summer),
        (25, summer),
        (26, summer),
        (26, summer),
        (24, summer),
        (22, winter),
        (20, winter),
        (21, winter),
    ]
    .into_iter()
    .map(|(days, season)| (Ratio::from(days), season))
    .collect();
    assert_eq!(calendar_of(&forecast), expected);
}

/// AC1: a forecast started for January 2027 proposes Monday to Friday of each month, 21 days in
/// January, 20 in February, 261 in the year, January in winter and July in summer.
#[test]
fn proposes_monday_to_friday_of_each_month_winter_and_summer_when_it_starts() {
    let given = Given::holding(InMemoryForecast::default());

    let started = given.start();

    assert_eq!(started.first_month(), month(2027, 1));
    assert_eq!(started, given.forecast());
    let days: Vec<Ratio> = started.days_open().to_vec();
    let weekdays = [21, 20, 23, 22, 21, 22, 22, 22, 22, 21, 22, 23].map(Ratio::from);
    assert_eq!(days, weekdays);
    assert_eq!(started.days_open_in_the_year(), Ratio::from(261));
    assert_eq!(started.months_open(), 12);
    let seasons = started.seasons();
    assert_eq!(
        (seasons[0], seasons[6]),
        (Some(Season::Winter), Some(Season::Summer))
    );
    let summer: Vec<usize> = (0..12)
        .filter(|&at| seasons[at] == Some(Season::Summer))
        .collect();
    assert_eq!(summer, [4, 5, 6, 7, 8]);
}

// AC4: a month changed, refused and undone.

/// AC4: August changed to 0 days and no season is kept, journaled as the days open and the seasons
/// before and after: August then sells nothing of the salon nor the brunch, no date, no helper and
/// no hour, and still its 4 markets and 14 % of the goûters, 560 €. Its undo brings August back as
/// it was.
#[test]
fn closes_august_and_undoes_it() {
    let given = Given::the_set();
    let before = given.forecast();

    let changing = given
        .change_month(month(2027, 8), Ratio::zero(), None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(
        changing.changed_fields,
        [ForecastField::DaysOpen, ForecastField::Seasons]
    );
    let august = &calendar_of(&given.forecast())[7];
    assert_eq!(august, &(Ratio::zero(), None));
    assert_eq!(given.forecast().months_open(), 10);
    assert_eq!(given.forecast().days_open_in_the_year(), Ratio::from(225));
    let (salon, brunch) = (given.in_august(salon()), given.in_august(brunch()));
    assert!(salon.turnover.is_zero() && brunch.turnover.is_zero());
    assert_eq!(
        (salon.units, brunch.dates, brunch.helper.is_zero()),
        (Some(Ratio::zero()), Some(Ratio::zero()), true)
    );
    assert!(salon.hours.is_zero() && brunch.hours.is_zero());
    let markets = given.in_august(marche());
    assert_eq!(
        (markets.units, markets.turnover.euros().clone()),
        (Some(Ratio::from(4)), Ratio::from(1_396))
    );
    assert_eq!(
        given.in_august(gouters()).turnover.euros(),
        &Ratio::from(560)
    );

    given.undo(given.latest_write());

    assert_eq!(given.forecast(), before);
}

/// AC4: 22,5 days in August are kept, the season unchanged writing only the days open, and count
/// 22,5 days of visitors: 405 at the salon, 18 a day in summer, 3 219,75 €.
#[test]
fn keeps_half_a_day() {
    let given = Given::the_set();

    let changing = given
        .change_month(month(2027, 8), Ratio::of(45, 2), Some(Season::Summer))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(changing.changed_fields, [ForecastField::DaysOpen]);
    assert_eq!(given.forecast().days_open()[7], Ratio::of(45, 2));
    assert_eq!(given.entries(), 1);
    let salon = given.in_august(salon());
    assert_eq!(salon.units, Some(Ratio::from(405)));
    assert_eq!(salon.turnover.euros(), &Ratio::of(321_975, 100));
}

/// AC4: 32 days, 29 days in February 2027, −1 day and 22,3 days are refused `invalid_days`, and
/// nothing is written.
#[test]
fn refuses_days_that_are_not_whole_or_half_days_of_the_month() {
    let given = Given::the_set();
    let before = given.forecast();
    let invalid_days = Some((ChangeForecastOutcome::InvalidDays, DAYS_MESSAGE.to_string()));

    for (of, days) in [
        (month(2027, 8), Ratio::from(32)),
        (month(2027, 2), Ratio::from(29)),
        (month(2027, 8), Ratio::from(-1)),
        (month(2027, 8), Ratio::of(223, 10)),
    ] {
        let changed = given.change_month(of, days, Some(Season::Summer));
        assert_eq!(refused(changed), invalid_days);
    }

    assert_eq!(given.forecast(), before);
    assert_eq!(given.entries(), 0);
}

/// A month outside the first year is refused `month_not_in_the_year`, and nothing is written.
#[test]
fn refuses_a_month_outside_the_first_year() {
    let given = Given::the_set();

    let changed = given.change_month(month(2028, 1), Ratio::from(20), Some(Season::Winter));

    assert_eq!(
        refused(changed),
        Some((
            ChangeForecastOutcome::MonthNotInTheYear,
            MONTH_NOT_IN_THE_YEAR_MESSAGE.to_string()
        ))
    );
    assert_eq!(given.entries(), 0);
}

/// The days open follow their place from the first month: a first month changed so that a month
/// would have more days open than it has days is refused `invalid_days`.
#[test]
fn refuses_a_first_month_that_leaves_a_month_more_days_open_than_it_has() {
    let mut days = [21, 20, 23, 22, 21, 22, 22, 22, 22, 21, 22, 23].map(Ratio::from);
    days[0] = Ratio::from(31);
    let seasons = *a_forecast().build().seasons();
    let forecast = a_forecast()
        .with_id(the_forecast_id())
        .open(days, seasons)
        .build();
    let given = Given::holding(InMemoryForecast::holding(forecast.clone()));

    let changed = given.change(ForecastChange {
        first_month: Some(month(2027, 2)),
        ..ForecastChange::default()
    });

    assert_eq!(
        refused(changed),
        Some((ChangeForecastOutcome::InvalidDays, DAYS_MESSAGE.to_string()))
    );
    assert_eq!(given.forecast(), forecast);
}
