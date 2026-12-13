//! The contract of the offers: their repository, their reads and what tells what uses an article
//! and a supplier (`offer-repository`), and the writes of an offer with their entries and the
//! deletions of what has offers (`journaled-offer-writes`). The cases that run units at the same
//! time start them together; a store of a database takes them one after the other, as its write
//! unit holds the lock of writing from its first statement.

use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure};
use comptoir_journal::{WriteUnit, journaled_quantity};
use comptoir_kernel::{Amount, BigInt, Quantity, Ratio, Refusal, Unit};
use futures_util::future::{join, join_all};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    PurchasingHarness, an_actor, example_id, in_a_unit, journaled, read, read_in_a_unit, recorder,
    station_time,
};
use crate::OfferDetails;
use crate::testing::{
    InMemoryArticleSales, OfferBuilder, a_purchase_price, a_supplier, a_variant, an_article,
    an_offer, day,
};
use crate::{
    AddOfferOutcome, AddOfferPorts, AddOfferRequest, AddPurchasePricePorts,
    AddPurchasePriceRequest, ArticleId, ArticleRepository, ArticleUse, ArticleUses,
    ArticlesByIdentifier, ArticlesKeptFromDeletion, ChangeOfferPorts, ChangeOfferRequest,
    ChoosePreferredOfferOutcome, ChoosePreferredOfferPorts, ChoosePreferredOfferRequest,
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, DeleteOfferOutcome,
    DeleteOfferPorts, DeleteOfferRequest, DeleteSupplierOutcome, DeleteSupplierPorts,
    DeleteSupplierRequest, MoveOfferPorts, MoveOfferRequest, Offer, OfferChange, OfferCounts,
    OfferId, OfferOfArticle, OfferOfSupplier, OfferReading, OfferRepository, PurchasePriceReading,
    PurchasePriceRepository, SupplierId, SupplierRepository, SupplierUses, Variant, VariantId,
    add_offer, add_purchase_price, change_offer, choose_preferred_offer, delete_article,
    delete_offer, delete_supplier, move_offer,
};

/// How many offers the case of the additions at the same time adds.
const SAME_TIME_ADDITIONS: u128 = 8;

/// The identifier of an example object of a case: its kind (`0xa` an article, `0xb` an offer,
/// `0xf` a supplier), the number of the case, then a number of its own.
fn id(kind: u128, case: u128, number: u128) -> Uuid {
    example_id(0x5_0000 | kind << 12 | case << 4 | number)
}

fn offer_id(case: u128, number: u128) -> OfferId {
    id(0xb, case, number).into()
}

/// The day the current prices are read for in these cases.
fn today() -> comptoir_kernel::CalendarDay {
    day("2026-03-02")
}

/// The article and the two suppliers of a case, kept: "Farine exemple <case>", "Grossiste exemple
/// <case>" and "Moulin exemple <case>".
struct Kept {
    case: u128,
    article: ArticleId,
    wholesaler: SupplierId,
    mill: SupplierId,
}

impl Kept {
    /// An offer of the case: of its article, from the wholesaler, numbered as the case says.
    fn offer(&self, number: u128) -> OfferBuilder {
        an_offer()
            .with_id(offer_id(self.case, number))
            .of_article(self.article)
            .from_supplier(self.wholesaler)
    }

    /// The identifiers of the offers the use cases of the case add, in order.
    fn offer_ids(&self, count: u128) -> TheseIds {
        TheseIds::new((1..=count).map(|n| id(0xb, self.case, n)))
    }
}

async fn article_and_suppliers<H: PurchasingHarness>(harness: &H, case: u128) -> Kept {
    let kept = Kept {
        case,
        article: id(0xa, case, 1).into(),
        wholesaler: id(0xf, case, 1).into(),
        mill: id(0xf, case, 2).into(),
    };
    let article = an_article()
        .with_id(kept.article)
        .named(&format!("Farine exemple {case}"))
        .build();
    let wholesaler = a_supplier()
        .with_id(kept.wholesaler)
        .named(&format!("Grossiste exemple {case}"))
        .build();
    let mill = a_supplier()
        .with_id(kept.mill)
        .named(&format!("Moulin exemple {case}"))
        .build();
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_article(&article).await?;
        stores.add_supplier(&wholesaler).await?;
        stores.add_supplier(&mill).await
    })
    .await;
    kept
}

async fn harness<H: PurchasingHarness>() -> H {
    H::new(recorder(IdsInOrder::default())).await
}

async fn add_all<H: PurchasingHarness>(harness: &H, offers: &[Offer]) {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        for offer in offers {
            stores.add_offer(offer).await?;
        }
        Ok(())
    })
    .await;
}

async fn find<H: PurchasingHarness>(harness: &H, id: OfferId) -> Option<Offer> {
    read(harness.unit().find_offer(id).await, "the offer")
}

/// The offers of the article as a unit reads them.
async fn kept_of<H: PurchasingHarness>(harness: &H, article: ArticleId) -> Vec<Offer> {
    read_in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.list_offers_of_article(article).await
    })
    .await
}

/// The identifier of each offer of the article and whether it is preferred, in the order of the
/// identifiers.
async fn preferences_of<H: PurchasingHarness>(
    harness: &H,
    article: ArticleId,
) -> Vec<(OfferId, bool)> {
    let mut kept: Vec<(OfferId, bool)> = kept_of(harness, article)
        .await
        .iter()
        .map(|offer| (offer.id(), offer.is_preferred()))
        .collect();
    kept.sort_by_key(|(id, _)| id.to_string());
    kept
}

async fn offers_of_article<H: PurchasingHarness>(
    harness: &H,
    article: ArticleId,
) -> Vec<OfferOfArticle> {
    let read_offers = harness.unit().offers_of_article(article, &today()).await;
    read(read_offers, "the offers of the article")
}

async fn uses_of<H: PurchasingHarness>(harness: &H, article: ArticleId) -> Vec<ArticleUse> {
    let uses = harness.uses();
    read_in_a_unit(harness, async |stores: &mut H::Stores| {
        uses.uses_of(stores, article).await
    })
    .await
}

async fn offers_of_supplier<H: PurchasingHarness>(
    harness: &H,
    supplier: SupplierId,
) -> Vec<OfferOfSupplier> {
    read_in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.offers_of_supplier(supplier).await
    })
    .await
}

fn supplier_name(name: &str) -> comptoir_kernel::Name {
    a_supplier().named(name).build().name().clone()
}

// The repository of the offers.

/// CPT-06.3 AC2: keeps an offer with a pack of 1 kg named "plaque", preferred, finds it by its
/// identifier and lists it with the name of its supplier.
pub async fn keeps_an_offer_preferred_in_a_named_pack_finds_it_and_lists_it_with_the_name_of_its_supplier<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 1).await;
    let plaque = kept.offer(1).in_a_pack_named("plaque").preferred().build();

    add_all(&harness, std::slice::from_ref(&plaque)).await;

    assert_eq!(find(&harness, plaque.id()).await.as_ref(), Some(&plaque));
    assert_eq!(
        kept_of(&harness, kept.article).await,
        std::slice::from_ref(&plaque)
    );
    assert_eq!(
        offers_of_article(&harness, kept.article).await,
        [OfferOfArticle {
            offer: plaque.clone(),
            supplier_name: supplier_name("Grossiste exemple 1"),
            current_price: None,
        }]
    );
    let read = kept_of(&harness, kept.article).await;
    let fields = read
        .first()
        .map(|o| (o.is_preferred(), o.pack().name(), o.pack().said()));
    assert_eq!(
        fields,
        Some((true, Some("plaque"), "plaque, 1 kg".to_string()))
    );
}

/// CPT-06.3 AC4: keeps a pack in every unit, pieces too, for an article dosed in grams, without a
/// name, and a size of forty digits above and below, read back exactly.
pub async fn keeps_a_pack_in_every_unit_without_a_name_and_a_size_of_forty_digits_read_back_exactly<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 2).await;
    let ten = BigInt::from(10);
    let forty_digits = Quantity::of(
        Ratio::of(ten.pow(40) - BigInt::from(1), ten.pow(39)),
        Unit::Piece,
    );
    let mut of_every_unit: Vec<Offer> = Unit::ALL
        .into_iter()
        .zip(0..)
        .map(|(unit, n)| kept.offer(n).packed_by(Quantity::of(12, unit)).build())
        .collect();
    of_every_unit.push(kept.offer(9).packed_by(forty_digits).build());

    add_all(&harness, &of_every_unit).await;

    for offer in &of_every_unit {
        assert_eq!(find(&harness, offer.id()).await.as_ref(), Some(offer));
    }
    let precise = find(&harness, offer_id(2, 9)).await;
    let read = precise.map(|o| {
        let value = o.pack().size().value().clone();
        (
            o.pack().name().map(str::to_string),
            value.numerator().to_string(),
            value.denominator().to_string(),
        )
    });
    assert_eq!(
        read,
        Some((None, "9".repeat(40), format!("1{}", "0".repeat(39))))
    );
    assert_eq!(
        kept_of(&harness, kept.article).await.len(),
        of_every_unit.len()
    );
}

/// CPT-06.3 AC3: replaces the preferred offer of an article by another, the earlier one first, and
/// both packs.
pub async fn replaces_the_preferred_offer_of_an_article_by_another_the_earlier_one_first_and_both_packs<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 3).await;
    let first = kept.offer(1).preferred().build();
    let second = kept
        .offer(2)
        .from_supplier(kept.mill)
        .in_a_pack_named("sac")
        .build();
    add_all(&harness, &[first.clone(), second.clone()]).await;
    let no_longer_preferred = kept.offer(1).build();
    let now_preferred = kept
        .offer(2)
        .from_supplier(kept.mill)
        .packed_by(Quantity::of(500, Unit::Gram))
        .preferred()
        .build();

    let replacements = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.replace_offer(&no_longer_preferred).await?,
            stores.replace_offer(&now_preferred).await?,
        ])
    })
    .await;

    assert_eq!(replacements, [true, true]);
    let mut read: Vec<(OfferId, bool, String)> = kept_of(&harness, kept.article)
        .await
        .iter()
        .map(|o| (o.id(), o.is_preferred(), o.pack().said()))
        .collect();
    read.sort_by_key(|(id, _, _)| id.to_string());
    assert_eq!(
        read,
        [
            (first.id(), false, "1 kg".to_string()),
            (second.id(), true, "500 g".to_string()),
        ]
    );
}

/// Replaces the pack size of an offer by one that is no whole number, 5/2 kg, read back exactly.
pub async fn replaces_the_pack_size_of_an_offer_by_one_that_is_no_whole_number_read_back_exactly<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 8).await;
    let two_and_a_half = Quantity::of(Ratio::of(5, 2), Unit::Kilogram);
    add_all(&harness, &[kept.offer(1).build()]).await;
    let replaced = kept.offer(1).packed_by(two_and_a_half).build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_offer(&replaced).await
    })
    .await;

    let read = find(&harness, offer_id(8, 1)).await;
    assert_eq!(read.as_ref(), Some(&replaced));
    assert_eq!(read.map(|o| o.pack().said()).as_deref(), Some("2,5 kg"));
}

/// Keeps the details of an offer, then replaces them, one removed, and reads them back as kept.
pub async fn keeps_the_details_of_an_offer_and_replaces_them_one_removed<H: PurchasingHarness>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 32).await;
    let detailed = kept
        .offer(1)
        .detailed(OfferDetails {
            brand: Some("Marque exemple".to_string()),
            range: Some("Inaya 65 %, pistoles".to_string()),
            label: Some("bio".to_string()),
            link: Some("https://epicerie-exemple.fr/inaya-65".to_string()),
            note: Some("Épuisé en décembre".to_string()),
        })
        .build();
    add_all(&harness, std::slice::from_ref(&detailed)).await;
    assert_eq!(
        find(&harness, offer_id(32, 1)).await.as_ref(),
        Some(&detailed)
    );
    let replaced = kept
        .offer(1)
        .detailed(OfferDetails {
            brand: Some("Autre marque exemple".to_string()),
            ..OfferDetails::default()
        })
        .build();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_offer(&replaced).await
    })
    .await;

    assert_eq!(
        find(&harness, offer_id(32, 1)).await.as_ref(),
        Some(&replaced)
    );
}

/// Finds no offer by an identifier no offer has, lists none for an article without one, and says
/// that it replaced and removed none.
pub async fn finds_no_offer_by_an_identifier_no_offer_has_lists_none_and_says_that_it_replaced_and_removed_none<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 4).await;
    let unknown = kept.offer(1).build();

    let outcomes = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.replace_offer(&unknown).await?,
            stores.remove_offer(unknown.id()).await?,
        ])
    })
    .await;

    assert_eq!(outcomes, [false, false]);
    assert_eq!(find(&harness, unknown.id()).await, None);
    assert_eq!(kept_of(&harness, kept.article).await, []);
    assert_eq!(offers_of_article(&harness, kept.article).await, []);
}

/// CPT-06.3 AC5: removes an offer, which leaves the offers of its article, and says that it removed
/// none the second time.
pub async fn removes_an_offer_which_leaves_the_offers_of_its_article_and_says_that_it_removed_none_the_second_time<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 5).await;
    let (staying, removed) = (kept.offer(1).preferred().build(), kept.offer(2).build());

    let removals = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_offer(&staying).await?;
        stores.add_offer(&removed).await?;
        Ok([
            stores.remove_offer(removed.id()).await?,
            stores.remove_offer(removed.id()).await?,
        ])
    })
    .await;

    assert_eq!(removals, [true, false]);
    assert_eq!(kept_of(&harness, kept.article).await, [staying]);
}

/// CPT-06.3 AC5: tells the offers that use an article, each by the name of its supplier and its
/// pack, none as an ingredient, and the offers of a supplier, each by the name of its article and
/// its pack, in the order of those names.
pub async fn tells_the_offers_that_use_an_article_and_the_offers_of_a_supplier_in_the_order_of_their_names<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 6).await;
    add_all(
        &harness,
        &[
            kept.offer(1)
                .from_supplier(kept.mill)
                .in_a_pack_named("sac")
                .preferred()
                .build(),
            kept.offer(2)
                .packed_by(Quantity::of(500, Unit::Gram))
                .build(),
            kept.offer(3)
                .packed_by(Quantity::of(Ratio::of(5, 2), Unit::Kilogram))
                .build(),
        ],
    )
    .await;
    let an_offer_use = |number, name: &str| ArticleUse::Offer {
        id: offer_id(6, number),
        name: name.to_string(),
    };
    let told_of = async |supplier| {
        let told = offers_of_supplier(&harness, supplier).await;
        let told = told.into_iter().map(|o| {
            let pack = o.pack.said();
            (o.offer_id, o.article_id, o.article_name, pack)
        });
        told.collect::<Vec<_>>()
    };
    let farine = || "Farine exemple 6".to_string();

    assert_eq!(
        uses_of(&harness, kept.article).await,
        [
            an_offer_use(3, "Grossiste exemple 6, 2,5 kg"),
            an_offer_use(2, "Grossiste exemple 6, 500 g"),
            an_offer_use(1, "Moulin exemple 6, sac, 1 kg"),
        ]
    );
    assert_eq!(
        told_of(kept.wholesaler).await,
        [
            (offer_id(6, 3), kept.article, farine(), "2,5 kg".to_string()),
            (offer_id(6, 2), kept.article, farine(), "500 g".to_string()),
        ]
    );
    assert_eq!(
        told_of(kept.mill).await,
        [(
            offer_id(6, 1),
            kept.article,
            farine(),
            "sac, 1 kg".to_string()
        )]
    );
    let uses = harness.uses();
    let as_an_ingredient = read_in_a_unit(&harness, async |stores: &mut H::Stores| {
        uses.uses_as_an_ingredient(stores, kept.article).await
    })
    .await;
    assert_eq!(as_an_ingredient, []);
    assert_eq!(uses_of(&harness, id(0xa, 6, 9).into()).await, []);
    assert_eq!(offers_of_supplier(&harness, id(0xf, 6, 9).into()).await, []);
}

/// Tells the offers of a supplier across two articles by the name of their article, then by their
/// pack, whatever the order they were kept in.
pub async fn tells_the_offers_of_a_supplier_across_two_articles_by_the_name_of_their_article_then_by_their_pack<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 9).await;
    let butter = an_article()
        .with_id(id(0xa, 9, 2).into())
        .named("Beurre exemple 9")
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&butter).await
    })
    .await;
    // Kept in an order that is neither the one told nor its reverse.
    add_all(
        &harness,
        &[
            kept.offer(1).in_a_pack_named("plaque").build(),
            kept.offer(2).in_a_pack_named("sac").build(),
            kept.offer(3)
                .of_article(butter.id())
                .in_a_pack_named("motte")
                .build(),
        ],
    )
    .await;

    let told = offers_of_supplier(&harness, kept.wholesaler).await;

    let told: Vec<(String, String)> = told
        .into_iter()
        .map(|o| (o.article_name, o.pack.said()))
        .collect();
    let named = |article: &str, pack: &str| (article.to_string(), pack.to_string());
    assert_eq!(
        told,
        [
            named("Beurre exemple 9", "motte, 1 kg"),
            named("Farine exemple 9", "plaque, 1 kg"),
            named("Farine exemple 9", "sac, 1 kg"),
        ]
    );
}

/// Tells the offers of a supplier that have the same article and the same pack in the order of
/// their identifiers, whatever the order they were kept in.
pub async fn tells_the_offers_of_a_supplier_of_one_article_and_one_pack_in_the_order_of_their_identifiers<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 7).await;
    let offers: Vec<Offer> = [3, 1, 2]
        .map(|n| kept.offer(n).in_a_pack_named("sac").build())
        .into();
    add_all(&harness, &offers).await;

    let told = offers_of_supplier(&harness, kept.wholesaler).await;

    let ids: Vec<OfferId> = told.iter().map(|o| o.offer_id).collect();
    assert_eq!(ids, [1, 2, 3].map(|n| offer_id(7, n)));
}

/// CPT-06.6 AC1: counts the offers of each supplier across its articles, and none for a supplier
/// without an offer.
pub async fn counts_the_offers_of_each_supplier_across_its_articles_and_none_for_a_supplier_without_an_offer<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 10).await;
    let butter = an_article()
        .with_id(id(0xa, 10, 2).into())
        .named("Beurre exemple 10")
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&butter).await
    })
    .await;
    add_all(
        &harness,
        &[
            kept.offer(1).preferred().build(),
            kept.offer(2).from_supplier(kept.mill).build(),
            kept.offer(3).of_article(butter.id()).preferred().build(),
            kept.offer(4)
                .of_article(butter.id())
                .in_a_pack_named("motte")
                .build(),
        ],
    )
    .await;

    let counts = read(
        harness.unit().offer_count_of_each_supplier().await,
        "the counts",
    );

    let unknown: SupplierId = id(0xf, 10, 9).into();
    assert_eq!(
        (
            counts.get(&kept.wholesaler),
            counts.get(&kept.mill),
            counts.contains_key(&unknown)
        ),
        (Some(&3), Some(&1), false)
    );
}

// The writes of an offer with their entries.

fn one_kilogram() -> Quantity {
    Quantity::of(1, Unit::Kilogram)
}

fn one_kilogram_kept() -> Value {
    journaled_quantity(Some(&one_kilogram()))
}

/// The addition of an offer of 1 kg of the article of the case, from the wholesaler, by the example
/// actor.
fn adding(kept: &Kept) -> AddOfferRequest {
    AddOfferRequest {
        article_id: kept.article,
        supplier_id: kept.wholesaler,
        pack_size: one_kilogram(),
        pack_name: None,
        actor: an_actor(),
        details: OfferDetails::default(),
        variant_id: None,
    }
}

fn named_pack(request: AddOfferRequest, name: &str) -> AddOfferRequest {
    AddOfferRequest {
        pack_name: Some(name.to_string()),
        ..request
    }
}

type Answered<T, O> = Result<T, O>;

async fn add<H: PurchasingHarness>(
    harness: &H,
    ids: &TheseIds,
    request: AddOfferRequest,
) -> Answered<OfferOfArticle, Refusal<AddOfferOutcome>> {
    let ports = AddOfferPorts {
        writes: harness.unit(),
        ids,
    };
    read(add_offer(ports, request).await, "the addition")
}

async fn choose<H: PurchasingHarness>(
    harness: &H,
    article_id: ArticleId,
    offer_id: OfferId,
) -> Answered<(), ChoosePreferredOfferOutcome> {
    let ports = ChoosePreferredOfferPorts {
        writes: harness.unit(),
    };
    let request = ChoosePreferredOfferRequest {
        article_id,
        offer_id,
        actor: an_actor(),
    };
    let chosen = read(choose_preferred_offer(ports, request).await, "the choice");
    chosen.map_err(|refusal| refusal.outcome)
}

async fn delete<H: PurchasingHarness>(
    harness: &H,
    id: OfferId,
) -> Answered<(), DeleteOfferOutcome> {
    let ports = DeleteOfferPorts {
        writes: harness.unit(),
        uses: harness.uses(),
    };
    let request = DeleteOfferRequest {
        id,
        actor: an_actor(),
    };
    let deleted = read(delete_offer(ports, request).await, "the deletion");
    deleted.map_err(|refusal| refusal.outcome)
}

/// The changes of the preference the journal keeps, each the offer, the value before and after, in
/// the order recorded.
async fn preferences_journaled<H: PurchasingHarness>(harness: &H) -> Vec<(String, Value, Value)> {
    let recorded = harness.recorded().await;
    let changed = recorded
        .into_iter()
        .filter(|r| r.entry.action() == ChangeAction::Changed);
    changed
        .flat_map(|r| {
            let id = r.entry.object_id().to_string();
            let preferences = r
                .entry
                .fields()
                .iter()
                .filter(|f| f.name() == "isPreferred");
            let values = preferences.map(|f| (f.before().cloned(), f.after().cloned()));
            values
                .map(|(before, after)| {
                    let value = |v: Option<Value>| v.unwrap_or(Value::Null);
                    (id.clone(), value(before), value(after))
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn preference(offer: OfferId, before: bool, after: bool) -> (String, Value, Value) {
    (offer.to_string(), json!(before), json!(after))
}

/// Keeps neither the row of an offer nor an entry written through its stores when its work fails
/// after both.
pub async fn keeps_neither_the_offer_nor_an_entry_when_the_work_fails_after_both<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 21).await;
    let offer = kept.offer(1).build();
    let failure = harness.a_failure();
    let failure_said = failure.to_string();
    let entries_before = harness.recorded().await.len();

    let unit = harness
        .unit()
        .run(
            &an_actor(),
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_offer(&offer).await?;
                entries.record(ObjectChange {
                    object_kind: "offer".to_string(),
                    object_id: offer.id().to_string(),
                    action: ChangeAction::Created,
                    fields: vec![FieldChange::created("isPreferred", json!(false))],
                });
                Err::<Outcome<()>, _>(failure)
            },
        )
        .await;

    match unit {
        Err(WriteFailure::Failed(e)) => assert_eq!(e.to_string(), failure_said),
        other => panic!("the unit did not fail with the failure of its work: {other:?}"),
    }
    assert_eq!(find(&harness, offer.id()).await, None);
    assert_eq!(harness.recorded().await.len(), entries_before);
}

/// CPT-06.3 AC2, AC3, AC5: keeps the row of an offer and the entry of each write together: added
/// with a pack of 1 kg named "plaque" as the preferred offer, its pack changed, another chosen,
/// then deleted.
pub async fn keeps_the_offer_and_the_entry_of_each_write_together_added_changed_chosen_deleted<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 22).await;
    let ids = kept.offer_ids(4);
    let (first, second) = (offer_id(22, 1), offer_id(22, 2));

    let added = add(&harness, &ids, named_pack(adding(&kept), "plaque")).await;
    let other = AddOfferRequest {
        supplier_id: kept.mill,
        ..adding(&kept)
    };
    let second_added = add(&harness, &ids, other).await;
    let ports = ChangeOfferPorts {
        writes: harness.unit(),
        station_time: &station_time(),
    };
    let request = ChangeOfferRequest {
        id: first,
        change: OfferChange {
            pack_name: Some(Some("grande plaque".to_string())),
            brand: Some(Some("Marque exemple".to_string())),
            ..OfferChange::default()
        },
        actor: an_actor(),
    };
    let repacked = read(change_offer(ports, request).await, "the change");
    let chosen = choose(&harness, kept.article, second).await;
    let deleted = delete(&harness, first).await;

    let plaque = kept.offer(1).in_a_pack_named("plaque").preferred().build();
    assert_eq!(
        added,
        Ok(OfferOfArticle {
            offer: plaque,
            supplier_name: supplier_name("Grossiste exemple 22"),
            current_price: None,
        })
    );
    assert!(
        second_added.is_ok() && repacked.is_ok(),
        "added and changed"
    );
    assert_eq!((chosen, deleted), (Ok(()), Ok(())));
    let now_preferred = kept.offer(2).from_supplier(kept.mill).preferred().build();
    assert_eq!(kept_of(&harness, kept.article).await, [now_preferred]);
    let article = json!(kept.article.to_string());
    let wholesaler = json!(kept.wholesaler.to_string());
    let changed_preference = |before: bool, after: bool| {
        (
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "isPreferred",
                json!(before),
                json!(after),
            )],
        )
    };
    assert_eq!(
        journaled(&harness, first).await,
        [
            (
                ChangeAction::Created,
                vec![
                    FieldChange::created("articleId", article.clone()),
                    FieldChange::created("supplierId", wholesaler.clone()),
                    FieldChange::created("packSize", one_kilogram_kept()),
                    FieldChange::created("packName", json!("plaque")),
                    FieldChange::created("isPreferred", json!(true)),
                    FieldChange::created("brand", Value::Null),
                    FieldChange::created("range", Value::Null),
                    FieldChange::created("label", Value::Null),
                    FieldChange::created("link", Value::Null),
                    FieldChange::created("note", Value::Null),
                ],
            ),
            (
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("packName", json!("plaque"), json!("grande plaque")),
                    FieldChange::changed("brand", Value::Null, json!("Marque exemple")),
                ],
            ),
            changed_preference(true, false),
            (
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("articleId", article),
                    FieldChange::deleted("supplierId", wholesaler),
                    FieldChange::deleted("packSize", one_kilogram_kept()),
                    FieldChange::deleted("packName", json!("grande plaque")),
                    FieldChange::deleted("isPreferred", json!(false)),
                    FieldChange::deleted("brand", json!("Marque exemple")),
                    FieldChange::deleted("range", Value::Null),
                    FieldChange::deleted("label", Value::Null),
                    FieldChange::deleted("link", Value::Null),
                    FieldChange::deleted("note", Value::Null),
                ],
            ),
        ]
    );
    let of_the_second = journaled(&harness, second).await;
    assert_eq!(
        of_the_second.get(1..),
        Some(&[changed_preference(false, true)][..])
    );
}

/// CPT-06.3 AC4: keeps an offer with a pack in pieces for an article dosed in grams without the
/// weight of a piece.
pub async fn keeps_an_offer_in_pieces_for_an_article_dosed_in_grams_without_the_weight_of_a_piece<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 23).await;
    let request = AddOfferRequest {
        pack_size: Quantity::of(12, Unit::Piece),
        ..adding(&kept)
    };

    let added = add(&harness, &kept.offer_ids(1), request).await;

    assert!(added.is_ok(), "the offer is added: {added:?}");
    let said: Vec<String> = kept_of(&harness, kept.article)
        .await
        .iter()
        .map(|o| o.pack().said())
        .collect();
    assert_eq!(said, ["12 pieces"]);
}

/// Refuses the preferred offer of an article that has other offers, an unknown article and an
/// unknown supplier as values, every unit ending, and journals nothing.
pub async fn refuses_the_preferred_offer_among_others_an_unknown_article_and_an_unknown_supplier_and_journals_nothing<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 24).await;
    let ids = kept.offer_ids(4);
    add(&harness, &ids, adding(&kept)).await.ok();
    add(&harness, &ids, named_pack(adding(&kept), "sac"))
        .await
        .ok();

    let deletion = delete(&harness, offer_id(24, 1)).await;
    let of_unknown_article = AddOfferRequest {
        article_id: id(0xa, 24, 9).into(),
        ..adding(&kept)
    };
    let of_unknown_supplier = AddOfferRequest {
        supplier_id: id(0xf, 24, 9).into(),
        ..adding(&kept)
    };
    let additions = [
        add(&harness, &ids, of_unknown_article).await,
        add(&harness, &ids, of_unknown_supplier).await,
    ];

    assert_eq!(deletion, Err(DeleteOfferOutcome::OfferIsPreferred));
    let outcomes = additions.map(|a| a.map(|_| ()).map_err(|refusal| refusal.outcome));
    assert_eq!(
        outcomes,
        [
            Err(AddOfferOutcome::UnknownArticle),
            Err(AddOfferOutcome::UnknownSupplier)
        ]
    );
    assert_eq!(kept_of(&harness, kept.article).await.len(), 2);
    assert_eq!(journaled(&harness, offer_id(24, 3)).await, []);
    assert_eq!(journaled(&harness, offer_id(24, 4)).await, []);
}

/// AC2 of CPT-06.15: keeps one preferred offer while the offers of an article are chosen in turn,
/// the one chosen each time (beyond the TypeScript).
pub async fn keeps_one_preferred_offer_while_the_offers_of_an_article_are_chosen_in_turn<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 25).await;
    let ids = kept.offer_ids(3);
    for name in ["plaque", "sac", "seau"] {
        add(&harness, &ids, named_pack(adding(&kept), name))
            .await
            .ok();
    }

    for number in [2, 3, 1, 3] {
        let chosen = offer_id(25, number);
        assert_eq!(choose(&harness, kept.article, chosen).await, Ok(()));
        let preferred: Vec<OfferId> = preferences_of(&harness, kept.article)
            .await
            .into_iter()
            .filter_map(|(id, is_preferred)| is_preferred.then_some(id))
            .collect();
        assert_eq!(preferred, [chosen], "after the choice of {number}");
    }
}

/// CPT-06.3 AC2: makes exactly one of the first offers added to an article at the same time its
/// preferred offer.
pub async fn makes_exactly_one_of_the_first_offers_added_to_an_article_at_the_same_time_its_preferred_offer<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 26).await;
    let ids = kept.offer_ids(SAME_TIME_ADDITIONS);
    let requests = (1..=SAME_TIME_ADDITIONS).map(|n| AddOfferRequest {
        pack_size: Quantity::of(BigInt::from(n), Unit::Kilogram),
        ..adding(&kept)
    });

    let additions = join_all(requests.map(|request| add(&harness, &ids, request))).await;

    assert!(additions.iter().all(Result::is_ok), "{additions:?}");
    let read = kept_of(&harness, kept.article).await;
    assert_eq!(read.len() as u128, SAME_TIME_ADDITIONS);
    assert_eq!(read.iter().filter(|o| o.is_preferred()).count(), 1);
    let answered_as_preferred = additions
        .iter()
        .filter(|a| a.as_ref().is_ok_and(|added| added.offer.is_preferred()))
        .count();
    assert_eq!(answered_as_preferred, 1);
}

/// CPT-06.3 AC3: ends with exactly one preferred offer when two offers are chosen at the same time,
/// and the entries of the journal chain.
pub async fn ends_with_exactly_one_preferred_offer_when_two_are_chosen_at_the_same_time_and_the_entries_chain<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 27).await;
    let ids = kept.offer_ids(3);
    for name in ["plaque", "sac", "seau"] {
        add(&harness, &ids, named_pack(adding(&kept), name))
            .await
            .ok();
    }
    let [first, second, third] = [1, 2, 3].map(|n| offer_id(27, n));

    let choices = join(
        choose(&harness, kept.article, second),
        choose(&harness, kept.article, third),
    )
    .await;

    assert_eq!(choices, (Ok(()), Ok(())));
    let preferred: Vec<OfferId> = preferences_of(&harness, kept.article)
        .await
        .into_iter()
        .filter_map(|(id, is_preferred)| is_preferred.then_some(id))
        .collect();
    let journaled = preferences_journaled(&harness).await;
    let chained = |earlier, later| {
        vec![
            preference(first, true, false),
            preference(earlier, false, true),
            preference(earlier, true, false),
            preference(later, false, true),
        ]
    };
    assert!(
        journaled == chained(second, third) || journaled == chained(third, second),
        "the entries do not chain: {journaled:?}"
    );
    let last = journaled.last().map(|(id, _, _)| id.clone());
    assert_eq!(
        preferred
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        last.into_iter().collect::<Vec<_>>()
    );
}

/// Applies a choice and the deletion of the offer chosen away made at the same time one after the
/// other: the offer deleted is never the preferred one of an article that has others.
pub async fn applies_a_choice_and_the_deletion_of_the_offer_chosen_away_at_the_same_time_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 28).await;
    let ids = kept.offer_ids(2);
    add(&harness, &ids, adding(&kept)).await.ok();
    add(&harness, &ids, named_pack(adding(&kept), "sac"))
        .await
        .ok();
    let (first, second) = (offer_id(28, 1), offer_id(28, 2));

    let (choice, deletion) = join(
        choose(&harness, kept.article, second),
        delete(&harness, first),
    )
    .await;

    let seen = (deletion, preferences_of(&harness, kept.article).await);
    assert!(
        // The choice, then the deletion of the offer that is no longer preferred.
        seen == (Ok(()), vec![(second, true)])
            // The deletion first, refused: the offer was still the preferred one among two.
            || seen
                == (
                    Err(DeleteOfferOutcome::OfferIsPreferred),
                    vec![(first, false), (second, true)]
                ),
        "neither order: {seen:?}"
    );
    assert_eq!(choice, Ok(()));
}

/// CPT-06.3 AC3, AC5: applies the choice of an offer and its deletion one after the other: the
/// offer chosen is kept as the preferred one and its deletion refused, or it is deleted and its
/// choice answered unknown, never an article whose only offer is not preferred. A case of a lock of
/// PostgreSQL there, started at the same time here.
pub async fn applies_the_choice_of_an_offer_and_its_deletion_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 29).await;
    let ids = kept.offer_ids(2);
    add(&harness, &ids, adding(&kept)).await.ok();
    add(&harness, &ids, named_pack(adding(&kept), "sac"))
        .await
        .ok();
    let (first, second) = (offer_id(29, 1), offer_id(29, 2));

    let (choice, deletion) = join(
        choose(&harness, kept.article, second),
        delete(&harness, second),
    )
    .await;

    let seen = (
        choice,
        deletion,
        preferences_of(&harness, kept.article).await,
        preferences_journaled(&harness).await,
    );
    let chosen_then_refused = (
        Ok(()),
        Err(DeleteOfferOutcome::OfferIsPreferred),
        vec![(first, false), (second, true)],
        vec![
            preference(first, true, false),
            preference(second, false, true),
        ],
    );
    let deleted_then_unknown = (
        Err(ChoosePreferredOfferOutcome::UnknownOffer),
        Ok(()),
        vec![(first, true)],
        vec![],
    );
    assert!(
        seen == chosen_then_refused || seen == deleted_then_unknown,
        "neither order: {seen:?}"
    );
}

/// CPT-06.3 AC2, AC5: applies the deletion of the only offer of an article and the addition of
/// another one after the other: the article keeps a preferred offer, the first with the deletion
/// refused, or the one added once the first is deleted. A case of a lock of PostgreSQL there,
/// started at the same time here.
pub async fn applies_the_deletion_of_the_only_offer_and_the_addition_of_another_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 30).await;
    let ids = kept.offer_ids(2);
    add(&harness, &ids, adding(&kept)).await.ok();
    let (first, second) = (offer_id(30, 1), offer_id(30, 2));

    let (addition, deletion) = join(
        add(&harness, &ids, named_pack(adding(&kept), "sac")),
        delete(&harness, first),
    )
    .await;

    assert!(addition.is_ok(), "the addition: {addition:?}");
    let seen = (deletion, preferences_of(&harness, kept.article).await);
    assert!(
        seen == (
            Err(DeleteOfferOutcome::OfferIsPreferred),
            vec![(first, true), (second, false)]
        ) || seen == (Ok(()), vec![(second, true)]),
        "neither order: {seen:?}"
    );
}

/// CPT-06.3 AC5: refuses to delete a supplier and an article that have an offer, naming it, and
/// deletes them once the offer is deleted, with its purchase prices.
pub async fn refuses_to_delete_a_supplier_and_an_article_that_have_an_offer_and_deletes_them_once_it_is_deleted_with_its_prices<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 31).await;
    let offer = offer_id(31, 1);
    add(
        &harness,
        &kept.offer_ids(1),
        named_pack(adding(&kept), "plaque"),
    )
    .await
    .ok();
    let price_ids = TheseIds::new([1, 2].map(|n| id(0xd, 31, n)));
    for date in ["2025-10-02", "2025-11-12"] {
        let ports = AddPurchasePricePorts {
            writes: harness.unit(),
            ids: &price_ids,
            station_time: &station_time(),
        };
        let request = AddPurchasePriceRequest {
            offer_id: offer,
            date: day(date),
            amount: Amount::of_cents(8900),
            actor: an_actor(),
        };
        read(add_purchase_price(ports, request).await, "the price").ok();
    }
    let delete_the_supplier = async |id| {
        let ports = DeleteSupplierPorts {
            writes: harness.unit(),
        };
        let request = DeleteSupplierRequest {
            id,
            actor: an_actor(),
        };
        read(delete_supplier(ports, request).await, "the deletion")
    };
    let delete_the_article = async || {
        let ports = DeleteArticlePorts {
            writes: harness.unit(),
            uses: harness.uses(),
            sales: &InMemoryArticleSales::default(),
        };
        let request = DeleteArticleRequest {
            id: kept.article,
            actor: an_actor(),
        };
        read(delete_article(ports, request).await, "the deletion")
    };

    let supplier_in_use = delete_the_supplier(kept.wholesaler).await;
    let article_in_use = delete_the_article().await;
    let supplier_without_an_offer = delete_the_supplier(kept.mill).await;
    let offer_deleted = delete(&harness, offer).await;
    let supplier_deleted = delete_the_supplier(kept.wholesaler).await;
    let article_deleted = delete_the_article().await;

    let plaque = kept.offer(1).in_a_pack_named("plaque").build();
    assert_eq!(
        supplier_in_use,
        Err(Refusal {
            outcome: DeleteSupplierOutcome::SupplierInUse {
                offers: vec![OfferOfSupplier {
                    offer_id: offer,
                    article_id: kept.article,
                    article_name: "Farine exemple 31".to_string(),
                    pack: plaque.pack().clone(),
                }],
            },
            message: "the supplier \"Grossiste exemple 31\" cannot be deleted: it is used by the offer \"Farine exemple 31, plaque, 1 kg\"".to_string(),
        })
    );
    assert_eq!(
        article_in_use,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleInUse {
                uses: vec![ArticleUse::Offer {
                    id: offer,
                    name: "Grossiste exemple 31, plaque, 1 kg".to_string(),
                }],
            },
            message: "the article \"Farine exemple 31\" cannot be deleted: it is used by the offer \"Grossiste exemple 31, plaque, 1 kg\"".to_string(),
        })
    );
    assert_eq!(
        (
            supplier_without_an_offer,
            offer_deleted,
            supplier_deleted,
            article_deleted
        ),
        (Ok(()), Ok(()), Ok(()), Ok(()))
    );
    let prices = read(
        harness.unit().purchase_prices_of_offer(offer).await,
        "the prices",
    );
    assert_eq!(prices, []);
}

// The variants of an article, kept beside its offers.

fn variant_id(case: u128, number: u128) -> VariantId {
    id(0x7, case, number).into()
}

/// The variants of the article as a unit reads them, by their name.
async fn variants_kept_of<H: PurchasingHarness>(harness: &H, article: ArticleId) -> Vec<Variant> {
    let mut kept = read_in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.list_variants_of_article(article).await
    })
    .await;
    kept.sort_by(|one, other| one.name().value().cmp(other.name().value()));
    kept
}

/// Keeps two variants of an article, one weighing a litre, finds one for a change, replaces it
/// renamed without its weight, removes the other, then says it removed none the second time; each
/// read, inside a unit and outside any, by article, by articles and every variant, sees the same.
pub async fn keeps_the_variants_of_an_article_replaces_one_and_removes_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 33).await;
    let seventy = a_variant()
        .with_id(variant_id(33, 1))
        .of_article(kept.article)
        .weighing_a_litre(Quantity::of(1300, Unit::Gram))
        .build();
    let sixty_four = a_variant()
        .with_id(variant_id(33, 2))
        .of_article(kept.article)
        .named("64 %")
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_variant(&seventy).await?;
        stores.add_variant(&sixty_four).await
    })
    .await;

    assert_eq!(
        variants_kept_of(&harness, kept.article).await,
        [sixty_four.clone(), seventy.clone()]
    );
    let read_outside = read(
        harness.unit().variants_of_article(kept.article).await,
        "the variants",
    );
    assert_eq!(read_outside.len(), 2);
    let by_articles = read(
        harness
            .unit()
            .find_variants_of_articles(&[kept.article])
            .await,
        "the variants of the articles",
    );
    assert_eq!(by_articles.len(), 2);
    let every = read(harness.unit().every_variant().await, "every variant");
    assert!(every.contains(&seventy) && every.contains(&sixty_four));

    let renamed = a_variant()
        .with_id(variant_id(33, 1))
        .of_article(kept.article)
        .named("72 %")
        .build();
    let (found, replaced, kept_from_deletion, removed, removed_again) =
        in_a_unit(&harness, async |stores: &mut H::Stores| {
            let found = stores.find_variant_for_change(seventy.id()).await?;
            let replaced = stores.replace_variant(&renamed).await?;
            let kept_from_deletion = stores
                .find_variants_of_articles_kept_from_deletion(&[kept.article])
                .await?;
            let removed = stores.remove_variant(sixty_four.id()).await?;
            let removed_again = stores.remove_variant(sixty_four.id()).await?;
            Ok((found, replaced, kept_from_deletion, removed, removed_again))
        })
        .await;

    assert_eq!(found, Some(seventy));
    assert!(replaced);
    assert_eq!(kept_from_deletion.len(), 2);
    assert!(removed);
    assert!(!removed_again);
    assert_eq!(variants_kept_of(&harness, kept.article).await, [renamed]);
}

/// Keeps an offer in a variant, the preferred offer of its variant and of its article, then
/// replaces it preferred in neither: each is read back as it was kept.
pub async fn keeps_the_variant_of_an_offer_and_whether_it_is_its_preferred_offer<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 34).await;
    let variant = a_variant()
        .with_id(variant_id(34, 1))
        .of_article(kept.article)
        .build();
    let offer = kept
        .offer(1)
        .preferred()
        .of_variant(variant.id(), true)
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_variant(&variant).await?;
        stores.add_offer(&offer).await
    })
    .await;

    let found = find(&harness, offer.id()).await;
    assert_eq!(
        found.as_ref().and_then(Offer::variant_id),
        Some(variant.id())
    );
    assert_eq!(found.map(|o| o.is_preferred_in_variant()), Some(true));

    let in_neither = kept.offer(1).of_variant(variant.id(), false).build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_offer(&in_neither).await
    })
    .await;
    assert_eq!(kept_of(&harness, kept.article).await, [in_neither]);
}

/// CPT-15.10 AC1: moves the offer that is not the preferred one of an article onto the variant of
/// another article that has no offer: it is kept there, its article and its variant written, the
/// preferred offer of that article and of its variant, its price following it, one entry holding
/// its article from and to; the article it left keeps its preferred offer alone.
pub async fn moves_an_offer_onto_the_variant_of_another_article_its_price_following_it_with_one_entry<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 35).await;
    let there: ArticleId = id(0xa, 35, 2).into();
    let article = an_article()
        .with_id(there)
        .named("Farine exemple 35 bis")
        .build();
    let variant = a_variant()
        .with_id(variant_id(35, 1))
        .of_article(there)
        .build();
    let preferred = kept.offer(1).preferred().build();
    let moving = kept.offer(2).from_supplier(kept.mill).build();
    let price = a_purchase_price()
        .with_id(id(0xd, 35, 1).into())
        .of_offer(moving.id())
        .build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&article).await?;
        stores.add_variant(&variant).await?;
        stores.add_offer(&preferred).await?;
        stores.add_offer(&moving).await?;
        stores.add_purchase_price(&price).await
    })
    .await;

    let ports = MoveOfferPorts {
        writes: harness.unit(),
        pins: harness.uses(),
    };
    let request = MoveOfferRequest {
        offer_id: moving.id(),
        article_id: there,
        variant_id: Some(variant.id()),
        actor: an_actor(),
    };
    let moved = read(move_offer(ports, request).await, "the move");

    let found = find(&harness, moving.id()).await;
    assert_eq!(moved.as_ref().ok(), found.as_ref());
    let found = found.unwrap_or_else(|| panic!("the offer moved is kept"));
    assert_eq!(found.article_id(), there);
    assert_eq!(found.variant_id(), Some(variant.id()));
    assert!(found.is_preferred() && found.is_preferred_in_variant());
    assert_eq!(kept_of(&harness, there).await, [found]);
    assert_eq!(kept_of(&harness, kept.article).await, [preferred]);
    let prices = harness.unit().purchase_prices_of_offer(moving.id()).await;
    assert_eq!(read(prices, "the prices of the offer"), [price]);
    let entries = journaled(&harness, moving.id()).await;
    let moved_from = FieldChange::changed(
        "articleId",
        json!(kept.article.to_string()),
        json!(there.to_string()),
    );
    let [(action, fields)] = entries.as_slice() else {
        panic!("one entry of the offer: {entries:?}");
    };
    assert_eq!(*action, ChangeAction::Changed);
    assert!(fields.contains(&moved_from), "{fields:?}");
}

/// CPT-15.10 AC1: replaces the article and the variant of an offer alone, then puts them back:
/// each replacement is read back as it was kept, by its identifier and among the offers of each
/// article.
pub async fn replaces_the_article_and_the_variant_of_an_offer_and_puts_them_back<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let kept = article_and_suppliers(&harness, 36).await;
    let there: ArticleId = id(0xa, 36, 2).into();
    let article = an_article()
        .with_id(there)
        .named("Farine exemple 36 bis")
        .build();
    let variant = a_variant()
        .with_id(variant_id(36, 1))
        .of_article(there)
        .build();
    let offer = kept.offer(1).preferred().build();
    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&article).await?;
        stores.add_variant(&variant).await?;
        stores.add_offer(&offer).await
    })
    .await;

    let elsewhere = kept
        .offer(1)
        .of_article(there)
        .preferred()
        .of_variant(variant.id(), true)
        .build();
    let replaced = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_offer(&elsewhere).await
    })
    .await;
    assert!(replaced);
    assert_eq!(find(&harness, offer.id()).await.as_ref(), Some(&elsewhere));
    assert_eq!(kept_of(&harness, there).await, [elsewhere]);
    assert_eq!(kept_of(&harness, kept.article).await, []);

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.replace_offer(&offer).await
    })
    .await;
    assert_eq!(kept_of(&harness, kept.article).await, [offer]);
    assert_eq!(kept_of(&harness, there).await, []);
}

/// The tests of every case of this suite for a harness: `offers_contract!(Harness, #[test] with
/// at_once)` or `offers_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! offers_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(offers; [$($form)*];
            keeps_an_offer_preferred_in_a_named_pack_finds_it_and_lists_it_with_the_name_of_its_supplier,
            keeps_a_pack_in_every_unit_without_a_name_and_a_size_of_forty_digits_read_back_exactly,
            replaces_the_preferred_offer_of_an_article_by_another_the_earlier_one_first_and_both_packs,
            replaces_the_pack_size_of_an_offer_by_one_that_is_no_whole_number_read_back_exactly,
            keeps_the_details_of_an_offer_and_replaces_them_one_removed,
            finds_no_offer_by_an_identifier_no_offer_has_lists_none_and_says_that_it_replaced_and_removed_none,
            removes_an_offer_which_leaves_the_offers_of_its_article_and_says_that_it_removed_none_the_second_time,
            tells_the_offers_that_use_an_article_and_the_offers_of_a_supplier_in_the_order_of_their_names,
            tells_the_offers_of_a_supplier_across_two_articles_by_the_name_of_their_article_then_by_their_pack,
            tells_the_offers_of_a_supplier_of_one_article_and_one_pack_in_the_order_of_their_identifiers,
            counts_the_offers_of_each_supplier_across_its_articles_and_none_for_a_supplier_without_an_offer,
            keeps_neither_the_offer_nor_an_entry_when_the_work_fails_after_both,
            keeps_the_offer_and_the_entry_of_each_write_together_added_changed_chosen_deleted,
            keeps_an_offer_in_pieces_for_an_article_dosed_in_grams_without_the_weight_of_a_piece,
            refuses_the_preferred_offer_among_others_an_unknown_article_and_an_unknown_supplier_and_journals_nothing,
            keeps_one_preferred_offer_while_the_offers_of_an_article_are_chosen_in_turn,
            makes_exactly_one_of_the_first_offers_added_to_an_article_at_the_same_time_its_preferred_offer,
            ends_with_exactly_one_preferred_offer_when_two_are_chosen_at_the_same_time_and_the_entries_chain,
            applies_a_choice_and_the_deletion_of_the_offer_chosen_away_at_the_same_time_one_after_the_other,
            applies_the_choice_of_an_offer_and_its_deletion_one_after_the_other,
            applies_the_deletion_of_the_only_offer_and_the_addition_of_another_one_after_the_other,
            refuses_to_delete_a_supplier_and_an_article_that_have_an_offer_and_deletes_them_once_it_is_deleted_with_its_prices,
            keeps_the_variants_of_an_article_replaces_one_and_removes_the_other,
            keeps_the_variant_of_an_offer_and_whether_it_is_its_preferred_offer,
            moves_an_offer_onto_the_variant_of_another_article_its_price_following_it_with_one_entry,
            replaces_the_article_and_the_variant_of_an_offer_and_puts_them_back,
        );
    };
}
