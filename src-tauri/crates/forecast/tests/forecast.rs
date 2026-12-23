//! The forecast and its settings through their use cases (CPT-27.1 AC1, AC2 and AC4, and what the
//! dossier says of the project, CPT-27.16 step 1): started,
//! read, changed and undone, on its store in memory holding the forecast of the example data,
//! written through the in-memory write unit whose journal the store reads inside a unit, with a
//! clock a test moves and the time at the venue it fixes. Every figure is an example of a
//! fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::forecast_id;
use comptoir_forecast::testing::{InMemoryForecast, InMemoryVenue};
use comptoir_forecast::{
    ALREADY_STARTED_MESSAGE, CHANGE_MESSAGE, ChangeForecastOutcome, ChangeForecastPorts,
    ChangeForecastRequest, ContributionBase, FORECAST_OBJECT_KIND, Forecast, ForecastChange,
    ForecastChanging, ForecastField, ForecastId, HOURS_MESSAGE, Month, PAY_MESSAGE,
    ProjectOfTheDossier, RATE_MESSAGE, StartForecastOutcome, StartForecastPorts,
    StartForecastRequest, UndoForecastWriteOutcome, UndoForecastWritePorts,
    UndoForecastWriteRequest, change_forecast, read_forecast, start_forecast, undo_forecast_write,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, FieldChange, RecordedEntry, UndoOutcome, WriteFailure,
    WriteId, journaled_ratio,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Ratio, Refusal};
use serde_json::json;
use uuid::Uuid;

/// The venue's today in these cases, 21 December 2026, at 10:00 in Paris.
const NOW: &str = "2026-12-21T09:00:00Z";
/// Later that morning, the time of a second write.
const LATER: &str = "2026-12-21T09:20:00Z";
/// Later still, the time of a third write.
const LATEST: &str = "2026-12-21T09:40:00Z";
/// Paris is one hour ahead of UTC in winter.
const PARIS_IN_WINTER: i32 = 1;

type TheForecast = InMemoryWriteUnit<InMemoryForecast>;
type Changed =
    Result<Result<ForecastChanging, Refusal<ChangeForecastOutcome>>, WriteFailure<InMemoryFailure>>;
type Undone = Result<Result<(), Refusal<UndoForecastWriteOutcome>>, WriteFailure<InMemoryFailure>>;

fn month(year: i32, month: u32) -> Month {
    Month::of(year, month).unwrap_or_else(|| panic!("{year}-{month} is a month"))
}

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// The same hours each month of the first year.
fn each_month(hours: i64) -> [Ratio; 12] {
    std::array::from_fn(|_| Ratio::from(hours))
}

fn the_forecast_id() -> ForecastId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0f01).into()
}

/// The forecast of the example data, its settings and its calendar as the set gives them.
fn the_forecast_of_the_set() -> Forecast {
    support::the_forecast_of_the_set()
}

/// The store, empty or holding a forecast, the unit whose journal it reads, the clock of the
/// entries and the time at the venue.
struct Given {
    unit: TheForecast,
    clock: Arc<FixedClock>,
    station_time: FixedStationTime,
}

impl Given {
    fn holding(store: InMemoryForecast) -> Self {
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let recorder = ChangeRecorder::new(
            clock.clone(),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        Self {
            unit: store.unit(recorder),
            clock,
            station_time: FixedStationTime::at(time(NOW), PARIS_IN_WINTER),
        }
    }

    fn without_a_forecast() -> Self {
        Self::holding(InMemoryForecast::default())
    }

    fn with_the_forecast_of_the_set() -> Self {
        Self::holding(InMemoryForecast::holding(the_forecast_of_the_set()))
    }

    /// The clock of the entries, and the venue, at another instant.
    fn at(&self, instant: &str) {
        self.clock.set(time(instant));
        self.station_time.set(time(instant));
    }

    fn start(&self, first_month: Option<Month>) -> Result<Forecast, Refusal<StartForecastOutcome>> {
        let venue = InMemoryVenue::default();
        let ports = StartForecastPorts {
            writes: &self.unit,
            station_time: &self.station_time,
            ids: &IdsInOrder::default(),
            venue: &venue,
        };
        let request = StartForecastRequest {
            id: the_forecast_id(),
            first_month,
            actor: Actor::Person,
        };
        at_once(start_forecast(ports, request)).unwrap_or_else(|e| panic!("the start: {e}"))
    }

    fn change(&self, change: ForecastChange) -> Changed {
        let ports = ChangeForecastPorts { writes: &self.unit };
        let request = ChangeForecastRequest {
            change,
            actor: Actor::Person,
        };
        at_once(change_forecast(ports, request))
    }

    /// The change, which the forecast accepts.
    fn changed(&self, change: ForecastChange) -> ForecastChanging {
        self.change(change)
            .unwrap_or_else(|e| panic!("the change: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The change, which the forecast refuses: its outcome and its message.
    fn refused(&self, change: ForecastChange) -> (ChangeForecastOutcome, String) {
        let refusal = self
            .change(change)
            .unwrap_or_else(|e| panic!("the change: {e}"))
            .expect_err("a refused change");
        (refusal.outcome, refusal.message)
    }

    fn undo(&self, write: WriteId) -> Undone {
        let ports = UndoForecastWritePorts { writes: &self.unit };
        let request = UndoForecastWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_forecast_write(ports, request))
    }

    /// Undoes the write, which the undo accepts.
    fn undone(&self, write: WriteId) -> WriteId {
        self.undo(write)
            .unwrap_or_else(|e| panic!("the undo: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        self.latest_write()
    }

    fn read(&self) -> Option<Forecast> {
        at_once(read_forecast(&self.unit)).unwrap_or_else(|e| panic!("the forecast: {e}"))
    }

    fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }

    fn latest(&self) -> RecordedEntry {
        self.recorded().pop().expect("an entry")
    }

    fn latest_write(&self) -> WriteId {
        self.latest()
            .entry
            .write()
            .expect("the write of the latest entry")
    }
}

fn rate(percent: i64, base: ContributionBase) -> ForecastChange {
    ForecastChange {
        contribution_rate: Some(Some(Ratio::from(percent))),
        contribution_base: Some(base),
        ..ForecastChange::default()
    }
}

// AC1: the forecast started.

/// AC1: on 21 December 2026 at the venue, a forecast started without a month starts in January
/// 2027 with no contribution rate and no pay aimed for, each said missing, one entry recording it.
#[test]
fn starts_in_january_after_today_with_the_rate_and_the_pay_said_missing() {
    let given = Given::without_a_forecast();

    let forecast = given
        .start(None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(forecast.first_month(), month(2027, 1));
    assert_eq!(forecast.contribution_rate(), None);
    assert_eq!(forecast.net_pay_aimed_for(), None);
    assert_eq!(
        forecast.missing(),
        [
            ForecastField::ContributionRate,
            ForecastField::NetPayAimedFor
        ]
    );
    assert_eq!(given.read(), Some(forecast));
    let recorded = given.recorded();
    assert_eq!(recorded.len(), 1);
    let entry = &recorded[0].entry;
    assert_eq!(
        (entry.object_kind(), entry.action(), entry.actor()),
        (FORECAST_OBJECT_KIND, ChangeAction::Created, &Actor::Person)
    );
    assert_eq!(entry.object_id(), the_forecast_id().to_string());
}

/// AC1: a second start is refused `forecast_already_started`, whatever the month given, and
/// writes nothing.
#[test]
fn refuses_a_second_start_and_writes_nothing() {
    let given = Given::without_a_forecast();
    let first = given
        .start(None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    for again in [None, Some(month(2027, 3))] {
        let refusal = given.start(again).expect_err("started already");

        assert_eq!(
            (refusal.outcome, refusal.message.as_str()),
            (
                StartForecastOutcome::ForecastAlreadyStarted,
                ALREADY_STARTED_MESSAGE
            )
        );
    }
    assert_eq!(given.read(), Some(first));
    assert_eq!(given.recorded().len(), 1);
}

/// AC1: the month proposed is January after today at the venue, not in UTC: at 23:30 on 31
/// December 2026 in Paris it is January 2027, at 00:30 on 1 January 2027 there, still 2026 in UTC,
/// January 2028; a month given is the month kept.
#[test]
fn proposes_january_after_today_at_the_venue_and_keeps_a_month_given() {
    let late_in_2026 = Given::without_a_forecast();
    late_in_2026.at("2026-12-31T22:30:00Z");
    let early_in_2027 = Given::without_a_forecast();
    early_in_2027.at("2026-12-31T23:30:00Z");
    let given_a_month = Given::without_a_forecast();

    let first_months = [
        late_in_2026.start(None),
        early_in_2027.start(None),
        given_a_month.start(Some(month(2027, 4))),
    ]
    .map(|started| started.map(|forecast| forecast.first_month()));

    assert_eq!(
        first_months,
        [Ok(month(2027, 1)), Ok(month(2028, 1)), Ok(month(2027, 4))]
    );
}

// AC2: the settings read and changed.

/// AC2: the forecast of the set reads January 2027, 13 % on the turnover, 1 800 € net a month,
/// 115 h each month, + 8 % then + 5 %, nothing missing.
#[test]
fn reads_the_settings_of_the_forecast_of_the_set() {
    let given = Given::with_the_forecast_of_the_set();

    let forecast = given.read().expect("the forecast of the set");

    assert_eq!(forecast.first_month(), month(2027, 1));
    assert_eq!(forecast.contribution_rate(), Some(&Ratio::from(13)));
    assert_eq!(forecast.contribution_base(), ContributionBase::Turnover);
    assert_eq!(forecast.net_pay_aimed_for(), Some(&euros(1_800)));
    assert_eq!(
        forecast.hours().map(|hours| hours.to_vec()),
        Some(vec![Ratio::from(115); 12])
    );
    assert_eq!(forecast.change_of_the_second_year(), &Ratio::from(8));
    assert_eq!(forecast.change_of_the_third_year(), &Ratio::from(5));
    assert!(forecast.missing().is_empty());
}

/// AC2: a rate below 0 or of 100 % and more is refused `invalid_rate`, a pay or hours below zero
/// `invalid_amount`, a change of a year below -100 % `invalid_change`, each on its setting, and
/// nothing is written; the bounds themselves are kept.
#[test]
fn refuses_a_rate_a_pay_hours_and_a_change_out_of_their_bounds_and_writes_nothing() {
    let given = Given::with_the_forecast_of_the_set();
    let mut hours_with_one_below_zero = each_month(115);
    hours_with_one_below_zero[6] = Ratio::of(-1, 2);
    let cases = [
        (
            rate(-1, ContributionBase::Turnover),
            ChangeForecastOutcome::InvalidRate,
            RATE_MESSAGE,
        ),
        (
            rate(100, ContributionBase::Result),
            ChangeForecastOutcome::InvalidRate,
            RATE_MESSAGE,
        ),
        (
            ForecastChange {
                net_pay_aimed_for: Some(Some(Amount::of_cents(-1))),
                ..ForecastChange::default()
            },
            ChangeForecastOutcome::InvalidAmount(ForecastField::NetPayAimedFor),
            PAY_MESSAGE,
        ),
        (
            ForecastChange {
                hours: Some(Some(hours_with_one_below_zero)),
                ..ForecastChange::default()
            },
            ChangeForecastOutcome::InvalidAmount(ForecastField::Hours),
            HOURS_MESSAGE,
        ),
        (
            ForecastChange {
                change_of_the_second_year: Some(Ratio::of(-10001, 100)),
                ..ForecastChange::default()
            },
            ChangeForecastOutcome::InvalidChange(ForecastField::ChangeOfTheSecondYear),
            CHANGE_MESSAGE,
        ),
        (
            ForecastChange {
                change_of_the_third_year: Some(Ratio::from(-101)),
                ..ForecastChange::default()
            },
            ChangeForecastOutcome::InvalidChange(ForecastField::ChangeOfTheThirdYear),
            CHANGE_MESSAGE,
        ),
    ];

    for (change, outcome, message) in cases {
        assert_eq!(given.refused(change), (outcome, message.to_string()));
    }
    assert_eq!(given.read(), Some(the_forecast_of_the_set()));
    assert!(given.recorded().is_empty());

    let at_the_bounds = given.changed(ForecastChange {
        contribution_rate: Some(Some(Ratio::of(9999, 100))),
        net_pay_aimed_for: Some(Some(Amount::zero())),
        hours: Some(Some(each_month(0))),
        change_of_the_second_year: Some(Ratio::from(-100)),
        change_of_the_third_year: Some(Ratio::zero()),
        ..ForecastChange::default()
    });
    assert_eq!(at_the_bounds.changed_fields.len(), 5);
}

/// AC2: the first month changed to March 2027 is kept, its entry holding the month before and
/// after.
#[test]
fn keeps_the_first_month_changed_to_march() {
    let given = Given::with_the_forecast_of_the_set();

    let changing = given.changed(ForecastChange {
        first_month: Some(month(2027, 3)),
        ..ForecastChange::default()
    });

    assert_eq!(changing.changed_fields, [ForecastField::FirstMonth]);
    assert_eq!(given.read().map(|f| f.first_month()), Some(month(2027, 3)));
    assert_eq!(
        given.latest().entry.fields(),
        [FieldChange::changed(
            "firstMonth",
            json!("2027-01"),
            json!("2027-03")
        )]
    );
}

// AC4: the undo of a write of the forecast.

/// AC4: the rate changed from 13 % on the turnover to 22 % on the result, undone, gives back 13 %
/// on the turnover, the undo journaled as the undo of that write with the values before and after.
#[test]
fn undoes_the_rate_changed_to_22_percent_on_the_result() {
    let given = Given::with_the_forecast_of_the_set();
    given.changed(rate(22, ContributionBase::Result));
    let write = given.latest_write();
    given.at(LATER);

    given.undone(write);

    assert_eq!(given.read(), Some(the_forecast_of_the_set()));
    let undo = given.latest().entry;
    assert_eq!(undo.undoes(), Some(write));
    assert_eq!(undo.actor(), &Actor::Person);
    assert_eq!(undo.happened_at(), time(LATER));
    assert_eq!(
        undo.fields(),
        [
            FieldChange::changed(
                "contributionRate",
                journaled_ratio(Some(&Ratio::from(22))),
                journaled_ratio(Some(&Ratio::from(13)))
            ),
            FieldChange::changed("contributionBase", json!("result"), json!("turnover")),
        ]
    );
}

/// AC4: a later write that changed the rate again refuses the undo `changed_since`, naming that
/// write, and nothing is written; once it is undone, the first undoes.
#[test]
fn refuses_the_undo_once_a_later_write_changed_the_rate_naming_it() {
    let given = Given::with_the_forecast_of_the_set();
    given.changed(rate(22, ContributionBase::Result));
    let first = given.latest_write();
    given.at(LATER);
    given.changed(rate(25, ContributionBase::Result));
    let later = given.latest_write();
    given.at(LATEST);
    let before = given.recorded().len();

    let refusal = given
        .undo(first)
        .unwrap_or_else(|e| panic!("the undo: {e}"))
        .expect_err("changed since");

    let UndoForecastWriteOutcome::Undo(UndoOutcome::ChangedSince(change)) = refusal.outcome else {
        panic!("{:?}", refusal.outcome);
    };
    assert_eq!(change.write, later);
    assert_eq!(
        (change.object_kind.as_str(), change.object_id.clone()),
        (FORECAST_OBJECT_KIND, forecast_id::FORECAST.to_string())
    );
    assert_eq!(change.happened_at, time(LATER));
    assert_eq!(given.recorded().len(), before);
    assert_eq!(
        given.read().and_then(|f| f.contribution_rate().cloned()),
        Some(Ratio::from(25))
    );

    given.undone(later);
    given.undone(first);
    assert_eq!(given.read(), Some(the_forecast_of_the_set()));
}

/// The start undone removes the forecast, and the undo of that undo brings it back under its
/// identifier with the settings it had.
#[test]
fn undoes_the_start_and_brings_it_back_with_the_undo_of_the_undo() {
    let given = Given::without_a_forecast();
    let started = given
        .start(None)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let start = given.latest_write();
    given.at(LATER);

    let undo = given.undone(start);
    let removed = given.read();
    let removal = given.latest().entry;
    given.at(LATEST);
    given.undone(undo);

    assert_eq!(removed, None);
    assert_eq!(removal.action(), ChangeAction::Deleted);
    assert_eq!(given.read(), Some(started));
    assert_eq!(given.latest().entry.action(), ChangeAction::Created);
}

// CPT-27.16: what the dossier says of the project, kept with the forecast.

/// The presentation and the four facts of the project of these cases, fictional, as typed: with
/// spaces at either end, the presentation on two lines.
fn the_project_typed() -> ForecastChange {
    ForecastChange {
        presentation: Some(Some(
            "  Un salon de th\u{E9} de quartier, exemple.\nUn march\u{E9} le samedi.\n".to_string(),
        )),
        activity: Some(Some(" salon de th\u{E9} et p\u{E2}tisserie ".to_string())),
        place: Some(Some(
            "un local de 40 m\u{B2} en centre-ville, exemple".to_string(),
        )),
        opening: Some(Some("f\u{E9}vrier 2027".to_string())),
        status: Some(Some(
            "entreprise individuelle, micro-entreprise".to_string(),
        )),
        ..ForecastChange::default()
    }
}

/// CPT-27.16 step 1: the presentation and the four facts typed are kept without the spaces at
/// either end, the lines of the presentation kept, and one entry records each before and after,
/// none before.
#[test]
fn keeps_the_presentation_and_the_four_facts_of_the_project_journaled() {
    let given = Given::with_the_forecast_of_the_set();
    assert_eq!(
        given.read().map(|forecast| forecast.project().clone()),
        Some(ProjectOfTheDossier::default())
    );

    let changing = given.changed(the_project_typed());

    assert_eq!(
        changing.changed_fields,
        [
            ForecastField::Presentation,
            ForecastField::Activity,
            ForecastField::Place,
            ForecastField::Opening,
            ForecastField::Status
        ]
    );
    let kept = ProjectOfTheDossier {
        presentation: Some(
            "Un salon de th\u{E9} de quartier, exemple.\nUn march\u{E9} le samedi.".to_string(),
        ),
        activity: Some("salon de th\u{E9} et p\u{E2}tisserie".to_string()),
        place: Some("un local de 40 m\u{B2} en centre-ville, exemple".to_string()),
        opening: Some("f\u{E9}vrier 2027".to_string()),
        status: Some("entreprise individuelle, micro-entreprise".to_string()),
    };
    assert_eq!(given.read().map(|f| f.project().clone()), Some(kept));
    assert_eq!(
        given.latest().entry.fields(),
        [
            FieldChange::changed(
                "presentation",
                json!(null),
                json!("Un salon de th\u{E9} de quartier, exemple.\nUn march\u{E9} le samedi.")
            ),
            FieldChange::changed(
                "activity",
                json!(null),
                json!("salon de th\u{E9} et p\u{E2}tisserie")
            ),
            FieldChange::changed(
                "place",
                json!(null),
                json!("un local de 40 m\u{B2} en centre-ville, exemple")
            ),
            FieldChange::changed("opening", json!(null), json!("f\u{E9}vrier 2027")),
            FieldChange::changed(
                "status",
                json!(null),
                json!("entreprise individuelle, micro-entreprise")
            ),
        ]
    );
}

/// CPT-27.16 step 1: a fact given empty or blank is taken away, and the same text with other
/// spaces at either end changes nothing and records nothing.
#[test]
fn takes_away_a_fact_given_blank_and_records_nothing_for_the_same_text() {
    let given = Given::with_the_forecast_of_the_set();
    given.changed(the_project_typed());
    let entries = given.recorded().len();

    let same = given.changed(ForecastChange {
        opening: Some(Some("  f\u{E9}vrier 2027 ".to_string())),
        ..ForecastChange::default()
    });
    assert_eq!(same.changed_fields, []);
    assert_eq!(given.recorded().len(), entries);

    let blank = given.changed(ForecastChange {
        opening: Some(Some(" \n ".to_string())),
        status: Some(None),
        ..ForecastChange::default()
    });

    assert_eq!(
        blank.changed_fields,
        [ForecastField::Opening, ForecastField::Status]
    );
    let project = given
        .read()
        .map(|f| f.project().clone())
        .unwrap_or_default();
    assert_eq!((project.opening, project.status), (None, None));
    assert_eq!(
        given.latest().entry.fields(),
        [
            FieldChange::changed("opening", json!("f\u{E9}vrier 2027"), json!(null)),
            FieldChange::changed(
                "status",
                json!("entreprise individuelle, micro-entreprise"),
                json!(null)
            ),
        ]
    );
}

/// CPT-27.16 step 1: the project typed, undone, gives back the forecast without it, and the undo
/// of a fact taken away gives it back.
#[test]
fn undoes_the_project_typed_and_a_fact_taken_away() {
    let given = Given::with_the_forecast_of_the_set();
    given.changed(the_project_typed());
    let typed = given.latest_write();
    let with_the_project = given.read();
    given.at(LATER);
    given.changed(ForecastChange {
        place: Some(None),
        ..ForecastChange::default()
    });
    let taken_away = given.latest_write();
    given.at(LATEST);

    given.undone(taken_away);
    assert_eq!(given.read(), with_the_project);
    given.undone(typed);

    assert_eq!(given.read(), Some(the_forecast_of_the_set()));
}
