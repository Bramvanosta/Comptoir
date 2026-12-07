//! The use cases of the VAT rate of a product on a channel in memory (CPT-13.3 AC1 and AC2): the
//! tart on Marché takes the 5,5 % of the channel and follows its change to 10 %; given 10 % of its
//! own it keeps it, and removing it brings back the rate of the channel, each change journaled
//! before and after. Beside them, a rate out of bounds and a product not sold there refused,
//! nothing written, and a rate written otherwise recording nothing. Examples of a fictional tea
//! room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange};
use comptoir_kernel::{Amount, Ratio, Refusal, Unit};
use comptoir_profitability::testing::{
    InMemoryChannels, InMemoryProductsToSell, InMemoryVenue, a_channel, a_channel_id, a_sale_id,
    a_venue,
};
use comptoir_profitability::{
    ChangeChannelRequest, ChannelChange, ChannelId, ChannelPorts, MissingVatRate,
    PRODUCT_VAT_RATE_MESSAGE, Product, ProductToSell, RecipeId, RecipeToSell,
    RemoveProductVatRateRequest, SALE_OBJECT_KIND, Sale, SaleField, SaleOutcome, SalePorts,
    SellProductPorts, SellProductRequest, SetProductVatRateRequest, VatRateOfAProduct,
    VatRateOnAChannel, VatRatePorts, change_channel, not_sold_message, read_product_vat_rate,
    remove_product_vat_rate, sell_product, set_product_vat_rate,
};
use serde_json::{Value, json};
use uuid::Uuid;

type TheUnit = InMemoryWriteUnit<InMemoryChannels>;
type Written<T> = Result<T, Refusal<SaleOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn salon() -> ChannelId {
    a_channel_id(1)
}

fn market() -> ChannelId {
    a_channel_id(3)
}

fn tart_id() -> RecipeId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_00e1).into()
}

fn the_tart() -> Product {
    Product::Recipe(tart_id())
}

fn products() -> InMemoryProductsToSell {
    InMemoryProductsToSell::default().holding(ProductToSell::Recipe(RecipeToSell {
        id: tart_id(),
        name: "Tartelette citron meringuée".to_string(),
        yield_unit: Unit::Piece,
    }))
}

fn percent(text: &str) -> Ratio {
    Ratio::parse(text).expect("a rate")
}

fn recorder() -> ChangeRecorder {
    ChangeRecorder::new(
        Arc::new(FixedClock::at(time("2026-12-05T10:00:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    )
}

/// Salon de thé without a default rate, and Marché at 5,5 % by default.
fn a_unit() -> TheUnit {
    let stores = InMemoryChannels::holding(&[
        a_channel().with_id(salon()).named("Salon de thé").build(),
        a_channel()
            .with_id(market())
            .named("Marché")
            .with_vat_rate(percent("5,5"))
            .build(),
    ]);
    InMemoryWriteUnit::new(stores, recorder())
}

fn the_venue() -> InMemoryWriteUnit<InMemoryVenue> {
    InMemoryWriteUnit::new(InMemoryVenue::holding(a_venue().build()), recorder())
}

fn accepted<T, O>(written: Result<T, Refusal<O>>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The tart sold on the channel at 6,90 €, under the sale `a_sale_id(number)`.
fn sell_the_tart(unit: &TheUnit, number: u16, channel_id: ChannelId) -> Sale {
    let ids = TheseIds::new([Uuid::from(a_sale_id(number))]);
    let products = products();
    let ports = SellProductPorts {
        writes: unit,
        products: &products,
        ids: &ids,
    };
    let request = SellProductRequest {
        channel_id,
        product: the_tart(),
        price: Amount::parse("6,90").expect("an amount"),
        actor: Actor::Person,
    };
    accepted(at_once(sell_product(ports, request)).unwrap_or_else(|e| panic!("the unit: {e}")))
}

fn set_rate(unit: &TheUnit, channel_id: ChannelId, rate: &str) -> Written<Sale> {
    let request = SetProductVatRateRequest {
        channel_id,
        product: the_tart(),
        vat_rate: percent(rate),
        actor: Actor::Person,
    };
    at_once(set_product_vat_rate(SalePorts { writes: unit }, request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn remove_rate(unit: &TheUnit, channel_id: ChannelId) -> Written<Sale> {
    let request = RemoveProductVatRateRequest {
        channel_id,
        product: the_tart(),
        actor: Actor::Person,
    };
    at_once(remove_product_vat_rate(SalePorts { writes: unit }, request))
        .unwrap_or_else(|e| panic!("the unit: {e}"))
}

fn rate_read(
    unit: &TheUnit,
    venue: &InMemoryWriteUnit<InMemoryVenue>,
    channel_id: ChannelId,
) -> Result<Written<VatRateOfAProduct>, InMemoryFailure> {
    let ports = VatRatePorts {
        venue,
        channels: unit,
        sales: unit,
    };
    at_once(read_product_vat_rate(ports, channel_id, the_tart()))
}

fn rate_of(unit: &TheUnit, channel_id: ChannelId) -> VatRateOnAChannel {
    let read =
        rate_read(unit, &the_venue(), channel_id).unwrap_or_else(|e| panic!("the read: {e}"));
    accepted(read).rate
}

/// Each entry kept: its kind, its object, its action and its fields.
fn entries(unit: &TheUnit) -> Vec<Entry> {
    unit.recorded()
        .into_iter()
        .map(|recorded| {
            (
                recorded.entry.object_kind().to_string(),
                recorded.entry.object_id().to_string(),
                recorded.entry.action(),
                recorded.entry.fields().to_vec(),
            )
        })
        .collect()
}

/// The entries of the sales, after the creation of the sale.
fn rate_entries(unit: &TheUnit) -> Vec<Entry> {
    entries(unit)
        .into_iter()
        .filter(|(kind, _, action, _)| kind == SALE_OBJECT_KIND && *action == ChangeAction::Changed)
        .collect()
}

fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

#[test]
fn ac1_the_tart_on_marche_without_a_rate_of_its_own_takes_the_5_5_percent_of_the_channel_and_follows_its_change_to_10_percent()
 {
    let unit = a_unit();
    let sale = sell_the_tart(&unit, 1, market());

    let read = accepted(rate_read(&unit, &the_venue(), market()).expect("the read"));
    assert_eq!(
        read.rate,
        VatRateOnAChannel::FromTheChannel(Ratio::of(11, 2))
    );
    assert_eq!(read.sale, sale);
    assert_eq!(read.channel.name().value(), "Marché");

    let change = ChangeChannelRequest {
        id: market(),
        change: ChannelChange {
            default_vat_rate: Some(Some(percent("10"))),
            ..ChannelChange::default()
        },
        actor: Actor::Person,
    };
    accepted(at_once(change_channel(ChannelPorts { writes: &unit }, change)).expect("the unit"));

    assert_eq!(
        rate_of(&unit, market()),
        VatRateOnAChannel::FromTheChannel(Ratio::from(10))
    );
    assert!(rate_entries(&unit).is_empty(), "the sale is not changed");
}

#[test]
fn ac2_the_tart_given_10_percent_of_its_own_keeps_it_and_removing_it_brings_back_the_5_5_percent_of_marche_both_journaled()
 {
    let unit = a_unit();
    sell_the_tart(&unit, 1, market());

    let given = accepted(set_rate(&unit, market(), "10"));

    assert_eq!(given.vat_rate(), Some(&Ratio::from(10)));
    assert_eq!(
        rate_of(&unit, market()),
        VatRateOnAChannel::OfItsOwn(Ratio::from(10))
    );

    let removed = accepted(remove_rate(&unit, market()));

    assert_eq!(removed.vat_rate(), None);
    assert_eq!(
        rate_of(&unit, market()),
        VatRateOnAChannel::FromTheChannel(Ratio::of(11, 2))
    );
    let id = a_sale_id(1).to_string();
    assert_eq!(
        rate_entries(&unit),
        vec![
            (
                SALE_OBJECT_KIND.to_string(),
                id.clone(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "vatRate",
                    Value::Null,
                    ratio("10", "1")
                )],
            ),
            (
                SALE_OBJECT_KIND.to_string(),
                id,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "vatRate",
                    ratio("10", "1"),
                    Value::Null
                )],
            ),
        ]
    );
}

#[test]
fn ac2_a_rate_written_otherwise_and_a_rate_removed_from_a_product_without_one_record_nothing() {
    let unit = a_unit();
    sell_the_tart(&unit, 1, market());
    accepted(set_rate(&unit, market(), "5,5"));
    let before = entries(&unit);

    let same = accepted(set_rate(&unit, market(), "5,50"));

    assert_eq!(same.vat_rate(), Some(&Ratio::of(11, 2)));
    assert_eq!(entries(&unit), before);

    accepted(remove_rate(&unit, market()));
    let before = entries(&unit);

    let none = accepted(remove_rate(&unit, market()));

    assert_eq!(none.vat_rate(), None);
    assert_eq!(entries(&unit), before);
}

#[test]
fn a_rate_of_its_own_out_of_bounds_is_refused_on_the_rate_and_nothing_is_written() {
    let unit = a_unit();
    sell_the_tart(&unit, 1, market());
    let before = entries(&unit);

    for rate in ["-0,01", "100", "250"] {
        let refusal = set_rate(&unit, market(), rate).expect_err(rate);

        assert_eq!(refusal.outcome, SaleOutcome::InvalidVatRate, "{rate}");
        assert_eq!(refusal.outcome.field(), Some(SaleField::VatRate));
        assert_eq!(refusal.message, PRODUCT_VAT_RATE_MESSAGE);
    }
    assert_eq!(
        rate_of(&unit, market()),
        VatRateOnAChannel::FromTheChannel(Ratio::of(11, 2))
    );
    assert_eq!(entries(&unit), before);

    for rate in ["0", "99,99"] {
        accepted(set_rate(&unit, market(), rate));
    }
}

#[test]
fn a_product_not_sold_on_the_channel_is_refused_its_rate_given_removed_or_read_and_nothing_is_written()
 {
    let unit = a_unit();
    sell_the_tart(&unit, 1, market());
    let before = entries(&unit);
    let message = not_sold_message(salon(), the_tart());

    let given = set_rate(&unit, salon(), "10").expect_err("not sold");
    let removed = remove_rate(&unit, salon()).expect_err("not sold");
    let read = rate_read(&unit, &the_venue(), salon())
        .expect("the read")
        .expect_err("not sold");

    for refusal in [given, removed, read] {
        assert_eq!(refusal.outcome, SaleOutcome::NotSold);
        assert_eq!(refusal.message, message);
    }
    assert_eq!(entries(&unit), before);
}

#[test]
fn the_tart_on_a_channel_without_a_default_rate_has_its_rate_missing_naming_the_channel_until_it_has_one_of_its_own()
 {
    let unit = a_unit();
    sell_the_tart(&unit, 1, salon());

    let missing = MissingVatRate {
        channel_id: salon(),
        channel_name: "Salon de thé".to_string(),
    };
    assert_eq!(rate_of(&unit, salon()), VatRateOnAChannel::Missing(missing));

    accepted(set_rate(&unit, salon(), "10"));

    assert_eq!(
        rate_of(&unit, salon()),
        VatRateOnAChannel::OfItsOwn(Ratio::from(10))
    );
}

#[test]
fn at_a_venue_not_subject_to_vat_no_rate_applies_and_a_rate_of_its_own_is_kept_for_when_it_is_again()
 {
    let unit = a_unit();
    sell_the_tart(&unit, 1, market());
    let without_vat = InMemoryWriteUnit::new(
        InMemoryVenue::holding(a_venue().without_vat().build()),
        recorder(),
    );

    accepted(set_rate(&unit, market(), "10"));
    let read = accepted(rate_read(&unit, &without_vat, market()).expect("the read"));

    assert_eq!(read.rate, VatRateOnAChannel::NotSubjectToVat);
    assert_eq!(read.sale.vat_rate(), Some(&Ratio::from(10)));
    assert_eq!(read.price_excluding_tax(), Ok(Amount::of_cents(690)));
    assert_eq!(
        rate_of(&unit, market()),
        VatRateOnAChannel::OfItsOwn(Ratio::from(10))
    );
}

#[test]
fn a_station_without_a_venue_yet_is_refused_the_rate_of_a_product() {
    let unit = a_unit();
    sell_the_tart(&unit, 1, market());
    let no_venue = InMemoryWriteUnit::new(InMemoryVenue::default(), recorder());

    let refusal = rate_read(&unit, &no_venue, market())
        .expect("the read")
        .expect_err("no venue");

    assert_eq!(refusal.outcome, SaleOutcome::NoVenue);
}
