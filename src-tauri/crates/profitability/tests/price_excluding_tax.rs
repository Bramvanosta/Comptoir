//! The VAT rate of a product on a channel and its price excluding tax (CPT-13.3 AC3 to AC5): 6,90 €
//! including tax at 10 % is 69/11 € exactly, 6,27 € once rounded; without a rate of its own nor a
//! default on its channel, the price excluding tax is missing, naming the channel; at a venue not
//! subject to VAT, it is the price typed whatever the rates. Examples of a fictional tea room.

use comptoir_kernel::{Amount, BigInt, Ratio};
use comptoir_profitability::testing::{a_channel, a_channel_id, a_sale, a_venue};
use comptoir_profitability::{Channel, MissingVatRate, Sale, VatRateOnAChannel};

fn euros(text: &str) -> Amount {
    Amount::parse(text).expect("an amount")
}

fn percent(text: &str) -> Ratio {
    Ratio::parse(text).expect("a rate")
}

fn market() -> Channel {
    a_channel()
        .with_id(a_channel_id(3))
        .named("Marché")
        .with_vat_rate(percent("5,5"))
        .build()
}

fn salon_without_a_rate() -> Channel {
    a_channel()
        .with_id(a_channel_id(1))
        .named("Salon de thé")
        .build()
}

/// The tart at 6,90 € on the channel, with a rate of its own when one is given.
fn the_tart_on(channel: &Channel, own_rate: Option<&str>) -> Sale {
    let sale = a_sale().on(channel.id()).at(euros("6,90"));
    match own_rate {
        Some(rate) => sale.with_vat_rate(percent(rate)).build(),
        None => sale.build(),
    }
}

#[test]
fn ac3_6_90_euros_including_tax_at_10_percent_is_69_11_euros_exactly_and_6_27_euros_once_rounded() {
    let rate = VatRateOnAChannel::OfItsOwn(percent("10"));

    let excluding_tax = rate.price_excluding_tax(&euros("6,90")).expect("a rate");

    assert_eq!(excluding_tax, Amount::of_euros(Ratio::of(69, 11)));
    assert_eq!(excluding_tax.rounded_to_cents(), BigInt::from(627));
}

#[test]
fn ac3_the_rate_of_the_channel_divides_the_price_as_a_rate_of_its_own_does_exactly() {
    let from_the_channel = VatRateOnAChannel::FromTheChannel(percent("5,5"));
    let at_zero = VatRateOnAChannel::OfItsOwn(Ratio::zero());

    // 6,90 / 1,055 = 6 900 / 1 055 = 1 380 / 211.
    assert_eq!(
        from_the_channel.price_excluding_tax(&euros("6,90")),
        Ok(Amount::of_euros(Ratio::of(1380, 211)))
    );
    assert_eq!(
        at_zero.price_excluding_tax(&euros("6,90")),
        Ok(euros("6,90"))
    );
}

#[test]
fn ac4_a_product_on_a_channel_without_a_default_rate_nor_one_of_its_own_has_its_price_excluding_tax_missing_naming_the_channel()
 {
    let salon = salon_without_a_rate();
    let sale = the_tart_on(&salon, None);

    let rate = VatRateOnAChannel::of(&sale, &salon, &a_venue().build());
    let missing = rate.price_excluding_tax(sale.price()).expect_err("no rate");

    assert_eq!(rate.rate(), None);
    assert_eq!(
        missing,
        MissingVatRate {
            channel_id: a_channel_id(1),
            channel_name: "Salon de thé".to_string(),
        }
    );
    assert!(
        missing
            .message()
            .contains("\"Salon de thé\" has no default VAT rate"),
        "{}",
        missing.message()
    );
}

#[test]
fn ac5_at_a_venue_not_subject_to_vat_the_price_excluding_tax_is_the_price_typed_whatever_the_rates()
{
    let without_vat = a_venue().without_vat().build();
    let (market, salon) = (market(), salon_without_a_rate());
    let sales = [
        (the_tart_on(&market, None), &market),
        (the_tart_on(&market, Some("10")), &market),
        (the_tart_on(&salon, None), &salon),
    ];

    for (sale, channel) in sales {
        let rate = VatRateOnAChannel::of(&sale, channel, &without_vat);

        assert_eq!(rate, VatRateOnAChannel::NotSubjectToVat);
        assert_eq!(rate.rate(), None);
        assert_eq!(rate.price_excluding_tax(sale.price()), Ok(euros("6,90")));
    }
}

#[test]
fn the_rate_of_its_own_comes_before_the_default_of_the_channel_which_comes_before_none() {
    let venue = a_venue().build();
    let (market, salon) = (market(), salon_without_a_rate());

    assert_eq!(
        VatRateOnAChannel::of(&the_tart_on(&market, Some("10")), &market, &venue),
        VatRateOnAChannel::OfItsOwn(Ratio::from(10))
    );
    assert_eq!(
        VatRateOnAChannel::of(&the_tart_on(&market, None), &market, &venue),
        VatRateOnAChannel::FromTheChannel(Ratio::of(11, 2))
    );
    assert_eq!(
        VatRateOnAChannel::of(&the_tart_on(&salon, Some("10")), &salon, &venue),
        VatRateOnAChannel::OfItsOwn(Ratio::from(10))
    );
    assert!(matches!(
        VatRateOnAChannel::of(&the_tart_on(&salon, None), &salon, &venue),
        VatRateOnAChannel::Missing(_)
    ));
    assert_eq!(
        VatRateOnAChannel::FromTheChannel(Ratio::of(11, 2)).rate(),
        Some(&Ratio::of(11, 2))
    );
}
