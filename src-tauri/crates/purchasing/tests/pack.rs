//! The cases of the TypeScript that judge a pack (removed in CPT-06.20), each kept but the name
//! that is not a well formed text (a lone surrogate), which a Rust string cannot hold.

use comptoir_kernel::{BigInt, Quantity, Ratio, Refusal, Unit};
use comptoir_purchasing::{Pack, PackDefinitionOutcome, PackDescription};

fn one_kilogram() -> Quantity {
    Quantity::of(1, Unit::Kilogram)
}

fn define(size: Quantity, name: Option<&str>) -> Result<Pack, Refusal<PackDefinitionOutcome>> {
    Pack::define(PackDescription {
        size,
        name: name.map(str::to_string),
    })
}

fn pack_of(size: Quantity, name: Option<&str>) -> Pack {
    define(size, name).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

fn refused_name(message: &str) -> Result<Pack, Refusal<PackDefinitionOutcome>> {
    Err(Refusal {
        outcome: PackDefinitionOutcome::InvalidPackName,
        message: message.to_string(),
    })
}

#[test]
fn keeps_its_size_and_its_name_trimmed_and_on_one_line() {
    let pack = pack_of(one_kilogram(), Some("  grande   plaque "));

    assert_eq!(pack.size(), &one_kilogram());
    assert_eq!(pack.name(), Some("grande plaque"));
}

#[test]
fn has_no_name_when_it_is_given_no_name_or_spaces_alone() {
    for name in [None, Some("   ")] {
        assert_eq!(pack_of(one_kilogram(), name).name(), None, "{name:?}");
    }
}

#[test]
fn has_a_size_in_any_unit_pieces_too() {
    for unit in Unit::ALL {
        assert_eq!(pack_of(Quantity::of(12, unit), None).size().unit(), unit);
    }
}

#[test]
fn is_refused_with_a_size_of_zero_or_below_zero() {
    for size in [
        Quantity::of(0, Unit::Kilogram),
        Quantity::of(-1, Unit::Piece),
    ] {
        assert_eq!(
            define(size.clone(), None),
            Err(Refusal {
                outcome: PackDefinitionOutcome::InvalidPackSize,
                message: "the pack size of an offer is a quantity above zero, such as 1 kg"
                    .to_string(),
            }),
            "{size:?}"
        );
    }
}

#[test]
fn has_a_name_of_60_characters_at_most_counted_once_trimmed() {
    assert_eq!(
        pack_of(one_kilogram(), Some(&format!(" {} ", "a".repeat(60))))
            .name()
            .map(str::len),
        Some(60)
    );
    assert_eq!(
        define(one_kilogram(), Some(&"a".repeat(61))),
        refused_name("the name of a pack has more than 60 characters")
    );
}

// The table of what one line refuses is the one of the kernel (`one_line.rs`): here, the refusal a
// pack words itself.
#[test]
fn is_refused_with_a_name_that_holds_a_line_break_which_the_message_does_not_repeat() {
    assert_eq!(
        define(one_kilogram(), Some("sac\nde 25")),
        refused_name(
            "the name of a pack holds a control or format character, such as a tab or a line break"
        )
    );
}

#[test]
fn as_it_is_said_to_a_person() {
    for (what, pack, said) in [
        (
            "its name then its size",
            pack_of(one_kilogram(), Some("plaque")),
            "plaque, 1 kg",
        ),
        (
            "its size alone without a name",
            pack_of(Quantity::of(500, Unit::Gram), None),
            "500 g",
        ),
        (
            "millilitres",
            pack_of(Quantity::of(250, Unit::Millilitre), Some("brique")),
            "brique, 250 ml",
        ),
        (
            "a comma before the decimals",
            pack_of(Quantity::of(Ratio::of(5, 2), Unit::Litre), None),
            "2,5 l",
        ),
        (
            "a zero before the comma",
            pack_of(Quantity::of(Ratio::of(1, 4), Unit::Kilogram), None),
            "0,25 kg",
        ),
        (
            "the exact fraction when no decimal writes it",
            pack_of(Quantity::of(Ratio::of(1, 3), Unit::Litre), None),
            "1/3 l",
        ),
        (
            "one piece",
            pack_of(Quantity::of(1, Unit::Piece), None),
            "1 piece",
        ),
        (
            "several pieces",
            pack_of(Quantity::of(30, Unit::Piece), Some("plateau")),
            "plateau, 30 pieces",
        ),
    ] {
        assert_eq!(pack.said(), said, "says {what}");
    }
}

#[test]
fn as_it_is_said_writes_exactly_a_size_of_forty_digits_above_and_below() {
    let ten = BigInt::from(10);
    let two_to_the_132nd = BigInt::from(2).pow(132);
    let forty_nines = ten.pow(40) - BigInt::from(1);
    let pack = pack_of(
        Quantity::of(
            Ratio::of(forty_nines.clone(), two_to_the_132nd.clone()),
            Unit::Gram,
        ),
        None,
    );

    let said = pack.said();
    let number = said.strip_suffix(" g").expect("a size in grams");
    let (whole, decimals) = number.split_once(',').expect("a comma");
    let digits: BigInt = format!("{whole}{decimals}").parse().expect("digits");
    assert_eq!(digits * two_to_the_132nd, forty_nines * ten.pow(132));
    assert_eq!(decimals.len(), 132);
}

// Beyond the cases of the TypeScript.

#[test]
fn has_the_same_size_as_a_pack_of_the_same_value_in_the_same_unit_whatever_its_name() {
    let plaque = pack_of(one_kilogram(), Some("plaque"));

    assert!(plaque.has_same_size_as(&pack_of(one_kilogram(), Some("sac"))));
    assert!(plaque.has_same_size_as(&pack_of(
        Quantity::of(Ratio::of(2, 2), Unit::Kilogram),
        None
    )));
    assert!(!plaque.has_same_size_as(&pack_of(Quantity::of(2, Unit::Kilogram), Some("plaque"))));
    assert!(!plaque.has_same_size_as(&pack_of(Quantity::of(1000, Unit::Gram), Some("plaque"))));
    assert!(!plaque.has_same_size_as(&pack_of(Quantity::of(1, Unit::Litre), Some("plaque"))));
}

#[test]
fn is_refused_its_size_before_its_name_when_both_are_not_one() {
    assert_eq!(
        define(Quantity::of(0, Unit::Kilogram), Some(&"a".repeat(61))),
        Err(Refusal {
            outcome: PackDefinitionOutcome::InvalidPackSize,
            message: "the pack size of an offer is a quantity above zero, such as 1 kg".to_string(),
        })
    );
}
