//! The nutrition values of an article per 100 g and their source (CPT-26.2): typed together or not
//! at all, none below zero, the saturates within the fat and the sugars within the carbohydrate,
//! and stamped with their day and their offer. Every figure is an example.

use comptoir_kernel::{CalendarDay, Ratio};
use comptoir_purchasing::{
    NutritionChange, NutritionValues, OfferId, SourcedValues, ValuesField, ValuesOutcome,
    ValuesSource, ValuesStamp,
};
use uuid::Uuid;

fn value(text: &str) -> Ratio {
    Ratio::parse(text).expect("a decimal number")
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day")
}

fn offer() -> OfferId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00b1).into()
}

/// Energy, fat, saturates, carbohydrate, sugars, protein and salt as typed, an empty text for a
/// value not given.
fn typed(values: [&str; 7]) -> NutritionChange {
    let [energy, fat, saturates, carbohydrate, sugars, protein, salt] =
        values.map(|text| (!text.is_empty()).then(|| value(text)));
    NutritionChange {
        energy,
        fat,
        saturates,
        carbohydrate,
        sugars,
        protein,
        salt,
    }
}

/// The values of a butter, as an example.
const BUTTER: [&str; 7] = ["745", "82", "52", "0,7", "0,7", "0,7", "0,02"];

fn outcome(values: [&str; 7]) -> ValuesOutcome {
    NutritionValues::typed(&typed(values))
        .expect_err("a refusal")
        .outcome
}

fn stamp() -> ValuesStamp {
    ValuesStamp {
        day: day("2026-12-02"),
        preferred_offer: Some(offer()),
    }
}

#[test]
fn the_seven_are_read_back_in_the_order_of_the_declaration() {
    let values = NutritionValues::typed(&typed(BUTTER))
        .expect("accepted")
        .expect("typed");

    let read: Vec<&Ratio> = ValuesField::VALUES
        .into_iter()
        .map(|field| values.value(field).expect("a value"))
        .collect();
    assert_eq!(read, BUTTER.map(value).iter().collect::<Vec<_>>());
    assert_eq!(values.value(ValuesField::Source), None);
    let keys = ValuesField::VALUES.map(ValuesField::key);
    assert_eq!(
        keys,
        [
            "energy",
            "fat",
            "saturates",
            "carbohydrate",
            "sugars",
            "protein",
            "salt"
        ]
    );
}

#[test]
fn none_given_is_no_values_and_zero_is_a_value() {
    assert_eq!(
        NutritionValues::typed(&NutritionChange::default()),
        Ok(None)
    );
    let zeros = NutritionValues::typed(&typed(["0", "0", "0", "0", "0", "0", "0"]));
    assert!(zeros.expect("accepted").is_some());
}

/// AC2: a partial set is refused `incomplete_values` naming every value missing, in the order of
/// the declaration.
#[test]
fn ac2_a_partial_set_is_refused_incomplete_values_naming_those_missing() {
    let without_salt = ["745", "82", "52", "0,7", "0,7", "0,7", ""];
    let energy_alone = ["745", "", "", "", "", "", ""];

    assert_eq!(
        outcome(without_salt),
        ValuesOutcome::IncompleteValues {
            missing: vec![ValuesField::Salt]
        }
    );
    assert_eq!(
        outcome(energy_alone),
        ValuesOutcome::IncompleteValues {
            missing: ValuesField::VALUES[1..].to_vec()
        }
    );
}

/// AC3: a value below zero, saturates above the fat or sugars above the carbohydrate are refused
/// `invalid_values` naming the field; equal is accepted.
#[test]
fn ac3_values_out_of_their_rules_are_refused_invalid_values_naming_the_field() {
    let invalid = |field| ValuesOutcome::InvalidValues { field };
    for (at, field) in ValuesField::VALUES.into_iter().enumerate() {
        let mut values = ["0"; 7];
        values[at] = "-0,01";
        assert_eq!(outcome(values), invalid(field), "{}", field.key());
    }
    assert_eq!(
        outcome(["745", "82", "82,1", "0,7", "0,7", "0,7", "0,02"]),
        invalid(ValuesField::Saturates)
    );
    assert_eq!(
        outcome(["745", "82", "52", "0,7", "0,71", "0,7", "0,02"]),
        invalid(ValuesField::Sugars)
    );
    let equal = typed(["400", "1", "1", "100", "100", "0", "0"]);
    assert!(NutritionValues::typed(&equal).expect("accepted").is_some());
}

#[test]
fn the_four_sources_have_their_keys_and_their_words_and_two_name_an_offer() {
    let sources = ValuesSource::ALL.map(|source| (source.key(), source.name()));
    assert_eq!(
        sources,
        [
            ("supplier_label", "Étiquette du fournisseur"),
            ("supplier_sheet", "Fiche technique du fournisseur"),
            ("reference_table", "Table de référence"),
            ("estimated", "Estimé"),
        ]
    );
    let of_the_supplier = ValuesSource::ALL.map(ValuesSource::is_the_suppliers);
    assert_eq!(of_the_supplier, [true, true, false, false]);
    assert_eq!(ValuesSource::of_key("label"), None);
}

/// Choice 6: values first given take the day and, for a supplier's label or sheet, the offer of
/// the stamp; a source that is none of the four is refused naming the source, values without a
/// source and a source without values `incomplete_values`.
#[test]
fn values_changed_take_the_stamp_and_need_their_source() {
    let butter = typed(BUTTER);
    let changed = |before: Option<&SourcedValues>, values, source| {
        SourcedValues::changed_by(before, values, source, &stamp())
    };

    let label = changed(None, Some(&butter), Some("supplier_label"))
        .expect("accepted")
        .expect("typed");
    let table = changed(None, Some(&butter), Some("reference_table"))
        .expect("accepted")
        .expect("typed");

    assert_eq!(
        (label.day(), label.offer(), table.offer()),
        (day("2026-12-02"), Some(offer()), None)
    );
    let outcome = |result: Result<Option<SourcedValues>, _>| {
        result.map_err(|refusal: comptoir_kernel::Refusal<ValuesOutcome>| refusal.outcome)
    };
    assert_eq!(
        outcome(changed(None, Some(&butter), Some("label"))),
        Err(ValuesOutcome::InvalidValues {
            field: ValuesField::Source
        })
    );
    assert_eq!(
        outcome(changed(None, Some(&butter), None)),
        Err(ValuesOutcome::IncompleteValues {
            missing: vec![ValuesField::Source]
        })
    );
    assert_eq!(
        outcome(changed(None, None, Some("estimated"))),
        Err(ValuesOutcome::IncompleteValues {
            missing: ValuesField::VALUES.to_vec()
        })
    );
}

/// Choice 6: values and a source as they were keep their day and their offer; new values keep
/// the source and take the stamp; the seven given empty take them away.
#[test]
fn values_as_they_were_keep_their_stamp_and_new_values_take_the_new_one() {
    let butter = typed(BUTTER);
    let before = SourcedValues::of(
        NutritionValues::typed(&butter)
            .expect("accepted")
            .expect("typed"),
        ValuesSource::SupplierSheet,
        day("2026-11-30"),
        None,
    );

    let same = SourcedValues::changed_by(Some(&before), Some(&butter), None, &stamp());
    let lighter = typed(["700", "77", "50", "0,7", "0,7", "0,7", "0,02"]);
    let new = SourcedValues::changed_by(Some(&before), Some(&lighter), None, &stamp());
    let none = SourcedValues::changed_by(
        Some(&before),
        Some(&NutritionChange::default()),
        Some("estimated"),
        &stamp(),
    );

    assert_eq!(same, Ok(Some(before.clone())));
    let new = new.expect("accepted").expect("typed");
    assert_eq!(
        (new.source(), new.day(), new.offer()),
        (
            ValuesSource::SupplierSheet,
            day("2026-12-02"),
            Some(offer())
        )
    );
    assert_eq!(none, Ok(None));
    assert_eq!(
        SourcedValues::changed_by(Some(&before), None, None, &stamp()),
        Ok(Some(before))
    );
}
