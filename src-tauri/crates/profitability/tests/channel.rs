//! The channel (CPT-13.1 AC2, and Q-1103): a name of one line, unique whatever its accents and the
//! case of its letters, and its settings, each none until it is typed, refused out of their bounds
//! on their field naming the rule; the default VAT rate not used at a venue not subject to VAT.
//! Examples of a fictional tea room.

use comptoir_kernel::{Amount, Ratio, Refusal};
use comptoir_profitability::testing::{a_channel, a_channel_id, a_venue};
use comptoir_profitability::{
    Channel, ChannelChange, ChannelDescription, ChannelField, ChannelOutcome, FLAT_AMOUNT_MESSAGE,
    TARGET_MARGIN_RATE_MESSAGE, VAT_RATE_MESSAGE,
};

fn whole(number: i64) -> Ratio {
    Ratio::of(number, 1)
}

/// A channel named "Marché" with the settings given.
fn defined(
    default_vat_rate: Option<Ratio>,
    flat_amount_per_piece: Option<Amount>,
    target_margin_rate: Option<Ratio>,
) -> Result<Channel, Refusal<ChannelOutcome>> {
    Channel::define(ChannelDescription {
        id: a_channel_id(1),
        name: "Marché".to_string(),
        default_vat_rate,
        flat_amount_per_piece,
        target_margin_rate,
    })
}

/// The field a refusal is about and its message.
fn said(refused: Result<Channel, Refusal<ChannelOutcome>>) -> (Option<ChannelField>, String) {
    let refusal = refused.expect_err("a refused channel");
    (refusal.outcome.field(), refusal.message)
}

#[test]
fn a_channel_created_by_its_name_has_no_setting_until_one_is_typed() {
    let market = Channel::named(a_channel_id(1), "Marché").expect("a channel");

    assert_eq!(market.name().value(), "Marché");
    assert_eq!(market.default_vat_rate(), None);
    assert_eq!(market.flat_amount_per_piece(), None);
    assert_eq!(market.target_margin_rate(), None);
}

#[test]
fn ac2_a_vat_rate_or_a_target_below_zero_or_of_100_percent_or_more_is_refused_on_its_field() {
    let vat = |rate| said(defined(Some(rate), None, None));
    let target = |rate| said(defined(None, None, Some(rate)));
    let on_vat = (
        Some(ChannelField::DefaultVatRate),
        VAT_RATE_MESSAGE.to_string(),
    );
    let on_target = (
        Some(ChannelField::TargetMarginRate),
        TARGET_MARGIN_RATE_MESSAGE.to_string(),
    );

    for rate in [
        Ratio::of(-1, 100),
        whole(100),
        Ratio::of(10001, 100),
        whole(250),
    ] {
        assert_eq!(vat(rate.clone()), on_vat);
        assert_eq!(target(rate), on_target);
    }
    for rate in [Ratio::zero(), Ratio::of(11, 2), Ratio::of(9999, 100)] {
        assert!(defined(Some(rate.clone()), None, Some(rate)).is_ok());
    }
}

#[test]
fn ac2_a_flat_amount_below_zero_is_refused_on_its_field_and_zero_is_kept() {
    let refused = defined(None, Some(Amount::of_cents(-1)), None);

    assert_eq!(
        said(refused),
        (
            Some(ChannelField::FlatAmountPerPiece),
            FLAT_AMOUNT_MESSAGE.to_string()
        )
    );
    let free = defined(None, Some(Amount::zero()), None).expect("a channel");
    assert_eq!(free.flat_amount_per_piece(), Some(&Amount::zero()));
}

#[test]
fn ac2_an_empty_name_or_one_too_long_is_refused_on_the_name() {
    for name in [String::new(), "   ".to_string(), "é".repeat(121)] {
        let refusal = Channel::named(a_channel_id(1), &name).expect_err("a refused name");

        assert_eq!(refusal.outcome, ChannelOutcome::InvalidName);
        assert_eq!(refusal.outcome.field(), Some(ChannelField::Name));
        assert!(refusal.message.starts_with("the name of a channel"));
    }
}

#[test]
fn ac2_marche_has_the_name_of_marche_with_its_accent_whatever_the_case_of_its_letters() {
    let market = a_channel().named("Marché").build();
    let folded = a_channel().with_id(a_channel_id(2)).named("marche").build();
    let in_capitals = a_channel().with_id(a_channel_id(3)).named("MARCHÉ").build();
    let order = a_channel()
        .with_id(a_channel_id(4))
        .named("Commande")
        .build();

    assert!(market.has_the_name_of(&folded));
    assert!(market.has_the_name_of(&in_capitals));
    assert!(!market.has_the_name_of(&order));
}

#[test]
fn ac2_a_change_out_of_bounds_is_refused_on_its_field_and_the_channel_is_unchanged() {
    let market = a_channel().named("Marché").aiming_at(whole(35)).build();
    let change = ChannelChange {
        default_vat_rate: Some(Some(whole(5))),
        target_margin_rate: Some(Some(whole(100))),
        ..ChannelChange::default()
    };

    let refusal = market.changed_by(change).expect_err("a refused change");

    assert_eq!(refusal.outcome, ChannelOutcome::InvalidTargetMarginRate);
    assert_eq!(market.target_margin_rate(), Some(&whole(35)));
    assert_eq!(market.default_vat_rate(), None);
}

#[test]
fn a_change_lists_the_fields_that_differ_however_they_are_written_and_empties_a_setting_given_as_none()
 {
    let market = a_channel()
        .named("Marché")
        .with_vat_rate(Ratio::of(11, 2))
        .with_flat_amount(Amount::of_cents(15))
        .build();
    let change = ChannelChange {
        name: Some("Marché".to_string()),
        default_vat_rate: Some(Some(Ratio::of(55, 10))),
        flat_amount_per_piece: Some(None),
        target_margin_rate: Some(Some(whole(35))),
    };

    let changing = market.changed_by(change).expect("a change");

    assert_eq!(
        changing.changed_fields,
        [
            ChannelField::FlatAmountPerPiece,
            ChannelField::TargetMarginRate
        ]
    );
    assert_eq!(changing.channel.flat_amount_per_piece(), None);
    assert_eq!(changing.channel.default_vat_rate(), Some(&Ratio::of(11, 2)));
    let nothing = market
        .changed_by(ChannelChange::default())
        .expect("a change");
    assert_eq!(nothing.changed_fields, []);
    assert_eq!(nothing.channel, market);
}

#[test]
fn the_default_vat_rate_is_neither_required_nor_used_at_a_venue_not_subject_to_vat() {
    let market = a_channel()
        .named("Marché")
        .with_vat_rate(Ratio::of(11, 2))
        .build();
    let without_a_rate = a_channel().named("Commande").build();
    let with_vat = a_venue().build();
    let without_vat = a_venue().without_vat().build();

    assert_eq!(
        market.default_vat_rate_at(&with_vat),
        Some(&Ratio::of(11, 2))
    );
    assert_eq!(market.default_vat_rate_at(&without_vat), None);
    assert_eq!(market.default_vat_rate(), Some(&Ratio::of(11, 2)));
    assert_eq!(without_a_rate.default_vat_rate_at(&without_vat), None);
}
