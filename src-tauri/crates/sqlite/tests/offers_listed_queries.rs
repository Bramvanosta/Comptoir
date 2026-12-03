//! CPT-06.7 on SQLite: the offers of an article are listed, each with its current price, in as many
//! statements whatever the number of offers. The statements are counted by
//! `comptoir_sqlite::testing::statements`, this test alone in its binary.

// Shared with the other tests of the database, which use what this one does not.
#[allow(dead_code)]
mod support;

use comptoir_kernel::{Amount, Quantity, Unit};
use comptoir_purchasing::testing::contract::{
    PurchasingHarness, example_id, in_a_unit, station_time,
};
use comptoir_purchasing::testing::{a_purchase_price, a_supplier, an_article, an_offer};
use comptoir_purchasing::{
    ArticleId, ArticleRepository, ListOffersOfArticlePorts, OfferRepository,
    PurchasePriceRepository, SupplierRepository, list_offers_of_article,
};
use support::sqlite;

#[tokio::test]
async fn cpt_06_7_the_offers_of_an_article_with_their_current_prices_are_listed_in_as_many_statements_whether_it_has_one_offer_or_three()
 {
    let harness = sqlite().await;
    let supplier = a_supplier().with_id(example_id(0xf1).into()).build();
    let with_one: ArticleId = example_id(0xa1).into();
    let with_three: ArticleId = example_id(0xa3).into();
    // An example: the first article has one offer, the second three, each offer with a price.
    let offers = [(with_one, 1), (with_three, 3)];
    in_a_unit(&harness, async |stores| {
        stores.add_supplier(&supplier).await?;
        for (number, (article, count)) in offers.into_iter().enumerate() {
            let named = an_article()
                .with_id(article)
                .named(&format!("Farine exemple {number}"))
                .build();
            stores.add_article(&named).await?;
            for place in 0..count {
                let id = example_id(0xb0 + u128::try_from(number * 10 + place).expect("small"));
                let mut offer = an_offer()
                    .with_id(id.into())
                    .of_article(article)
                    .from_supplier(supplier.id())
                    .packed_by(Quantity::of(1, Unit::Kilogram))
                    .in_a_pack_named(&format!("sac {place}"));
                if place == 0 {
                    offer = offer.preferred();
                }
                stores.add_offer(&offer.build()).await?;
                let price = a_purchase_price()
                    .with_id(
                        example_id(0xd0 + u128::try_from(number * 10 + place).expect("small"))
                            .into(),
                    )
                    .of_offer(id.into())
                    .dated("2025-11-12")
                    .of(Amount::of_cents(890))
                    .build();
                stores.add_purchase_price(&price).await?;
            }
        }
        Ok(())
    })
    .await;
    let time = station_time();
    let asked = async |article: ArticleId| {
        let list = async || {
            let ports = ListOffersOfArticlePorts {
                articles: harness.unit(),
                offers: harness.unit(),
                station_time: &time,
            };
            let listed = list_offers_of_article(ports, article)
                .await
                .expect("the read");
            let listed = listed.unwrap_or_else(|refusal| panic!("{}", refusal.message));
            assert!(listed.iter().all(|offer| offer.current_price.is_some()));
            listed.len()
        };
        list().await;
        comptoir_sqlite::testing::statements::counted(list).await
    };

    let (one, asked_for_one) = asked(with_one).await;
    let (three, asked_for_three) = asked(with_three).await;

    assert_eq!((one, three), (1, 3), "the offers listed");
    assert!(asked_for_one > 0, "no statement was counted");
    assert_eq!(asked_for_three, asked_for_one, "the statements asked");
}
