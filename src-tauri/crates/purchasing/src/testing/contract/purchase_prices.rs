//! The contract of the purchase prices: their repository and the offers read with their current
//! price (`purchase-price-repository`), and the writes of a price with their entries and the
//! deletion of an offer that has prices (`journaled-purchase-price-writes`). The cases that run
//! units at the same time start them together; a store of a database takes them one after the
//! other, as its write unit holds the lock of writing from its first statement.

use std::collections::HashMap;

use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure};
use comptoir_journal::{WriteUnit, journaled_ratio};
use comptoir_kernel::{Amount, BigInt, CalendarDay, Ratio, RatioWireForm, Refusal};
use futures_util::future::{join, join_all};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    PurchasingHarness, an_actor, example_id, in_a_unit, journaled, read, read_in_a_unit,
    recorded_in_order, recorder, station_time, tried_in_a_unit,
};
use crate::testing::{
    PurchasePriceBuilder, a_purchase_price, a_supplier, an_article, an_offer, day,
};
use crate::{
    AddPurchasePriceOutcome, AddPurchasePricePorts, AddPurchasePriceRequest, ArticleId,
    ArticleRepository, CorrectPurchasePriceOutcome, CorrectPurchasePricePorts,
    CorrectPurchasePriceRequest, DeleteOfferPorts, DeleteOfferRequest, EveryPurchasePrice, OfferId,
    OfferReading, OfferRepository, PurchasePrice, PurchasePriceAddition, PurchasePriceCorrection,
    PurchasePriceField, PurchasePriceId, PurchasePriceReading, PurchasePriceRepository,
    RemovePurchasePriceOutcome, RemovePurchasePricePorts, RemovePurchasePriceRequest,
    SupplierRepository, add_purchase_price, correct_purchase_price, current_price_among,
    delete_offer, from_the_latest, remove_purchase_price,
};

/// How many prices the case of the additions at the same time adds.
const SAME_TIME_ADDITIONS: u128 = 8;

/// The identifier of an example object of a case: its kind (`0xa` an article, `0xb` an offer,
/// `0xd` a price, `0xf` a supplier), the number of the case, then a number of its own.
fn id(kind: u128, case: u128, number: u128) -> Uuid {
    example_id(0x7_0000 | kind << 12 | case << 4 | number)
}

fn price_id(case: u128, number: u128) -> PurchasePriceId {
    id(0xd, case, number).into()
}

/// The day the current prices are read for, an example: today at the venue, which every price
/// dated before 2026 has reached.
fn today() -> CalendarDay {
    day("2026-03-02")
}

/// An amount with a denominator other than one, so that its two columns are told apart: 84,50 €.
fn eighty_four_fifty() -> Amount {
    Amount::of_cents(8450)
}

/// The article, the supplier and the two offers of a case, kept: "Farine exemple <case>" with two
/// offers from "Grossiste exemple <case>", the first the preferred one.
struct Kept {
    case: u128,
    article: ArticleId,
    offer: OfferId,
    other_offer: OfferId,
}

impl Kept {
    /// A price of the case: of the first offer, numbered as the case says.
    fn price(&self, number: u128) -> PurchasePriceBuilder {
        a_purchase_price()
            .with_id(price_id(self.case, number))
            .of_offer(self.offer)
    }

    /// The identifiers of the prices the use cases of the case add, in order.
    fn price_ids(&self, count: u128) -> TheseIds {
        TheseIds::new((1..=count).map(|n| id(0xd, self.case, n)))
    }
}

async fn offers_of_the_case<H: PurchasingHarness>(harness: &H, case: u128) -> Kept {
    let kept = Kept {
        case,
        article: id(0xa, case, 1).into(),
        offer: id(0xb, case, 1).into(),
        other_offer: id(0xb, case, 2).into(),
    };
    let supplier = a_supplier()
        .with_id(id(0xf, case, 1).into())
        .named(&format!("Grossiste exemple {case}"))
        .build();
    let article = an_article()
        .with_id(kept.article)
        .named(&format!("Farine exemple {case}"))
        .build();
    let of_the_case = || {
        an_offer()
            .of_article(kept.article)
            .from_supplier(supplier.id())
    };
    let offers = [
        of_the_case().with_id(kept.offer).preferred().build(),
        of_the_case().with_id(kept.other_offer).build(),
    ];
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_article(&article).await?;
        stores.add_supplier(&supplier).await?;
        for offer in &offers {
            stores.add_offer(offer).await?;
        }
        Ok(())
    })
    .await;
    kept
}

async fn harness<H: PurchasingHarness>() -> H {
    H::new(recorder(IdsInOrder::default())).await
}

async fn add_all<H: PurchasingHarness>(harness: &H, prices: &[PurchasePrice]) {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        for price in prices {
            stores.add_purchase_price(price).await?;
        }
        Ok(())
    })
    .await;
}

/// The price as a unit reads it.
async fn find<H: PurchasingHarness>(harness: &H, id: PurchasePriceId) -> Option<PurchasePrice> {
    read_in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.find_purchase_price_for_change(id).await
    })
    .await
}

async fn prices_of<H: PurchasingHarness>(harness: &H, offer: OfferId) -> Vec<PurchasePrice> {
    read(
        harness.unit().purchase_prices_of_offer(offer).await,
        "the prices",
    )
}

/// The current price of each offer of the article on the day given.
async fn current_prices_on<H: PurchasingHarness>(
    harness: &H,
    article: ArticleId,
    today: &str,
) -> HashMap<OfferId, Option<PurchasePrice>> {
    let read_offers = harness.unit().offers_of_article(article, &day(today)).await;
    let offers = read(read_offers, "the offers of the article");
    offers
        .into_iter()
        .map(|o| (o.offer.id(), o.current_price))
        .collect()
}

fn amount_kept(amount: &Amount) -> RatioWireForm {
    RatioWireForm::of(amount.euros())
}

// The repository of the purchase prices.

/// CPT-06.4 AC1: keeps a price with its offer, its date and its amount, 84,50 €, finds it by its
/// identifier and lists it among the prices of its offer alone.
pub async fn keeps_a_price_finds_it_and_lists_it_among_the_prices_of_its_offer_alone<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 1).await;
    let price = kept
        .price(1)
        .dated("2025-11-12")
        .of(eighty_four_fifty())
        .build();

    let addition = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_purchase_price(&price).await
    })
    .await;

    assert_eq!(addition, PurchasePriceAddition::Added);
    let read = find(&harness, price.id()).await;
    assert_eq!(read.as_ref(), Some(&price));
    assert_eq!(prices_of(&harness, kept.offer).await, [price]);
    assert_eq!(prices_of(&harness, kept.other_offer).await, []);
    let fields = read.map(|p| (p.offer_id(), p.date().to_string(), amount_kept(p.amount())));
    let wire = RatioWireForm {
        numerator: "169".to_string(),
        denominator: "2".to_string(),
    };
    assert_eq!(fields, Some((kept.offer, "2025-11-12".to_string(), wire)));
}

/// Keeps a price of zero, the first day of 2000, the last day of a leap February, and an amount of
/// forty digits above and below, read back exactly.
pub async fn keeps_a_price_of_zero_the_first_day_of_2000_a_leap_day_and_forty_digits_read_back_exactly<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 2).await;
    let ten = BigInt::from(10);
    let forty_digits = Amount::of_euros(Ratio::of(ten.pow(40) - BigInt::from(1), ten.pow(39)));
    let prices = [
        kept.price(1).dated("2000-01-01").of(Amount::zero()).build(),
        kept.price(2).dated("2024-02-29").build(),
        kept.price(3).dated("2025-12-31").of(forty_digits).build(),
    ];

    add_all(&harness, &prices).await;

    for price in &prices {
        assert_eq!(find(&harness, price.id()).await.as_ref(), Some(price));
    }
    let precise = find(&harness, price_id(2, 3)).await;
    let wire = RatioWireForm {
        numerator: "9".repeat(40),
        denominator: format!("1{}", "0".repeat(39)),
    };
    assert_eq!(precise.map(|p| amount_kept(p.amount())), Some(wire));
}

/// CPT-06.4 AC3: replaces the amount of a price by one that is no whole number, 169/2 € then
/// 1/3 €, its date and its offer as they were.
pub async fn replaces_the_amount_of_a_price_by_one_that_is_no_whole_number_its_date_and_offer_as_they_were<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 3).await;
    let a_third = Amount::of_euros(Ratio::of(1, 3));
    add_all(&harness, &[kept.price(1).build()]).await;
    let corrections = [
        kept.price(1).of(eighty_four_fifty()).build(),
        kept.price(1).of(a_third.clone()).build(),
    ];

    let replacements = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.replace_purchase_price(&corrections[0]).await?,
            stores.replace_purchase_price(&corrections[1]).await?,
        ])
    })
    .await;

    assert_eq!(replacements, [true, true]);
    let read = find(&harness, price_id(3, 1)).await;
    assert_eq!(read.as_ref(), Some(&kept.price(1).of(a_third).build()));
    let fields = read.map(|p| {
        (
            p.offer_id(),
            p.date().to_string(),
            p.amount().euros().clone(),
        )
    });
    assert_eq!(
        fields,
        Some((kept.offer, "2025-11-12".to_string(), Ratio::of(1, 3)))
    );
}

/// CPT-06.4 AC3: refuses, as a value, a second price of an offer for a date that has one, keeps the
/// first, and goes on in the same unit: another date of the offer and the same date of another
/// offer are kept.
pub async fn refuses_as_a_value_a_second_price_of_an_offer_for_a_date_that_has_one_and_goes_on_in_the_same_unit<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 4).await;
    let first = kept.price(1).dated("2025-11-12").build();
    add_all(&harness, std::slice::from_ref(&first)).await;
    let tried = [
        kept.price(2)
            .dated("2025-11-12")
            .of(eighty_four_fifty())
            .build(),
        kept.price(3).dated("2025-11-13").build(),
        kept.price(4)
            .of_offer(kept.other_offer)
            .dated("2025-11-12")
            .build(),
    ];

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let mut additions = Vec::new();
        for price in &tried {
            additions.push(stores.add_purchase_price(price).await?);
        }
        Ok(additions)
    })
    .await;

    assert_eq!(
        additions,
        [
            PurchasePriceAddition::DateAlreadyPriced,
            PurchasePriceAddition::Added,
            PurchasePriceAddition::Added,
        ]
    );
    assert_eq!(find(&harness, first.id()).await, Some(first));
    assert_eq!(find(&harness, price_id(4, 2)).await, None);
    assert_eq!(prices_of(&harness, kept.offer).await.len(), 2);
    assert_eq!(prices_of(&harness, kept.other_offer).await.len(), 1);
}

/// Fails the unit, a fault and no refusal of a date, when a price is added for another date or for
/// another offer under the identifier a price already has, and keeps the first as it was. The date
/// is looked at first: the same identifier for the same date of the same offer is the refusal of
/// the date.
pub async fn fails_the_unit_of_a_price_added_under_an_identifier_a_price_has_and_keeps_the_first<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 8).await;
    let first = kept.price(1).dated("2025-11-12").build();
    add_all(&harness, std::slice::from_ref(&first)).await;
    let adding = async |again: PurchasePriceBuilder| {
        let price = again.of(eighty_four_fifty()).build();
        tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
            stores.add_purchase_price(&price).await
        })
        .await
    };

    let another_date = adding(kept.price(1).dated("2025-11-13")).await;
    let another_offer = adding(kept.price(1).of_offer(kept.other_offer)).await;
    let the_same_date = adding(kept.price(1)).await;

    for (what, tried) in [
        ("another date", another_date),
        ("another offer", another_offer),
    ] {
        assert!(
            matches!(tried, Err(WriteFailure::Failed(_))),
            "the unit of {what} did not fail: {tried:?}"
        );
    }
    assert!(
        matches!(the_same_date, Ok(PurchasePriceAddition::DateAlreadyPriced)),
        "the same date: {the_same_date:?}"
    );
    assert_eq!(find(&harness, first.id()).await.as_ref(), Some(&first));
    assert_eq!(prices_of(&harness, kept.offer).await, [first]);
    assert_eq!(prices_of(&harness, kept.other_offer).await, []);
}

/// CPT-06.4 AC3: removes a price, which leaves the prices of its offer, and says that it removed
/// none the second time.
pub async fn removes_a_price_which_leaves_the_prices_of_its_offer_and_says_that_it_removed_none_the_second_time<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 5).await;
    let staying = kept.price(1).dated("2025-10-02").build();
    let removed = kept.price(2).build();

    let removals = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_purchase_price(&staying).await?;
        stores.add_purchase_price(&removed).await?;
        Ok([
            stores.remove_purchase_price(removed.id()).await?,
            stores.remove_purchase_price(removed.id()).await?,
        ])
    })
    .await;

    assert_eq!(removals, [true, false]);
    assert_eq!(prices_of(&harness, kept.offer).await, [staying]);
}

/// Finds no price by an identifier no price has, lists none for an offer without one, and says
/// that it replaced and removed none.
pub async fn finds_no_price_by_an_identifier_no_price_has_lists_none_and_says_that_it_replaced_and_removed_none<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 6).await;
    let unknown = kept.price(1).build();

    let outcomes = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.replace_purchase_price(&unknown).await?,
            stores.remove_purchase_price(unknown.id()).await?,
        ])
    })
    .await;

    assert_eq!(outcomes, [false, false]);
    assert_eq!(find(&harness, unknown.id()).await, None);
    assert_eq!(prices_of(&harness, kept.offer).await, []);
}

/// CPT-06.4 AC1: reads the offers of an article each with its current price, the one with the
/// latest date whatever the order the prices were kept in, and none for an offer without a price.
pub async fn reads_the_offers_of_an_article_each_with_the_price_of_its_latest_date_whatever_the_order_kept<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 7).await;
    let third: OfferId = id(0xb, 7, 3).into();
    let third_offer = an_offer()
        .with_id(third)
        .of_article(kept.article)
        .from_supplier(id(0xf, 7, 1).into())
        .build();
    // Kept in an order that is neither the one of their dates nor its reverse, across two years
    // and two offers; the latest of the first offer is neither the first nor the last kept, and
    // the latest of the other, a day after the end of a month, is the last kept.
    let of_the_first = [
        kept.price(1).dated("2025-11-12").build(),
        kept.price(2).dated("2025-10-02").build(),
        kept.price(3)
            .dated("2026-01-05")
            .of(eighty_four_fifty())
            .build(),
        kept.price(4).dated("2025-12-31").build(),
        kept.price(5).dated("2024-12-25").build(),
    ];
    let of_the_other = [
        kept.price(6)
            .of_offer(kept.other_offer)
            .dated("2025-01-31")
            .build(),
        kept.price(7)
            .of_offer(kept.other_offer)
            .dated("2025-02-01")
            .build(),
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_offer(&third_offer).await
    })
    .await;
    add_all(
        &harness,
        &[of_the_first.to_vec(), of_the_other.to_vec()].concat(),
    )
    .await;

    let current = current_prices_on(&harness, kept.article, "2026-03-02").await;

    assert_eq!(current.len(), 3);
    assert_eq!(
        current.get(&kept.offer),
        Some(&Some(of_the_first[2].clone()))
    );
    assert_eq!(
        current.get(&kept.other_offer),
        Some(&Some(of_the_other[1].clone()))
    );
    assert_eq!(current.get(&third), Some(&None));
    // The same price as the domain names the current one, and the same order of the dates.
    let read = prices_of(&harness, kept.offer).await;
    assert_eq!(current_price_among(&read, &today()), Some(&of_the_first[2]));
    let dates: Vec<String> = from_the_latest(&read)
        .iter()
        .map(|p| p.date().to_string())
        .collect();
    assert_eq!(
        dates,
        [
            "2026-01-05",
            "2025-12-31",
            "2025-11-12",
            "2025-10-02",
            "2024-12-25"
        ]
    );
}

/// Q-908, AC3 of CPT-06.15: reads the offers of an article each with its current price on the day
/// asked, the latest dated that day or before: a price dated the day after waits, and an offer
/// whose only price waits has none.
pub async fn reads_the_current_price_on_the_day_asked_a_price_dated_the_day_after_waiting<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 9).await;
    // Kept in an order that is neither the one of their dates nor its reverse: the price of the
    // day is neither the first nor the last kept, nor the one with the latest date.
    let of_the_day_before = kept.price(1).dated("2026-03-01").build();
    let of_the_day = kept
        .price(2)
        .dated("2026-03-02")
        .of(eighty_four_fifty())
        .build();
    let of_the_day_after = kept.price(3).dated("2026-03-03").build();
    let of_the_other = kept
        .price(4)
        .of_offer(kept.other_offer)
        .dated("2026-03-03")
        .build();
    add_all(
        &harness,
        &[
            of_the_day_after.clone(),
            of_the_day.clone(),
            of_the_day_before,
            of_the_other.clone(),
        ],
    )
    .await;

    let on_the_day = current_prices_on(&harness, kept.article, "2026-03-02").await;
    let on_the_day_after = current_prices_on(&harness, kept.article, "2026-03-03").await;

    assert_eq!(on_the_day.get(&kept.offer), Some(&Some(of_the_day)));
    assert_eq!(on_the_day.get(&kept.other_offer), Some(&None));
    assert_eq!(
        on_the_day_after.get(&kept.offer),
        Some(&Some(of_the_day_after))
    );
    assert_eq!(
        on_the_day_after.get(&kept.other_offer),
        Some(&Some(of_the_other))
    );
}

/// CPT-06.5 AC1: reads the preferred offer of every article in one read, with the name of its
/// supplier, its current price on the day asked and the count of the offers of its article, and
/// nothing for an article without an offer.
pub async fn reads_the_preferred_offer_of_every_article_with_its_supplier_its_current_price_and_the_count_of_its_offers<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    // Two articles of this case: the first with three offers from two suppliers, the preferred
    // one kept between the two others and priced the day asked and the day after, the others
    // priced too; the second without an offer.
    let article: ArticleId = id(0xa, 10, 1).into();
    let without_an_offer: ArticleId = id(0xa, 10, 2).into();
    let [supplier, other_supplier] = [1, 2].map(|n| id(0xf, 10, n).into());
    let [before, preferred, after]: [OfferId; 3] = [1, 2, 3].map(|n| id(0xb, 10, n).into());
    let price = |number, offer| {
        a_purchase_price()
            .with_id(price_id(10, number))
            .of_offer(offer)
    };
    let of_the_day = price(1, preferred)
        .dated("2026-03-02")
        .of(eighty_four_fifty())
        .build();
    let of_the_article = |offer| {
        an_offer()
            .with_id(offer)
            .of_article(article)
            .from_supplier(supplier)
    };
    let articles = [
        an_article()
            .with_id(article)
            .named("Farine exemple 10")
            .build(),
        an_article()
            .with_id(without_an_offer)
            .named("Sucre exemple 10")
            .build(),
    ];
    let suppliers = [
        a_supplier()
            .with_id(supplier)
            .named("Grossiste exemple 10")
            .build(),
        a_supplier()
            .with_id(other_supplier)
            .named("Moulin exemple 10")
            .build(),
    ];
    let offers = [
        of_the_article(before).build(),
        of_the_article(preferred).preferred().build(),
        of_the_article(after).from_supplier(other_supplier).build(),
    ];
    let prices = [
        price(2, preferred).dated("2026-03-03").build(),
        of_the_day.clone(),
        price(3, before).dated("2026-03-02").build(),
        price(4, after).dated("2026-03-02").build(),
    ];
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for one in &articles {
            stores.add_article(one).await?;
        }
        for one in &suppliers {
            stores.add_supplier(one).await?;
        }
        for one in &offers {
            stores.add_offer(one).await?;
        }
        for one in &prices {
            stores.add_purchase_price(one).await?;
        }
        Ok(())
    })
    .await;

    let read = read(
        harness.unit().preferred_offers(&today()).await,
        "the preferred offers",
    );
    let the_day_after = read_preferred_on(&harness, "2026-03-03").await;

    let fields: Vec<(OfferId, usize, String)> = read
        .iter()
        .map(|p| {
            let name = p.preferred.supplier_name.value().to_string();
            (p.preferred.offer.id(), p.offer_count, name)
        })
        .collect();
    assert_eq!(fields, [(preferred, 3, "Grossiste exemple 10".to_string())]);
    assert_eq!(
        read.first().map(|p| p.preferred.current_price.clone()),
        Some(Some(of_the_day))
    );
    let dated = the_day_after
        .first()
        .and_then(|p| p.preferred.current_price.as_ref())
        .map(|price| price.date().to_string());
    assert_eq!(dated.as_deref(), Some("2026-03-03"));
}

async fn read_preferred_on<H: PurchasingHarness>(
    harness: &H,
    today: &str,
) -> Vec<crate::PreferredOfferOfArticle> {
    read(
        harness.unit().preferred_offers(&day(today)).await,
        "the preferred offers",
    )
}

/// CPT-06.5 AC1: reads the preferred offer of an article whose price is not kept with no current
/// price. Beyond the TypeScript, a second article has its only offer, so that the count is the one
/// of the offers of each article, not of every offer.
pub async fn reads_the_preferred_offer_of_an_article_without_a_price_with_no_current_price<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 11).await;
    let only: OfferId = id(0xb, 11, 3).into();
    let article = an_article()
        .with_id(id(0xa, 11, 2).into())
        .named("Sucre exemple 11")
        .build();
    let offer = an_offer()
        .with_id(only)
        .of_article(article.id())
        .from_supplier(id(0xf, 11, 1).into())
        .preferred()
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&article).await?;
        stores.add_offer(&offer).await?;
        Ok(())
    })
    .await;

    let read = read_preferred_on(&harness, "2026-03-02").await;

    let mut fields: Vec<(OfferId, usize, Option<PurchasePrice>)> = read
        .into_iter()
        .map(|p| {
            (
                p.preferred.offer.id(),
                p.offer_count,
                p.preferred.current_price,
            )
        })
        .collect();
    fields.sort_by_key(|(_, count, _)| std::cmp::Reverse(*count));
    assert_eq!(fields, [(kept.offer, 2, None), (only, 1, None)]);
}

// The writes of a purchase price with their entries.

fn eighty_nine_euros() -> Amount {
    Amount::of_cents(8900)
}

/// An amount as the change journal keeps it.
fn journaled_amount(amount: &Amount) -> Value {
    journaled_ratio(Some(amount.euros()))
}

fn ninety_two_twenty_five() -> Amount {
    Amount::of_cents(9225)
}

/// The addition of a price of 89 € dated as given to the first offer of the case, by the example
/// actor.
fn dated(kept: &Kept, date: &str) -> AddPurchasePriceRequest {
    AddPurchasePriceRequest {
        offer_id: kept.offer,
        date: day(date),
        amount: eighty_nine_euros(),
        actor: an_actor(),
    }
}

async fn add<H: PurchasingHarness>(
    harness: &H,
    ids: &TheseIds,
    request: AddPurchasePriceRequest,
) -> Result<PurchasePrice, Refusal<AddPurchasePriceOutcome>> {
    let ports = AddPurchasePricePorts {
        writes: harness.unit(),
        ids,
        station_time: &station_time(),
    };
    read(add_purchase_price(ports, request).await, "the addition")
}

async fn correct<H: PurchasingHarness>(
    harness: &H,
    id: PurchasePriceId,
    amount: Amount,
) -> Result<PurchasePriceCorrection, CorrectPurchasePriceOutcome> {
    let ports = CorrectPurchasePricePorts {
        writes: harness.unit(),
    };
    let request = CorrectPurchasePriceRequest {
        id,
        amount,
        actor: an_actor(),
    };
    let corrected = read(
        correct_purchase_price(ports, request).await,
        "the correction",
    );
    corrected.map_err(|refusal| refusal.outcome)
}

async fn remove<H: PurchasingHarness>(
    harness: &H,
    id: PurchasePriceId,
) -> Result<(), RemovePurchasePriceOutcome> {
    let ports = RemovePurchasePricePorts {
        writes: harness.unit(),
    };
    let request = RemovePurchasePriceRequest {
        id,
        actor: an_actor(),
    };
    let removed = read(remove_purchase_price(ports, request).await, "the removal");
    removed.map_err(|refusal| refusal.outcome)
}

fn created(offer: OfferId, date: &str, amount: &Amount) -> (ChangeAction, Vec<FieldChange>) {
    (
        ChangeAction::Created,
        vec![
            FieldChange::created("offerId", json!(offer.to_string())),
            FieldChange::created("date", json!(date)),
            FieldChange::created("amount", journaled_amount(amount)),
        ],
    )
}

fn deleted(offer: OfferId, date: &str, amount: &Amount) -> (ChangeAction, Vec<FieldChange>) {
    (
        ChangeAction::Deleted,
        vec![
            FieldChange::deleted("offerId", json!(offer.to_string())),
            FieldChange::deleted("date", json!(date)),
            FieldChange::deleted("amount", journaled_amount(amount)),
        ],
    )
}

fn corrected(before: &Amount, after: &Amount) -> (ChangeAction, Vec<FieldChange>) {
    (
        ChangeAction::Changed,
        vec![FieldChange::changed(
            "amount",
            journaled_amount(before),
            journaled_amount(after),
        )],
    )
}

/// Keeps neither the row of a price nor an entry written through its stores when its work fails
/// after both.
pub async fn keeps_neither_the_price_nor_an_entry_when_the_work_fails_after_both<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 21).await;
    let price = kept.price(1).build();
    let failure = harness.a_failure();
    let failure_said = failure.to_string();
    let entries_before = harness.recorded().await.len();

    let unit = harness
        .unit()
        .run(
            &an_actor(),
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_purchase_price(&price).await?;
                entries.record(ObjectChange {
                    object_kind: "purchase-price".to_string(),
                    object_id: price.id().to_string(),
                    action: ChangeAction::Created,
                    fields: vec![FieldChange::created("date", json!("2025-11-12"))],
                });
                Err::<Outcome<()>, _>(failure)
            },
        )
        .await;

    match unit {
        Err(WriteFailure::Failed(e)) => assert_eq!(e.to_string(), failure_said),
        other => panic!("the unit did not fail with the failure of its work: {other:?}"),
    }
    assert_eq!(find(&harness, price.id()).await, None);
    assert_eq!(harness.recorded().await.len(), entries_before);
}

/// CPT-06.4 AC1, AC3: keeps the row of a price and the entry of each write together: added dated
/// 12 November then 2 October, the first corrected, then removed, and a second price for a date
/// that has one refused as a value.
pub async fn keeps_the_price_and_the_entry_of_each_write_together_added_corrected_removed<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 22).await;
    let ids = kept.price_ids(4);
    let [first, second, third] = [1, 2, 3].map(|n| price_id(22, n));

    let of_november = add(&harness, &ids, dated(&kept, "2025-11-12")).await;
    let of_october = add(
        &harness,
        &ids,
        AddPurchasePriceRequest {
            amount: eighty_four_fifty(),
            ..dated(&kept, "2025-10-02")
        },
    )
    .await;
    let again = add(&harness, &ids, dated(&kept, "2025-10-02")).await;
    let corrected_once = correct(&harness, first, ninety_two_twenty_five()).await;
    let corrected_the_same = correct(&harness, first, ninety_two_twenty_five()).await;
    let kept_meanwhile = prices_of(&harness, kept.offer).await;
    let removed = remove(&harness, first).await;
    let removed_again = remove(&harness, first).await;

    let november = || kept.price(1);
    let october = kept
        .price(2)
        .dated("2025-10-02")
        .of(eighty_four_fifty())
        .build();
    assert_eq!(of_november, Ok(november().build()));
    assert_eq!(of_october, Ok(october.clone()));
    assert_eq!(
        again.map_err(|refusal| refusal.outcome),
        Err(AddPurchasePriceOutcome::DateAlreadyPriced {
            date: day("2025-10-02")
        })
    );
    let november_corrected = november().of(ninety_two_twenty_five()).build();
    assert_eq!(
        corrected_once,
        Ok(PurchasePriceCorrection {
            price: november_corrected.clone(),
            changed_fields: vec![PurchasePriceField::Amount],
        })
    );
    assert_eq!(
        corrected_the_same,
        Ok(PurchasePriceCorrection {
            price: november_corrected,
            changed_fields: vec![],
        })
    );
    assert_eq!(kept_meanwhile.len(), 2);
    assert_eq!(
        (removed, removed_again),
        (
            Ok(()),
            Err(RemovePurchasePriceOutcome::UnknownPurchasePrice)
        )
    );
    assert_eq!(prices_of(&harness, kept.offer).await, [october]);
    assert_eq!(
        journaled(&harness, first).await,
        [
            created(kept.offer, "2025-11-12", &eighty_nine_euros()),
            corrected(&eighty_nine_euros(), &ninety_two_twenty_five()),
            deleted(kept.offer, "2025-11-12", &ninety_two_twenty_five()),
        ]
    );
    assert_eq!(
        journaled(&harness, second).await,
        [created(kept.offer, "2025-10-02", &eighty_four_fifty())]
    );
    // The refused addition took the third identifier, and journaled nothing.
    assert_eq!(journaled(&harness, third).await, []);
}

/// Deletes an offer with its prices: the entry of each price, from the latest to the earliest
/// whatever the order they were added in, then the one of the offer, and the prices of the other
/// offer stay.
pub async fn deletes_an_offer_with_its_prices_from_the_latest_then_the_offer_and_the_other_offer_keeps_its_own<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 23).await;
    let ids = kept.price_ids(4);
    let [first, second, third, fourth] = [1, 2, 3, 4].map(|n| price_id(23, n));
    let of_the_other = |date: &str| AddPurchasePriceRequest {
        offer_id: kept.other_offer,
        ..dated(&kept, date)
    };
    // Added in an order that is neither the one of their dates nor its reverse.
    for request in [
        of_the_other("2025-10-02"),
        AddPurchasePriceRequest {
            amount: eighty_four_fifty(),
            ..of_the_other("2025-11-12")
        },
        dated(&kept, "2025-11-12"),
        of_the_other("2024-12-25"),
    ] {
        add(&harness, &ids, request).await.ok();
    }

    let ports = DeleteOfferPorts {
        writes: harness.unit(),
        uses: harness.uses(),
    };
    let request = DeleteOfferRequest {
        id: kept.other_offer,
        actor: an_actor(),
    };
    let deletion = read(delete_offer(ports, request).await, "the deletion");

    assert_eq!(deletion.map_err(|refusal| refusal.outcome), Ok(()));
    assert_eq!(prices_of(&harness, kept.other_offer).await, []);
    assert_eq!(prices_of(&harness, kept.offer).await.len(), 1);
    let last_of = async |id| journaled(&harness, id).await.pop();
    assert_eq!(
        last_of(first).await,
        Some(deleted(
            kept.other_offer,
            "2025-10-02",
            &eighty_nine_euros()
        ))
    );
    assert_eq!(
        last_of(second).await,
        Some(deleted(
            kept.other_offer,
            "2025-11-12",
            &eighty_four_fifty()
        ))
    );
    assert_eq!(journaled(&harness, third).await.len(), 1);
    let objects = [first, second, fourth]
        .map(|id| id.to_string())
        .into_iter()
        .chain([kept.other_offer.to_string()])
        .collect::<Vec<_>>();
    let in_order = recorded_in_order(&harness, &objects).await;
    assert_eq!(
        in_order.get(in_order.len().saturating_sub(4)..),
        Some(
            &[
                second.to_string(),
                first.to_string(),
                fourth.to_string(),
                kept.other_offer.to_string()
            ][..]
        )
    );
}

/// Refuses an unknown offer as a value, the unit ending, and journals nothing.
pub async fn refuses_an_unknown_offer_as_a_value_and_journals_nothing<H: PurchasingHarness>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 24).await;
    let unknown: OfferId = id(0xb, 24, 9).into();

    let refused = add(
        &harness,
        &kept.price_ids(1),
        AddPurchasePriceRequest {
            offer_id: unknown,
            ..dated(&kept, "2025-11-12")
        },
    )
    .await;

    assert_eq!(
        refused,
        Err(Refusal {
            outcome: AddPurchasePriceOutcome::UnknownOffer,
            message: format!("no offer has the identifier {unknown}"),
        })
    );
    assert_eq!(journaled(&harness, price_id(24, 1)).await, []);
}

/// CPT-06.4 AC3: keeps exactly one of the prices added to an offer for one date at the same time,
/// and refuses the others as values, each naming the date.
pub async fn keeps_exactly_one_of_the_prices_added_to_an_offer_for_one_date_at_the_same_time<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 25).await;
    let ids = kept.price_ids(SAME_TIME_ADDITIONS);
    let requests = (0..SAME_TIME_ADDITIONS).map(|cents| AddPurchasePriceRequest {
        amount: Amount::of_cents(BigInt::from(cents)),
        ..dated(&kept, "2025-11-12")
    });

    let additions = join_all(requests.map(|request| add(&harness, &ids, request))).await;

    let refused = additions.iter().filter(|a| {
        a.as_ref().is_err_and(|refusal| {
            refusal.outcome
                == AddPurchasePriceOutcome::DateAlreadyPriced {
                    date: day("2025-11-12"),
                }
        })
    });
    assert_eq!(refused.count() as u128, SAME_TIME_ADDITIONS - 1);
    let read = prices_of(&harness, kept.offer).await;
    assert_eq!(read.len(), 1);
    let kept_price = read.first().cloned();
    assert!(
        kept_price
            .as_ref()
            .is_some_and(|price| additions.contains(&Ok(price.clone()))),
        "the price kept is not the one answered added: {additions:?}"
    );
    let price_ids: Vec<String> = (1..=SAME_TIME_ADDITIONS)
        .map(|n| price_id(25, n).to_string())
        .collect();
    let journaled_prices = recorded_in_order(&harness, &price_ids).await;
    assert_eq!(
        journaled_prices,
        kept_price
            .map(|price| price.id().to_string())
            .into_iter()
            .collect::<Vec<_>>()
    );
}

/// CPT-06.4 AC3: applies two corrections of one price made at the same time one after the other:
/// the two entries chain, and the price keeps the amount of the second.
pub async fn applies_two_corrections_of_one_price_made_at_the_same_time_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 26).await;
    let first = price_id(26, 1);
    add(&harness, &kept.price_ids(1), dated(&kept, "2025-11-12"))
        .await
        .ok();

    let (one, other) = join(
        correct(&harness, first, eighty_four_fifty()),
        correct(&harness, first, ninety_two_twenty_five()),
    )
    .await;

    assert!(one.is_ok() && other.is_ok(), "both corrected");
    let amount = find(&harness, first).await.map(|p| p.amount().clone());
    let corrections = journaled(&harness, first).await.split_off(1);
    let chained = |earlier: Amount, later: Amount| {
        (
            Some(later.clone()),
            vec![
                corrected(&eighty_nine_euros(), &earlier),
                corrected(&earlier, &later),
            ],
        )
    };
    let seen = (amount, corrections);
    assert!(
        seen == chained(eighty_four_fifty(), ninety_two_twenty_five())
            || seen == chained(ninety_two_twenty_five(), eighty_four_fifty()),
        "the entries do not chain: {seen:?}"
    );
}

/// CPT-15.6 AC1: reads every price of every offer in one read, whatever its offer and its date: a
/// price dated after today among them, which the supplier report leaves waiting, and nothing of a
/// price removed.
pub async fn reads_every_price_of_every_offer_in_one_read_those_dated_after_today_included<H>()
where
    H: PurchasingHarness,
    H::Unit: EveryPurchasePrice<Error = H::Error>,
{
    let harness = harness::<H>().await;
    let kept = offers_of_the_case(&harness, 0xe).await;
    let other = offers_of_the_case(&harness, 0xf).await;
    let of_the_offer = kept.price(1).dated("2026-03-01").build();
    let dated_after_today = kept.price(2).dated("2026-03-03").build();
    let of_the_other_offer = kept
        .price(3)
        .of_offer(kept.other_offer)
        .dated("2025-11-12")
        .of(eighty_four_fifty())
        .build();
    let of_another_article = other.price(1).dated("2026-03-02").build();
    let removed = other.price(2).dated("2026-02-02").build();
    add_all(
        &harness,
        &[
            dated_after_today.clone(),
            of_another_article.clone(),
            removed.clone(),
            of_the_offer.clone(),
            of_the_other_offer.clone(),
        ],
    )
    .await;
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_purchase_price(removed.id()).await?;
        Ok(())
    })
    .await;

    let every = read(harness.unit().every_purchase_price().await, "every price");

    let by_id = |prices: Vec<PurchasePrice>| -> HashMap<PurchasePriceId, PurchasePrice> {
        prices
            .into_iter()
            .map(|price| (price.id(), price))
            .collect()
    };
    assert_eq!(every.len(), 4, "{every:?}");
    assert_eq!(
        by_id(every),
        by_id(vec![
            of_the_offer,
            dated_after_today,
            of_the_other_offer,
            of_another_article
        ])
    );
}

/// The tests of every case of this suite for a harness: `purchase_prices_contract!(Harness,
/// #[test] with at_once)` or `purchase_prices_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! purchase_prices_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(purchase_prices; [$($form)*];
            keeps_a_price_finds_it_and_lists_it_among_the_prices_of_its_offer_alone,
            keeps_a_price_of_zero_the_first_day_of_2000_a_leap_day_and_forty_digits_read_back_exactly,
            replaces_the_amount_of_a_price_by_one_that_is_no_whole_number_its_date_and_offer_as_they_were,
            refuses_as_a_value_a_second_price_of_an_offer_for_a_date_that_has_one_and_goes_on_in_the_same_unit,
            fails_the_unit_of_a_price_added_under_an_identifier_a_price_has_and_keeps_the_first,
            removes_a_price_which_leaves_the_prices_of_its_offer_and_says_that_it_removed_none_the_second_time,
            finds_no_price_by_an_identifier_no_price_has_lists_none_and_says_that_it_replaced_and_removed_none,
            reads_the_offers_of_an_article_each_with_the_price_of_its_latest_date_whatever_the_order_kept,
            reads_the_current_price_on_the_day_asked_a_price_dated_the_day_after_waiting,
            reads_the_preferred_offer_of_every_article_with_its_supplier_its_current_price_and_the_count_of_its_offers,
            reads_the_preferred_offer_of_an_article_without_a_price_with_no_current_price,
            keeps_neither_the_price_nor_an_entry_when_the_work_fails_after_both,
            keeps_the_price_and_the_entry_of_each_write_together_added_corrected_removed,
            deletes_an_offer_with_its_prices_from_the_latest_then_the_offer_and_the_other_offer_keeps_its_own,
            refuses_an_unknown_offer_as_a_value_and_journals_nothing,
            keeps_exactly_one_of_the_prices_added_to_an_offer_for_one_date_at_the_same_time,
            applies_two_corrections_of_one_price_made_at_the_same_time_one_after_the_other,
        );
    };
}

/// The test of the read of every price for a harness whose unit reads it
/// (`EveryPurchasePrice`): `every_purchase_price_contract!(Harness, #[test] with at_once)`. Apart
/// from `purchase_prices_contract!` until the stores of the database read every price (CPT-15.8).
#[macro_export]
macro_rules! every_purchase_price_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(purchase_prices; [$($form)*];
            reads_every_price_of_every_offer_in_one_read_those_dated_after_today_included,
        );
    };
}
