//! The cases of the TypeScript's use cases of the purchase prices (removed in CPT-06.20), each
//! kept, run on the stores of Purchasing in memory, written through the in-memory write unit with a
//! fixed clock and given identifiers, today read from the time at the station a test fixes. The
//! time of these tests, an example: today is 2 March 2026 at the venue, 09:30 in Paris, one hour
//! ahead of UTC in March, so that a day read in UTC differs from the day of the venue for one hour.
//! Who writes is an example assistant, as the caller names it.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, InMemoryFailure, InMemoryWriteUnit, TheseIds, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeRecorder, EntryOutcome, FieldChange, WriteFailure,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal};
use comptoir_purchasing::testing::{
    InMemoryArticleUses, InMemoryPurchasing, a_purchase_price, a_supplier, an_article, an_offer,
    day,
};
use comptoir_purchasing::{
    AddPurchasePriceOutcome, AddPurchasePricePorts, AddPurchasePriceRequest, ArticleId,
    ChangeOfferOutcome, ChangeOfferPorts, ChangeOfferRequest, ChangedOffer,
    ChoosePreferredOfferPorts, ChoosePreferredOfferRequest, CorrectPurchasePriceOutcome,
    CorrectPurchasePricePorts, CorrectPurchasePriceRequest, DeleteOfferOutcome, DeleteOfferPorts,
    DeleteOfferRequest, ListOffersOfArticlePorts, ListPurchasePricesOfOfferPorts,
    ListPurchasePricesOutcome, ListedOffer, OfferChange, OfferId, OfferReading, PurchasePrice,
    PurchasePriceCorrection, PurchasePriceField, PurchasePriceId, PurchasePriceRepository,
    PurchasePricesOfOffer, RemovePurchasePriceOutcome, RemovePurchasePricePorts,
    RemovePurchasePriceRequest, SupplierId, add_purchase_price, change_offer,
    choose_preferred_offer, correct_purchase_price, delete_offer, list_offers_of_article,
    list_purchase_prices_of_offer, remove_purchase_price,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";
/// The example venue is in Paris, one hour ahead of UTC in March.
const PARIS_IN_WINTER: i32 = 1;
// One millisecond before midnight at the venue, then midnight: 23:00 in UTC, still 2 March there.
const LAST_INSTANT_OF_2_MARCH: &str = "2026-03-02T22:59:59.999Z";
const MIDNIGHT_OF_3_MARCH: &str = "2026-03-02T23:00:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

fn wholesaler_id() -> SupplierId {
    id(0xf1).into()
}

fn mill_id() -> SupplierId {
    id(0xf2).into()
}

fn offer() -> OfferId {
    id(0xb1).into()
}

fn other_offer() -> OfferId {
    id(0xb2).into()
}

fn unknown_id() -> Uuid {
    id(0xb9)
}

fn price_id(n: u128) -> PurchasePriceId {
    id(0xd0 | n).into()
}

fn first_price() -> PurchasePriceId {
    price_id(1)
}

fn second_price() -> PurchasePriceId {
    price_id(2)
}

fn third_price() -> PurchasePriceId {
    price_id(3)
}

fn fourth_price() -> PurchasePriceId {
    price_id(4)
}

fn entry_id(n: u128) -> Uuid {
    id(0xe0 | n)
}

/// Who writes in these tests: an example assistant, with the name it declared.
fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn eighty_nine_euros() -> Amount {
    Amount::of_cents(8900)
}

fn eighty_nine_euros_kept() -> Value {
    json!({ "numerator": "89", "denominator": "1" })
}

/// An amount with a denominator other than one, so that the two parts of an amount are told apart.
fn eighty_four_fifty() -> Amount {
    Amount::of_cents(8450)
}

fn eighty_four_fifty_kept() -> Value {
    json!({ "numerator": "169", "denominator": "2" })
}

/// The stores where the example flour has two offers without a price, the preferred one from the
/// example wholesaler and another from the example mill.
fn with_two_offers_of_the_flour() -> InMemoryPurchasing {
    InMemoryPurchasing::default()
        .holding_article(an_article().with_id(flour_id()).build())
        .holding_supplier(a_supplier().with_id(wholesaler_id()).build())
        .holding_supplier(
            a_supplier()
                .with_id(mill_id())
                .named("Moulin exemple")
                .build(),
        )
        .holding_offer(an_offer().with_id(offer()).preferred().build())
        .holding_offer(
            an_offer()
                .with_id(other_offer())
                .from_supplier(mill_id())
                .build(),
        )
}

/// The stores in memory, the prices, the offers and the change journal written as one unit. The
/// prices added get the identifiers d1 to d4; the entries get e1 to e12.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    ids: TheseIds,
    station_time: FixedStationTime,
}

type Failing<T, O> = Result<Result<T, Refusal<O>>, WriteFailure<InMemoryFailure>>;

impl Given {
    fn new() -> Self {
        Self::with(with_two_offers_of_the_flour())
    }

    fn with(stores: InMemoryPurchasing) -> Self {
        Self::at(stores, NOW)
    }

    /// The same, at another instant.
    fn at(stores: InMemoryPurchasing, now: &str) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(now))),
            Arc::new(TheseIds::new((1..=12).map(entry_id))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            ids: TheseIds::new((1..=4).map(price_id).map(Uuid::from)),
            station_time: FixedStationTime::at(time(now), PARIS_IN_WINTER),
        }
    }

    /// The station once the instant is another, with no write.
    fn moved_to(&self, now: &str) {
        self.station_time.set(time(now));
    }

    fn add_failing(
        &self,
        request: AddPurchasePriceRequest,
    ) -> Failing<PurchasePrice, AddPurchasePriceOutcome> {
        let ports = AddPurchasePricePorts {
            writes: &self.unit,
            ids: &self.ids,
            station_time: &self.station_time,
        };
        at_once(add_purchase_price(ports, request))
    }

    fn add(
        &self,
        request: AddPurchasePriceRequest,
    ) -> Result<PurchasePrice, Refusal<AddPurchasePriceOutcome>> {
        self.add_failing(request)
            .unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn correct_failing(
        &self,
        id: PurchasePriceId,
        amount: Amount,
    ) -> Failing<PurchasePriceCorrection, CorrectPurchasePriceOutcome> {
        let ports = CorrectPurchasePricePorts { writes: &self.unit };
        let request = CorrectPurchasePriceRequest {
            id,
            amount,
            actor: an_actor(),
        };
        at_once(correct_purchase_price(ports, request))
    }

    fn correct(
        &self,
        id: PurchasePriceId,
        amount: Amount,
    ) -> Result<PurchasePriceCorrection, Refusal<CorrectPurchasePriceOutcome>> {
        self.correct_failing(id, amount)
            .unwrap_or_else(|e| panic!("the correction: {e}"))
    }

    fn remove_failing(&self, id: PurchasePriceId) -> Failing<(), RemovePurchasePriceOutcome> {
        let ports = RemovePurchasePricePorts { writes: &self.unit };
        let request = RemovePurchasePriceRequest {
            id,
            actor: an_actor(),
        };
        at_once(remove_purchase_price(ports, request))
    }

    fn remove(&self, id: PurchasePriceId) -> Result<(), Refusal<RemovePurchasePriceOutcome>> {
        self.remove_failing(id)
            .unwrap_or_else(|e| panic!("the removal: {e}"))
    }

    fn delete_offer_failing(&self, id: OfferId) -> Failing<(), DeleteOfferOutcome> {
        let ports = DeleteOfferPorts {
            writes: &self.unit,
            uses: &InMemoryArticleUses::default(),
        };
        let request = DeleteOfferRequest {
            id,
            actor: an_actor(),
        };
        at_once(delete_offer(ports, request))
    }

    fn delete_offer(&self, id: OfferId) -> Result<(), Refusal<DeleteOfferOutcome>> {
        self.delete_offer_failing(id)
            .unwrap_or_else(|e| panic!("the deletion: {e}"))
    }

    fn change_pack_name(&self, id: OfferId) -> Result<ChangedOffer, Refusal<ChangeOfferOutcome>> {
        let ports = ChangeOfferPorts {
            writes: &self.unit,
            station_time: &self.station_time,
        };
        let request = ChangeOfferRequest {
            id,
            change: OfferChange {
                pack_name: Some(Some("sac".to_string())),
                ..OfferChange::default()
            },
            actor: an_actor(),
        };
        at_once(change_offer(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    /// The choice of the offer as the preferred one of the flour, then, once it is kept, the
    /// offers of the flour as they are now, as the TypeScript answers them with the choice.
    fn choose(&self, offer_id: OfferId) -> Vec<ListedOffer> {
        let ports = ChoosePreferredOfferPorts { writes: &self.unit };
        let request = ChoosePreferredOfferRequest {
            article_id: flour_id(),
            offer_id,
            actor: an_actor(),
        };
        at_once(choose_preferred_offer(ports, request))
            .unwrap_or_else(|e| panic!("the choice: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        self.offers_of_the_flour()
    }

    fn offers_of_the_flour(&self) -> Vec<ListedOffer> {
        let ports = ListOffersOfArticlePorts {
            articles: &self.unit,
            offers: &self.unit,
            station_time: &self.station_time,
        };
        at_once(list_offers_of_article(ports, flour_id()))
            .unwrap_or_else(|e| panic!("the list of the offers: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn list(
        &self,
        offer_id: OfferId,
    ) -> Result<PurchasePricesOfOffer, Refusal<ListPurchasePricesOutcome>> {
        let ports = ListPurchasePricesOfOfferPorts {
            offers: &self.unit,
            prices: &self.unit,
            station_time: &self.station_time,
        };
        at_once(list_purchase_prices_of_offer(ports, offer_id))
            .unwrap_or_else(|e| panic!("the list of the prices: {e}"))
    }

    fn listed(&self, offer_id: OfferId) -> PurchasePricesOfOffer {
        self.list(offer_id)
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    /// The prices of the offer the stores keep, as the units kept them, in the order kept.
    fn kept(&self, offer_id: OfferId) -> Vec<PurchasePrice> {
        let mut stores = self.unit.stores();
        at_once(stores.list_purchase_prices_of_offer(offer_id))
            .unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

/// The request that adds a price of 89,00 € to the offer, dated as given.
fn dated(date: &str) -> AddPurchasePriceRequest {
    AddPurchasePriceRequest {
        offer_id: offer(),
        date: day(date),
        amount: eighty_nine_euros(),
        actor: an_actor(),
    }
}

fn of_amount(amount: Amount, request: AddPurchasePriceRequest) -> AddPurchasePriceRequest {
    AddPurchasePriceRequest { amount, ..request }
}

fn of_offer(offer_id: OfferId, request: AddPurchasePriceRequest) -> AddPurchasePriceRequest {
    AddPurchasePriceRequest {
        offer_id,
        ..request
    }
}

/// What the journal keeps of each entry: who and what kind, the object, the action, the fields.
type Journaled = ((Actor, String), String, ChangeAction, Vec<FieldChange>);

fn journaled(entries: &[ChangeEntry]) -> Vec<Journaled> {
    entries
        .iter()
        .map(|e| {
            (
                (e.actor().clone(), e.object_kind().to_string()),
                e.object_id().to_string(),
                e.action(),
                e.fields().to_vec(),
            )
        })
        .collect()
}

fn as_a_purchase_price() -> (Actor, String) {
    (an_actor(), "purchase-price".to_string())
}

fn entry_of_a_deletion(
    price: PurchasePriceId,
    date: &str,
    amount: Value,
    offer_id: OfferId,
) -> Journaled {
    (
        as_a_purchase_price(),
        price.to_string(),
        ChangeAction::Deleted,
        vec![
            FieldChange::deleted("offerId", json!(offer_id.to_string())),
            FieldChange::deleted("date", json!(date)),
            FieldChange::deleted("amount", amount),
        ],
    )
}

fn price_of_the_offer(id: PurchasePriceId) -> comptoir_purchasing::testing::PurchasePriceBuilder {
    a_purchase_price().with_id(id).of_offer(offer())
}

/// The message of the fault a unit failed with, if it failed with one.
fn failed<T, O>(answer: Failing<T, O>) -> Option<String> {
    match answer {
        Err(WriteFailure::Failed(InMemoryFailure(message))) => Some(message),
        _ => None,
    }
}

// Adding a purchase price.

/// CPT-06.4 AC1.
#[test]
fn adds_to_an_offer_with_a_price_dated_12_november_one_dated_2_october_the_current_price_is_still_the_one_of_12_november_both_are_listed_the_latest_first_and_each_creation_is_journaled_with_the_value_of_every_field()
 {
    let given = Given::new();

    let of_november = given.add(dated("2025-11-12"));
    let of_october = given.add(of_amount(eighty_four_fifty(), dated("2025-10-02")));

    let november = price_of_the_offer(first_price()).build();
    let october = price_of_the_offer(second_price())
        .dated("2025-10-02")
        .of(eighty_four_fifty())
        .build();
    assert_eq!(of_november, Ok(november.clone()));
    assert_eq!(of_october, Ok(october.clone()));
    assert_eq!(
        given.list(offer()),
        Ok(PurchasePricesOfOffer {
            prices: vec![november.clone(), october],
            current_price: Some(november),
            today: day("2026-03-02"),
        })
    );
    let created = |price: PurchasePriceId, date: &str, amount: Value| {
        (
            as_a_purchase_price(),
            price.to_string(),
            ChangeAction::Created,
            vec![
                FieldChange::created("offerId", json!(offer().to_string())),
                FieldChange::created("date", json!(date)),
                FieldChange::created("amount", amount),
            ],
        )
    };
    assert_eq!(
        journaled(&given.entries()),
        [
            created(first_price(), "2025-11-12", eighty_nine_euros_kept()),
            created(second_price(), "2025-10-02", eighty_four_fifty_kept()),
        ]
    );
}

/// A row of the list: what it is, the dates added in their order, and the prices listed.
type Row = (
    &'static str,
    &'static [&'static str],
    Vec<(PurchasePriceId, &'static str)>,
);

/// CPT-06.4 AC1. The prices in memory are read in the order they were added: no row here adds the
/// latest first, and the second adds the latest neither first nor last, so that a list left in the
/// order of the additions, or a current price taken from an end of it, is seen.
#[test]
fn lists_the_prices_from_the_latest_to_the_earliest_the_first_of_them_the_current_price() {
    let rows: [Row; 2] = [
        (
            "the later price is added last",
            &["2025-10-02", "2025-11-12"],
            vec![
                (second_price(), "2025-11-12"),
                (first_price(), "2025-10-02"),
            ],
        ),
        (
            "the dates are added in an order that is neither theirs nor its reverse",
            &["2025-10-02", "2025-11-12", "2024-12-25"],
            vec![
                (second_price(), "2025-11-12"),
                (first_price(), "2025-10-02"),
                (third_price(), "2024-12-25"),
            ],
        ),
    ];
    for (what, added, from_the_latest) in rows {
        let given = Given::new();
        for date in added {
            given.add(dated(date)).ok();
        }

        let listed = given.listed(offer());

        let said: Vec<(PurchasePriceId, String)> = listed
            .prices
            .iter()
            .map(|price| (price.id(), price.date().to_string()))
            .collect();
        let expected: Vec<(PurchasePriceId, String)> = from_the_latest
            .iter()
            .map(|(id, date)| (*id, date.to_string()))
            .collect();
        assert_eq!(said, expected, "{what}");
        let current = listed.current_price.map(|p| (p.id(), *p.date()));
        assert_eq!(current, Some((second_price(), day("2025-11-12"))), "{what}");
    }
}

#[test]
fn refuses_to_list_the_prices_of_an_offer_no_one_has_the_identifier_of_which_is_not_an_offer_without_a_price()
 {
    let given = Given::new();

    assert_eq!(
        given.list(unknown_id().into()),
        Err(Refusal {
            outcome: ListPurchasePricesOutcome::UnknownOffer,
            message: format!("no offer has the identifier {}", unknown_id()),
        })
    );
    assert_eq!(
        given.list(other_offer()),
        Ok(PurchasePricesOfOffer {
            prices: vec![],
            current_price: None,
            today: day("2026-03-02"),
        })
    );
}

/// CPT-06.4 AC1.
#[test]
fn a_later_price_added_becomes_the_current_price_an_earlier_one_added_after_it_does_not_and_the_offers_of_the_article_are_read_each_with_its_current_price_none_for_an_offer_without_a_price()
 {
    let given = Given::new();
    given.add(dated("2025-10-02")).ok();
    given
        .add(of_amount(eighty_four_fifty(), dated("2025-11-12")))
        .ok();
    given.add(dated("2024-12-25")).ok();

    let listed = given.offers_of_the_flour();

    type Current = Option<(PurchasePriceId, CalendarDay, Amount)>;
    let current: Vec<(OfferId, Current)> = listed
        .into_iter()
        .map(|listed| {
            let price = listed
                .current_price
                .map(|p| (p.id(), *p.date(), p.amount().clone()));
            (listed.offer.id(), price)
        })
        .collect();
    assert_eq!(
        current,
        [
            (
                offer(),
                Some((second_price(), day("2025-11-12"), eighty_four_fifty()))
            ),
            (other_offer(), None),
        ]
    );
}

/// CPT-06.4 AC3.
#[test]
fn refuses_a_second_price_of_an_offer_for_a_date_that_has_one_names_the_date_keeps_the_first_and_journals_nothing_the_same_date_is_free_for_another_offer()
 {
    let given = Given::new();
    given.add(dated("2025-11-12")).ok();

    let second = given.add(of_amount(eighty_four_fifty(), dated("2025-11-12")));
    let of_the_other = given.add(of_offer(other_offer(), dated("2025-11-12")));

    assert_eq!(
        second,
        Err(Refusal {
            outcome: AddPurchasePriceOutcome::DateAlreadyPriced {
                date: day("2025-11-12")
            },
            message: "the offer already has a purchase price dated 2025-11-12: correct that price, or remove it first".to_string(),
        })
    );
    assert!(of_the_other.is_ok(), "{of_the_other:?}");
    assert_eq!(
        given.kept(offer()),
        [a_purchase_price().with_id(first_price()).build()]
    );
    let ids: Vec<String> = given
        .entries()
        .iter()
        .map(|e| e.object_id().to_string())
        .collect();
    assert_eq!(ids, [first_price().to_string(), third_price().to_string()]);
}

#[test]
fn takes_a_price_of_zero_the_one_of_a_free_sample_and_an_amount_no_cent_writes() {
    let given = Given::new();
    let a_third = Amount::of_euros(Ratio::of(1, 3));

    let free = given.add(of_amount(Amount::zero(), dated("2025-10-02")));
    let precise = given.add(of_amount(a_third.clone(), dated("2025-11-12")));

    let amount = |added: Result<PurchasePrice, _>| added.map(|price| price.amount().clone());
    assert_eq!(
        [amount(free), amount(precise)],
        [Ok(Amount::zero()), Ok(a_third)]
    );
}

/// One row per rule. Today is 2 March 2026 at the venue.
#[test]
fn refuses_each_rule_keeps_nothing_and_journals_nothing() {
    let refusal = |outcome, message: &str| Refusal {
        outcome,
        message: message.to_string(),
    };
    let rows = [
        (
            "an amount below zero",
            of_amount(Amount::of_cents(-1), dated("2025-11-12")),
            refusal(
                AddPurchasePriceOutcome::InvalidAmount,
                "the amount of a purchase price is zero or more, such as 89,00 €",
            ),
            Some(PurchasePriceField::Amount),
        ),
        (
            "a date before 2000",
            dated("1999-12-31"),
            refusal(
                AddPurchasePriceOutcome::InvalidDate,
                "the date of a purchase price is 2000-01-01 or later",
            ),
            Some(PurchasePriceField::Date),
        ),
        (
            "a date later than the day after today",
            dated("2026-03-04"),
            refusal(
                AddPurchasePriceOutcome::InvalidDate,
                "the date of a purchase price is 2026-03-03 at the latest: a price is entered once it applies",
            ),
            Some(PurchasePriceField::Date),
        ),
        (
            "an offer no one has the identifier of",
            of_offer(unknown_id().into(), dated("2025-11-12")),
            refusal(
                AddPurchasePriceOutcome::UnknownOffer,
                &format!("no offer has the identifier {}", unknown_id()),
            ),
            None,
        ),
    ];
    for (what, request, expected, field) in rows {
        let given = Given::new();
        let offer_id = request.offer_id;

        let added = given.add(request);

        assert_eq!(added, Err(expected), "{what}");
        assert_eq!(added.map_err(|r| r.outcome.field()), Err(field), "{what}");
        assert_eq!(given.kept(offer_id), [], "{what}");
        assert_eq!(given.entries(), [], "{what}");
    }
}

/// The day after the latest date accepted is refused, naming that latest date.
#[test]
fn reads_today_at_the_venue_from_the_time_at_the_station_the_day_after_is_the_latest_date_accepted()
{
    let rows = [
        (
            "one millisecond before midnight at the venue",
            LAST_INSTANT_OF_2_MARCH,
            "2026-03-03",
        ),
        (
            "at midnight at the venue, still 2 March in UTC",
            MIDNIGHT_OF_3_MARCH,
            "2026-03-04",
        ),
    ];
    for (when, instant, latest) in rows {
        let given = Given::at(with_two_offers_of_the_flour(), instant);
        let day_after_the_latest = day(latest).next().to_string();

        let of_the_latest = given.add(dated(latest));
        let of_the_day_after = given.add(dated(&day_after_the_latest));

        assert!(of_the_latest.is_ok(), "{when}: {of_the_latest:?}");
        assert_eq!(
            of_the_day_after,
            Err(Refusal {
                outcome: AddPurchasePriceOutcome::InvalidDate,
                message: format!(
                    "the date of a purchase price is {latest} at the latest: a price is entered once it applies"
                ),
            }),
            "{when}"
        );
    }
}

/// The journal refuses the entry of the creation, here the name of an assistant that declared
/// none, and the unit keeps neither the price nor any entry.
#[test]
fn keeps_no_price_when_the_journal_cannot_record_its_creation() {
    let given = Given::new();
    let nameless = Actor::Assistant {
        name: "  ".to_string(),
    };

    let adding = given.add_failing(AddPurchasePriceRequest {
        actor: nameless,
        ..dated("2025-11-12")
    });

    let Err(WriteFailure::Refused(refusal)) = adding else {
        panic!("the addition was not refused its entry: {adding:?}");
    };
    assert_eq!(refusal.outcome, EntryOutcome::EmptyText);
    assert_eq!(given.kept(offer()), []);
    assert_eq!(given.entries(), []);
}

// Correcting a purchase price.

/// CPT-06.4 AC3.
#[test]
fn corrects_the_amount_of_a_price_its_date_and_its_offer_as_they_were_the_list_follows_and_the_journal_holds_the_value_before_and_after()
 {
    let given = Given::new();
    given.add(dated("2025-11-12")).ok();

    let corrected = given.correct(first_price(), eighty_four_fifty());

    let price = price_of_the_offer(first_price())
        .of(eighty_four_fifty())
        .build();
    assert_eq!(
        corrected,
        Ok(PurchasePriceCorrection {
            price: price.clone(),
            changed_fields: vec![PurchasePriceField::Amount],
        })
    );
    let listed = given.listed(offer());
    assert_eq!(
        (listed.prices, listed.current_price),
        (vec![price.clone()], Some(price))
    );
    assert_eq!(
        journaled(&given.entries()).last(),
        Some(&(
            as_a_purchase_price(),
            first_price().to_string(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "amount",
                eighty_nine_euros_kept(),
                eighty_four_fifty_kept()
            )],
        ))
    );
}

#[test]
fn records_no_entry_for_a_correction_that_gives_the_amount_the_price_has_and_refuses_an_identifier_no_price_has_and_an_amount_below_zero()
 {
    let given = Given::new();
    given.add(dated("2025-11-12")).ok();

    let unchanged = given.correct(first_price(), Amount::of_euros(Ratio::of(178, 2)));
    let unknown = given.correct(unknown_id().into(), eighty_four_fifty());
    let refused = given.correct(first_price(), Amount::of_cents(-1));

    assert_eq!(
        unchanged.map(|correction| correction.changed_fields),
        Ok(vec![])
    );
    assert_eq!(
        unknown,
        Err(Refusal {
            outcome: CorrectPurchasePriceOutcome::UnknownPurchasePrice,
            message: format!("no purchase price has the identifier {}", unknown_id()),
        })
    );
    assert_eq!(
        refused,
        Err(Refusal {
            outcome: CorrectPurchasePriceOutcome::InvalidAmount,
            message: "the amount of a purchase price is zero or more, such as 89,00 €".to_string(),
        })
    );
    assert_eq!(
        CorrectPurchasePriceOutcome::InvalidAmount.field(),
        Some(PurchasePriceField::Amount)
    );
    assert_eq!(
        given.kept(offer()),
        [a_purchase_price().with_id(first_price()).build()]
    );
    assert_eq!(given.entries().len(), 1);
}

// Removing a purchase price.

/// CPT-06.4 AC3.
#[test]
fn removes_the_current_price_of_an_offer_the_list_follows_the_earlier_price_is_the_current_one_and_the_journal_holds_the_value_every_field_had()
 {
    let given = Given::new();
    given
        .add(of_amount(eighty_four_fifty(), dated("2025-11-12")))
        .ok();
    given.add(dated("2025-10-02")).ok();

    let removed = given.remove(first_price());

    let of_october = price_of_the_offer(second_price())
        .dated("2025-10-02")
        .build();
    assert_eq!(removed, Ok(()));
    assert_eq!(
        given.list(offer()),
        Ok(PurchasePricesOfOffer {
            prices: vec![of_october.clone()],
            current_price: Some(of_october),
            today: day("2026-03-02"),
        })
    );
    assert_eq!(
        journaled(&given.entries()).last(),
        Some(&entry_of_a_deletion(
            first_price(),
            "2025-11-12",
            eighty_four_fifty_kept(),
            offer()
        ))
    );
}

#[test]
fn refuses_an_identifier_no_price_has_also_the_one_of_a_price_removed_already_and_journals_nothing_more()
 {
    let given = Given::new();
    given.add(dated("2025-11-12")).ok();
    given.remove(first_price()).ok();

    let again = given.remove(first_price());

    assert_eq!(
        again,
        Err(Refusal {
            outcome: RemovePurchasePriceOutcome::UnknownPurchasePrice,
            message: format!("no purchase price has the identifier {}", first_price()),
        })
    );
    assert_eq!(given.entries().len(), 2);
}

// The prices of an offer that is deleted or changed.

/// AC3 of this ticket.
#[test]
fn are_deleted_with_their_offer_from_the_latest_to_the_earliest_whatever_the_order_they_were_added_in_each_with_its_entry_before_the_one_of_the_offer_and_the_prices_of_another_offer_stay()
 {
    let given = Given::new();
    given.add(dated("2025-10-02")).ok();
    // Added in an order that is neither the one of their dates nor its reverse.
    given.add(of_offer(other_offer(), dated("2025-10-02"))).ok();
    given
        .add(of_offer(
            other_offer(),
            of_amount(eighty_four_fifty(), dated("2025-11-12")),
        ))
        .ok();
    given.add(of_offer(other_offer(), dated("2024-12-25"))).ok();

    let deleted = given.delete_offer(other_offer());

    assert_eq!(deleted, Ok(()));
    assert_eq!(given.kept(other_offer()), []);
    assert_eq!(
        given.kept(offer()),
        [price_of_the_offer(first_price())
            .dated("2025-10-02")
            .build()]
    );
    let entries = given.entries();
    assert_eq!(
        journaled(&entries)[4..entries.len() - 1],
        [
            entry_of_a_deletion(
                third_price(),
                "2025-11-12",
                eighty_four_fifty_kept(),
                other_offer()
            ),
            entry_of_a_deletion(
                second_price(),
                "2025-10-02",
                eighty_nine_euros_kept(),
                other_offer()
            ),
            entry_of_a_deletion(
                fourth_price(),
                "2024-12-25",
                eighty_nine_euros_kept(),
                other_offer()
            ),
        ]
    );
    let last = entries.last().map(|e| {
        (
            e.object_kind().to_string(),
            e.object_id().to_string(),
            e.action(),
        )
    });
    assert_eq!(
        last,
        Some((
            "offer".to_string(),
            other_offer().to_string(),
            ChangeAction::Deleted
        ))
    );
    assert_eq!(entries.len(), 8);
}

#[test]
fn stay_and_the_offer_of_another_keeps_its_own_when_the_deletion_of_their_offer_is_refused_the_preferred_offer_of_an_article_that_has_another()
 {
    let given = Given::new();
    given.add(dated("2025-11-12")).ok();
    given.add(of_offer(other_offer(), dated("2025-11-12"))).ok();

    let refused = given.delete_offer(offer());
    let deleted = given.delete_offer(other_offer());

    assert_eq!(
        [
            refused.map_err(|r| r.outcome),
            deleted.map_err(|r| r.outcome)
        ],
        [Err(DeleteOfferOutcome::OfferIsPreferred), Ok(())]
    );
    assert_eq!(
        given.kept(offer()),
        [a_purchase_price().with_id(first_price()).build()]
    );
    assert_eq!(given.kept(other_offer()), []);
    let written: Vec<(String, ChangeAction)> = given
        .entries()
        .iter()
        .map(|e| (e.object_id().to_string(), e.action()))
        .collect();
    assert_eq!(
        written,
        [
            (first_price().to_string(), ChangeAction::Created),
            (second_price().to_string(), ChangeAction::Created),
            (second_price().to_string(), ChangeAction::Deleted),
            (other_offer().to_string(), ChangeAction::Deleted),
        ]
    );
}

#[test]
fn an_offer_whose_pack_is_changed_is_answered_with_its_current_price_the_latest_added_neither_first_nor_last()
 {
    let given = Given::new();
    given.add(dated("2025-10-02")).ok();
    given
        .add(of_amount(eighty_four_fifty(), dated("2025-11-12")))
        .ok();
    given.add(dated("2024-12-25")).ok();

    let changed = given.change_pack_name(offer());

    let current =
        changed.map(|changed| changed.current_price.map(|p| (p.id(), p.amount().clone())));
    assert_eq!(current, Ok(Some((second_price(), eighty_four_fifty()))));
}

// A price dated tomorrow (Q-908), one millisecond before midnight at the venue, then midnight.

/// The offer with four prices, the current one added neither first nor last, nor the one with the
/// latest date: 2 October, then 12 November, the current one until midnight, then 3 March,
/// tomorrow, which waits, then 25 December 2024. The station reads the last instant of 2 March at
/// the venue until it is moved to midnight.
fn given_a_price_waiting_for_tomorrow() -> Given {
    let given = Given::at(with_two_offers_of_the_flour(), LAST_INSTANT_OF_2_MARCH);
    given.add(dated("2025-10-02")).ok();
    given
        .add(of_amount(eighty_four_fifty(), dated("2025-11-12")))
        .ok();
    given.add(dated("2026-03-03")).ok();
    given.add(dated("2024-12-25")).ok();
    given
}

/// The current price of the offer as each use case that reads it answers it: the offers of the
/// article, the list of the prices of the offer, a change of the offer and the choice of the
/// preferred offer, then the offers as they are once it is kept.
fn current_prices_read(given: &Given) -> [Option<PurchasePriceId>; 4] {
    let current_of_the_first = |listed: Vec<ListedOffer>| {
        let first = listed.into_iter().next();
        first.and_then(|o| o.current_price).map(|p| p.id())
    };
    let listed = current_of_the_first(given.offers_of_the_flour());
    let of_the_offer = given.listed(offer()).current_price.map(|p| p.id());
    let changed = given
        .change_pack_name(offer())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let chosen = current_of_the_first(given.choose(offer()));
    [
        listed,
        of_the_offer,
        changed.current_price.map(|p| p.id()),
        chosen,
    ]
}

#[test]
fn is_not_the_current_price_today_the_price_of_the_latest_date_up_to_today_is_wherever_the_current_price_is_read()
 {
    let given = given_a_price_waiting_for_tomorrow();

    assert_eq!(current_prices_read(&given), [Some(second_price()); 4]);
}

#[test]
fn is_the_current_price_at_midnight_at_the_venue_without_a_write_wherever_the_current_price_is_read()
 {
    let given = given_a_price_waiting_for_tomorrow();

    given.moved_to(MIDNIGHT_OF_3_MARCH);

    assert_eq!(current_prices_read(&given), [Some(third_price()); 4]);
}

#[test]
fn is_listed_with_today_at_the_venue_which_a_screen_dates_a_new_price_with_2_march_until_midnight_in_paris_then_3_march()
 {
    let given = given_a_price_waiting_for_tomorrow();

    let before = given.listed(offer()).today;
    given.moved_to(MIDNIGHT_OF_3_MARCH);
    let after = given.listed(offer()).today;

    assert_eq!([before, after], [day("2026-03-02"), day("2026-03-03")]);
}

#[test]
fn is_listed_among_the_prices_of_the_offer_while_it_waits_the_first_of_them() {
    let given = given_a_price_waiting_for_tomorrow();

    let listed = given.listed(offer());

    let ids: Vec<PurchasePriceId> = listed.prices.iter().map(PurchasePrice::id).collect();
    assert_eq!(
        ids,
        [third_price(), second_price(), first_price(), fourth_price()]
    );
}

// A write of a purchase price that answers that it wrote nothing, although the price was just read
// in the unit.

/// The price is kept before the unit is composed, as the TypeScript adds it through the use case
/// first: the stores at fault answer that they neither replaced nor removed any price.
#[test]
fn throws_out_of_a_correction_out_of_a_removal_and_out_of_the_deletion_of_the_offer_whose_units_keep_nothing()
 {
    let kept = price_of_the_offer(first_price())
        .of_offer(other_offer())
        .build();
    let given = Given::with(
        with_two_offers_of_the_flour()
            .holding_purchase_price(kept.clone())
            .writing_nothing_of_purchase_prices(),
    );
    let not = |what: &str| {
        Some(format!(
            "the purchase price {}, read in the same unit, was not {what}",
            first_price()
        ))
    };

    let corrected = given.correct_failing(first_price(), eighty_four_fifty());
    let removed = given.remove_failing(first_price());
    let deleted = given.delete_offer_failing(other_offer());

    assert_eq!(failed(corrected), not("replaced"));
    assert_eq!(failed(removed), not("removed"));
    assert_eq!(failed(deleted), not("removed"));
    assert_eq!(given.kept(other_offer()), [kept]);
    assert!(
        at_once(given.unit.find_offer(other_offer()))
            .unwrap_or_else(|e| panic!("the read: {e}"))
            .is_some()
    );
    assert_eq!(given.entries(), []);
}
