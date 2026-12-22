//! The charges and the staff of the forecast through their use cases (CPT-27.4 AC1, AC4 and AC5),
//! and the rates of VAT of a charge, journaled (CPT-27.7 AC4):
//! listed by kind, proposed from the fixed charges of the venue when the forecast starts, refused,
//! deleted and undone, on the store in memory holding the forecast of the example data, its sales,
//! its charges and its staff, the products and the fixed charges of the set in memory. Every
//! figure is an example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::forecast_id;
use comptoir_forecast::testing::{InMemoryForecast, InMemoryProducts, InMemoryVenue};
use comptoir_forecast::{
    AddChargeRequest, AssumptionSource, CHARGE_OBJECT_KIND, ChangeChargeRequest,
    ChangeStaffMemberRequest, Charge, ChargeChange, ChargeChanging, ChargeKind, ChargeKindKey,
    ChargeOutcome, ChargeRequest, ChargeWritePorts, ChargesOfTheYearsPorts, Estimate, Forecast,
    RemoveChargeChangeRequest, StaffMember, StaffMemberChange, StaffMemberRequest,
    StartForecastPorts, StartForecastRequest, UndoForecastWriteOutcome, UndoForecastWritePorts,
    UndoForecastWriteRequest, add_charge, change_charge, change_staff_member, delete_charge,
    delete_staff_member, list_charges, list_staff, read_charges_of_the_years, remove_charge_change,
    start_forecast, undo_forecast_write,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, WriteId, journaled_ratio};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, Ratio, Refusal};
use support::{
    loyer, renfort, the_charges_of_the_set, the_forecast_id, the_forecast_of_the_set,
    the_products_of_the_set, the_sales_of_the_set, the_staff_of_the_set, the_venue_of_the_set,
};
use uuid::Uuid;

/// The venue's today in these cases, 21 December 2026, at 10:00 in Paris.
const NOW: &str = "2026-12-21T09:00:00Z";
/// Paris is one hour ahead of UTC in winter.
const PARIS_IN_WINTER: i32 = 1;

type TheForecast = InMemoryWriteUnit<InMemoryForecast>;

/// The store, the unit whose journal it reads, the products and the fixed charges of the set.
struct Given {
    unit: TheForecast,
    products: InMemoryProducts,
    venue: InMemoryVenue,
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
            venue: the_venue_of_the_set(),
        }
    }

    /// The forecast of the set with its sales, its charges and its staff.
    fn the_set() -> Self {
        Self::holding(
            InMemoryForecast::holding(the_forecast_of_the_set())
                .with_sales(the_sales_of_the_set())
                .with_charges(the_charges_of_the_set())
                .with_staff(the_staff_of_the_set()),
        )
    }

    /// No forecast yet, at the venue of the set.
    fn not_started() -> Self {
        Self::holding(InMemoryForecast::default())
    }

    fn ports(&self) -> ChargeWritePorts<'_, TheForecast> {
        ChargeWritePorts { writes: &self.unit }
    }

    fn start(&self) -> Forecast {
        let station_time = FixedStationTime::at(time(NOW), PARIS_IN_WINTER);
        let ids = IdsInOrder::default();
        let ports = StartForecastPorts {
            writes: &self.unit,
            station_time: &station_time,
            ids: &ids,
            venue: &self.venue,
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

    fn charges(&self) -> Vec<Charge> {
        at_once(list_charges(&self.unit)).unwrap_or_else(|e| panic!("the charges: {e}"))
    }

    fn charge(&self, name: &str) -> Charge {
        self.charges()
            .into_iter()
            .find(|charge| charge.name().value() == name)
            .unwrap_or_else(|| panic!("the forecast has the charge {name}"))
    }

    fn staff(&self) -> Vec<StaffMember> {
        at_once(list_staff(&self.unit)).unwrap_or_else(|e| panic!("the staff: {e}"))
    }

    fn add(&self, request: AddChargeRequest) -> Result<Charge, Refusal<ChargeOutcome>> {
        at_once(add_charge(self.ports(), request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn undo(&self, write: WriteId) -> Result<(), Refusal<UndoForecastWriteOutcome>> {
        let ports = UndoForecastWritePorts { writes: &self.unit };
        let request = UndoForecastWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_forecast_write(ports, request)).unwrap_or_else(|e| panic!("the undo: {e}"))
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

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

fn total_kept(charges: &[Charge]) -> Amount {
    (charges.iter())
        .filter_map(|charge| charge.estimate())
        .fold(Amount::zero(), |total, estimate| total.plus(&estimate.kept))
}

/// A charge of each month a person adds: "Internet exemple", 30 € to 50 €, 40 € kept.
fn a_charge_to_add(estimate: Estimate) -> AddChargeRequest {
    AddChargeRequest {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e01).into(),
        name: "Internet exemple".to_string(),
        kind: ChargeKind::EachMonth {
            estimate,
            changes: Vec::new(),
        },
        source: AssumptionSource::Quote,
        note: None,
        vat_rate: None,
        actor: Actor::Person,
    }
}

// AC1: the charges and the staff of the set.

/// AC1: the charges of the set come by kind, five of each month, 1 080 € kept, each with its range,
/// its source and its note, two of each year, two in a share of sales and three of the start; a
/// charge of each month added later comes with those of each month.
#[test]
fn lists_the_charges_of_the_set_by_kind() {
    let given = Given::the_set();

    let charges = given.charges();

    let kinds: Vec<ChargeKindKey> = charges.iter().map(|c| c.kind().key()).collect();
    let mut expected = vec![ChargeKindKey::EachMonth; 5];
    expected.extend([ChargeKindKey::EachYear; 2]);
    expected.extend([ChargeKindKey::ShareOfSales; 2]);
    expected.extend([ChargeKindKey::Start; 3]);
    assert_eq!(kinds, expected);
    assert_eq!(total_kept(&charges[..5]), euros(1_080));
    let electricity = given.charge("Électricité et eau");
    assert_eq!(
        electricity.estimate(),
        Some(&Estimate {
            low: euros(120),
            kept: euros(180),
            high: euros(240),
        })
    );
    assert_eq!(electricity.source(), AssumptionSource::ToEstimate);
    assert_eq!(
        electricity.note().map(|note| note.value()),
        Some("D'après un local voisin")
    );

    given
        .add(a_charge_to_add(Estimate {
            low: euros(30),
            kept: euros(40),
            high: euros(50),
        }))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let names: Vec<String> = (given.charges().iter())
        .map(|charge| charge.name().value().to_string())
        .take(7)
        .collect();
    assert_eq!(
        names,
        [
            "Loyer",
            "Électricité et eau",
            "Assurances",
            "Comptable, caisse, banque",
            "Autres charges",
            "Internet exemple",
            "CFE",
        ]
    );
}

/// AC1: the staff of the set is "Renfort d'été", 17,50 € an hour, 65 h in July and in August,
/// 2 275,00 € in the year, read over the three years as well.
#[test]
fn lists_the_staff_of_the_set() {
    let given = Given::the_set();

    let staff = given.staff();

    let [help] = <[StaffMember; 1]>::try_from(staff).unwrap_or_else(|_| panic!("one person"));
    assert_eq!(help.name().value(), "Renfort d'été");
    assert_eq!(help.hourly_cost(), &Amount::of_cents(1_750));
    let worked: Vec<(usize, Ratio)> = (help.hours().iter().enumerate())
        .filter(|(_, hours)| !hours.is_zero())
        .map(|(at, hours)| (at, hours.clone()))
        .collect();
    assert_eq!(worked, [(6, Ratio::from(65)), (7, Ratio::from(65))]);
    assert_eq!(help.cost_of_the_year(), euros(2_275));
    let ports = ChargesOfTheYearsPorts {
        forecast: &given.unit,
        products: &given.products,
        venue: &given.venue,
    };
    let years = at_once(read_charges_of_the_years(ports))
        .unwrap_or_else(|e| panic!("the years: {e}"))
        .unwrap_or_else(|| panic!("a forecast"));
    let of_the_help = years.staff_member(renfort()).map(|help| help.year(0));
    assert_eq!(of_the_help, Some((Ratio::from(130), euros(2_275))));
    assert_eq!(years.charges.len(), 12);
}

// AC4: proposed when the forecast starts, a range refused or kept outside.

/// AC4: a forecast started at the venue of the set proposes its seven fixed charges as charges of
/// each month, 1 035 € in all, "Banque et terminal" at 100 € as on 1 January 2027, each estimated;
/// the undo of the start takes them away with the forecast.
#[test]
fn starts_proposing_the_seven_fixed_charges_of_the_venue() {
    let given = Given::not_started();

    given.start();
    let charges = given.charges();

    assert_eq!(charges.len(), 7);
    assert!((charges.iter()).all(|charge| charge.kind().key() == ChargeKindKey::EachMonth));
    assert!((charges.iter()).all(|charge| charge.source() == AssumptionSource::Estimated));
    assert!((charges.iter()).all(|charge| charge.changes().is_empty()));
    assert_eq!(total_kept(&charges), euros(1_035));
    assert_eq!(
        given.charge("Banque et terminal").estimate(),
        Some(&Estimate::exactly(euros(100)))
    );
    assert_eq!(
        given.charge("Assurance").estimate(),
        Some(&Estimate::exactly(euros(48)))
    );

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert!(given.charges().is_empty());
    assert_eq!(
        at_once(comptoir_forecast::read_forecast(&given.unit)).unwrap_or_else(|e| panic!("{e}")),
        None
    );
}

/// AC4: a low estimate above the high one is refused `invalid_range`, nothing written; an amount
/// kept outside them is kept, said outside its range.
#[test]
fn refuses_a_low_estimate_above_the_high_one_and_keeps_an_amount_outside() {
    let given = Given::the_set();
    let entries = given.entries();

    let refused = given.add(a_charge_to_add(Estimate {
        low: euros(50),
        kept: euros(40),
        high: euros(30),
    }));
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(ChargeOutcome::InvalidRange)
    );
    assert_eq!(given.entries(), entries);
    assert_eq!(given.charges().len(), 12);

    let kept = given
        .add(a_charge_to_add(Estimate {
            low: euros(30),
            kept: euros(60),
            high: euros(50),
        }))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert!(kept.is_outside_its_range());
    assert_eq!(kept.estimate().map(|e| e.kept.clone()), Some(euros(60)));
    assert!(!given.charge("Électricité et eau").is_outside_its_range());
}

// CPT-27.7 AC4: the rate of VAT of a charge.

/// CPT-27.7 AC4: a charge added without a rate of VAT carries the default 20 % and is created with
/// it in the journal; a rate of 100 % is refused and writes nothing; changed to 10 %, the journal
/// keeps `vatRate` before and after; the undo of the write brings 20 % back.
#[test]
fn a_charge_carries_its_rate_of_vat_journaled() {
    let given = Given::the_set();
    let estimate = Estimate::exactly(euros(40));

    let added = given
        .add(a_charge_to_add(estimate.clone()))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let created = given.unit.recorded();
    let created = created.last().expect("the creation");
    let rate_created = (created.entry.fields().iter()).find(|field| field.name() == "vatRate");
    let entries = given.entries();
    let refused = given.add(AddChargeRequest {
        name: "Assurance exemple".to_string(),
        vat_rate: Some(Ratio::from(100)),
        ..a_charge_to_add(estimate)
    });

    assert_eq!(added.vat_rate(), &Ratio::from(20));
    assert_eq!(
        rate_created.and_then(|field| field.after()),
        Some(&journaled_ratio(Some(&Ratio::from(20))))
    );
    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(ChargeOutcome::InvalidVatRate)
    );
    assert_eq!(given.entries(), entries);

    let changed = at_once(change_charge(
        given.ports(),
        ChangeChargeRequest {
            id: added.id(),
            change: ChargeChange {
                vat_rate: Some(Ratio::from(10)),
                ..ChargeChange::default()
            },
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the change: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let recorded = given.unit.recorded();
    let entry = &recorded.last().expect("the change").entry;
    let fields: Vec<(&str, Option<&serde_json::Value>, Option<&serde_json::Value>)> =
        (entry.fields().iter())
            .map(|field| (field.name(), field.before(), field.after()))
            .collect();

    assert_eq!(changed.charge.vat_rate(), &Ratio::from(10));
    assert_eq!(
        (entry.object_kind(), entry.action()),
        (CHARGE_OBJECT_KIND, ChangeAction::Changed)
    );
    assert_eq!(
        fields,
        [(
            "vatRate",
            Some(&journaled_ratio(Some(&Ratio::from(20)))),
            Some(&journaled_ratio(Some(&Ratio::from(10)))),
        )]
    );

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        given.charge("Internet exemple").vat_rate(),
        &Ratio::from(20)
    );
}

// AC5: deleted and undone.

/// AC5: the rent deleted with its change comes back when the write is undone, its change under its
/// identifier, after the charges of each month kept.
#[test]
fn brings_back_a_charge_deleted_with_its_changes() {
    let given = Given::the_set();
    let rent = given.charge("Loyer");

    let deleted = at_once(delete_charge(
        given.ports(),
        ChargeRequest {
            id: loyer(),
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the deletion: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(deleted, rent);
    assert!(given.charges().iter().all(|charge| charge.id() != loyer()));

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let charges = given.charges();
    assert_eq!(charges.get(4), Some(&rent));
    assert_eq!(charges.len(), 12);
    let changes: Vec<Uuid> = rent.changes().iter().map(|c| c.id.into()).collect();
    assert_eq!(changes, [forecast_id::charge_change(1)]);
}

/// AC5: the rent's change removed comes back with the undo of the write, under its identifier.
#[test]
fn brings_back_a_change_removed() {
    let given = Given::the_set();
    let rent = given.charge("Loyer");

    let removed: ChargeChanging = at_once(remove_charge_change(
        given.ports(),
        RemoveChargeChangeRequest {
            charge: loyer(),
            change: forecast_id::charge_change(1).into(),
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the removal: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert!(removed.charge.changes().is_empty());

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(given.charge("Loyer"), rent);
}

/// AC5: the staff's hours of July changed to 80 h, the undo gives back 65 h; a person deleted
/// comes back with the undo of the write.
#[test]
fn the_undo_gives_back_the_hours_of_july_and_a_person_deleted() {
    let given = Given::the_set();
    let help = given.staff().remove(0);
    let mut hours = help.hours().clone();
    hours[6] = Ratio::from(80);

    let changed = at_once(change_staff_member(
        given.ports(),
        ChangeStaffMemberRequest {
            id: renfort(),
            change: StaffMemberChange {
                hours: Some(hours),
                ..StaffMemberChange::default()
            },
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the change: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(changed.member.hours()[6], Ratio::from(80));

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.staff()[0].hours()[6], Ratio::from(65));
    assert_eq!(given.staff(), std::slice::from_ref(&help));

    at_once(delete_staff_member(
        given.ports(),
        StaffMemberRequest {
            id: renfort(),
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the deletion: {e}"))
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert!(given.staff().is_empty());
    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.staff(), [help]);
}
