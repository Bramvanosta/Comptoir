//! The sales of Profitability on SQLite, with their VAT rate of their own and their packaging
//! (CPT-13.7 AC1, AC2): the contract suite of the sales
//! (`comptoir_profitability::testing::contract::sales`), each case on a database of its own, then
//! what holds on SQLite alone: how a sale and its packaging are kept; the rows the tables refuse,
//! their foreign keys among them; a row the domain refuses, whose read fails. Examples of a
//! fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteUnit,
};
use comptoir_kernel::{Amount, Ratio, Unit};
use comptoir_profitability::testing::{a_channel, a_sale};
use comptoir_profitability::{
    ArticleToSell, ArticleTypeToSell, ChannelRepository, Product, ProductToSell, RecipeToSell,
    SALE_OBJECT_KIND, SaleReading, SaleRepository,
};
use comptoir_sqlite::{SqliteReadUnit, SqliteStores};
use serde_json::json;
use support::{
    ProfitabilityOnSqlite as Sqlite, insert_past_the_checks, keep_product,
    profitability_on_sqlite as sqlite, refused_with,
};

mod contract {
    use super::support::ProfitabilityOnSqlite;

    comptoir_profitability::sales_contract!(ProfitabilityOnSqlite, #[tokio::test] async);
}

const CHANNEL: &str = "00000000-0000-4000-8000-000000000c01";
const TART: &str = "00000000-0000-4000-8000-000000000e91";
const LEMONADE: &str = "00000000-0000-4000-8000-000000000a91";
const BOX: &str = "00000000-0000-4000-8000-000000000a92";
const A_SALE: &str = "00000000-0000-4000-8000-000000005a91";
const ANOTHER_SALE: &str = "00000000-0000-4000-8000-000000005a92";
const A_PACKAGING: &str = "00000000-0000-4000-8000-00000000ba91";
const ANOTHER_PACKAGING: &str = "00000000-0000-4000-8000-00000000ba92";

fn uuid(text: &str) -> uuid::Uuid {
    uuid::Uuid::parse_str(text).expect("an identifier")
}

/// A database holding the example channel (`a_channel()`, under `CHANNEL`), the tart, the lemonade
/// resold as it is and the box, packaging.
async fn with_a_channel_and_its_products() -> Sqlite {
    let harness = sqlite().await;
    let products = [
        ProductToSell::Recipe(RecipeToSell {
            id: uuid(TART).into(),
            name: "Tartelette exemple".to_string(),
            yield_unit: Unit::Piece,
        }),
        ProductToSell::Article(ArticleToSell {
            id: uuid(LEMONADE).into(),
            name: "Limonade exemple".to_string(),
            article_type: ArticleTypeToSell::ResoldAsItIs,
            unit: Unit::Piece,
        }),
        ProductToSell::Article(ArticleToSell {
            id: uuid(BOX).into(),
            name: "Boîte exemple".to_string(),
            article_type: ArticleTypeToSell::Packaging,
            unit: Unit::Piece,
        }),
    ];
    for product in &products {
        keep_product(&harness.database, product).await;
    }
    let channel = a_channel().build();
    assert_eq!(channel.id().to_string(), CHANNEL);
    in_a_unit(&harness, async |stores: &mut SqliteStores| {
        stores.add_channel(&channel).await.map(|_| ())
    })
    .await;
    harness
}

/// Runs a write of the stores in a unit that commits it with an example entry.
async fn in_a_unit(
    harness: &Sqlite,
    work: impl AsyncFnOnce(&mut SqliteStores) -> Result<(), sqlx::Error>,
) {
    let actor = Actor::Person;
    let unit = harness.unit.run(
        &actor,
        async |stores: &mut SqliteStores, entries: &mut Entries| {
            work(stores).await?;
            entries.record(ObjectChange {
                object_kind: SALE_OBJECT_KIND.to_string(),
                object_id: A_SALE.to_string(),
                action: ChangeAction::Changed,
                fields: vec![FieldChange::changed("example", json!(0), json!(1))],
            });
            Ok(Outcome::Commit(()))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"));
}

/// A sale is kept each value in its column: the product in the column of its kind, the other null,
/// the price and the rate as the two whole numbers of an exact ratio, the rate null when it has
/// none; each packaging its article, its position from 1 in the order it was added and its
/// quantity per piece.
#[tokio::test]
async fn keeps_the_product_in_the_column_of_its_kind_the_price_the_rate_and_the_packaging_in_their_order()
 {
    let harness = with_a_channel_and_its_products().await;
    let tart = a_sale()
        .with_id(uuid(A_SALE).into())
        .of(Product::Recipe(uuid(TART).into()))
        .at(Amount::of_cents(690))
        .with_vat_rate(Ratio::of(11, 2))
        .packed_in(
            uuid(ANOTHER_PACKAGING).into(),
            uuid(BOX).into(),
            Ratio::of(1, 1),
        )
        .packed_in(
            uuid(A_PACKAGING).into(),
            uuid(LEMONADE).into(),
            Ratio::of(1, 2),
        )
        .build();
    let lemonade = a_sale()
        .with_id(uuid(ANOTHER_SALE).into())
        .of(Product::Article(uuid(LEMONADE).into()))
        .at(Amount::of_cents(300))
        .build();
    in_a_unit(&harness, async |stores: &mut SqliteStores| {
        stores.add_sale(&tart).await?;
        stores.add_sale(&lemonade).await.map(|_| ())
    })
    .await;

    type SaleRow = (
        String,
        Option<String>,
        Option<String>,
        String,
        String,
        Option<String>,
        Option<String>,
    );
    let sales: Vec<SaleRow> = sqlx::query_as(
        "SELECT id, recipe_id, article_id, price_numerator, price_denominator, \
         vat_rate_numerator, vat_rate_denominator FROM sale ORDER BY id",
    )
    .fetch_all(harness.database.pool())
    .await
    .expect("the sales");
    let packaging: Vec<(String, String, i64, String, String)> = sqlx::query_as(
        "SELECT id, article_id, position, quantity_per_piece_numerator, \
         quantity_per_piece_denominator FROM sale_packaging WHERE sale_id = ? ORDER BY id",
    )
    .bind(A_SALE)
    .fetch_all(harness.database.pool())
    .await
    .expect("the packaging");

    let text = |text: &str| text.to_string();
    assert_eq!(
        sales,
        [
            (
                text(A_SALE),
                Some(text(TART)),
                None,
                text("69"),
                text("10"),
                Some(text("11")),
                Some(text("2"))
            ),
            (
                text(ANOTHER_SALE),
                None,
                Some(text(LEMONADE)),
                text("3"),
                text("1"),
                None,
                None
            ),
        ]
    );
    assert_eq!(
        packaging,
        [
            (text(A_PACKAGING), text(LEMONADE), 2, text("1"), text("2")),
            (text(ANOTHER_PACKAGING), text(BOX), 1, text("1"), text("1")),
        ]
    );
    let reading = SqliteReadUnit::new(harness.database.pool().clone());
    let channel = a_channel().build().id();
    assert_eq!(
        reading.sales_on_channel(channel).await.expect("the read"),
        harness
            .unit
            .sales_on_channel(channel)
            .await
            .expect("the sales")
    );
}

/// A sale written past the application, its packaging apart: what it is, its identifier, its
/// channel, its recipe, its article, its price, its rate, and the constraint that refuses it.
struct RefusedSale<'a> {
    what: &'a str,
    id: &'a str,
    channel: &'a str,
    recipe: Option<&'a str>,
    article: Option<&'a str>,
    price: [&'a str; 2],
    vat_rate: [Option<&'a str>; 2],
    refused_by: &'a str,
}

const A_TART_SALE: RefusedSale<'static> = RefusedSale {
    what: "the tart at 6,90 €",
    id: A_SALE,
    channel: CHANNEL,
    recipe: Some(TART),
    article: None,
    price: ["69", "10"],
    vat_rate: [None, None],
    refused_by: "",
};

async fn insert_sale(harness: &Sqlite, sale: &RefusedSale<'_>) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sale (id, channel_id, recipe_id, article_id, price_numerator, \
         price_denominator, vat_rate_numerator, vat_rate_denominator) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(sale.id)
    .bind(sale.channel)
    .bind(sale.recipe)
    .bind(sale.article)
    .bind(sale.price[0])
    .bind(sale.price[1])
    .bind(sale.vat_rate[0])
    .bind(sale.vat_rate[1])
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// A packaging written past the application: what it is, its sale, its article, its position, its
/// quantity per piece, and what refuses it.
type RefusedPackaging<'a> = (&'a str, &'a str, &'a str, i64, [&'a str; 2], &'a str);

async fn insert_packaging(
    harness: &Sqlite,
    id: &str,
    sale: &str,
    article: &str,
    position: i64,
    quantity: [&str; 2],
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO sale_packaging (id, sale_id, article_id, position, \
         quantity_per_piece_numerator, quantity_per_piece_denominator) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(sale)
    .bind(article)
    .bind(position)
    .bind(quantity[0])
    .bind(quantity[1])
    .execute(harness.database.pool())
    .await
    .map(|_| ())
}

/// AC2: what the domain refuses of a sale and of its packaging, written past the application, the
/// tables refuse too, naming their constraint: a sale of a recipe and an article or of neither, a
/// price of zero, a rate of 100 % or of one column, a quantity of zero, a position of zero, an
/// identifier in upper case; a product sold twice on the channel and an article packing a sale
/// twice; and by their foreign keys a channel, a product, a sale none has, and the deletion of a
/// recipe sold, of an article used as packaging and of a sale that has packaging.
#[tokio::test]
async fn ac2_the_tables_refuse_what_the_domain_refuses_a_second_sale_and_what_their_foreign_keys_refuse()
 {
    let harness = with_a_channel_and_its_products().await;
    let wrong = [
        RefusedSale {
            what: "a sale of a recipe and an article",
            article: Some(LEMONADE),
            refused_by: "CHECK constraint failed: sale_a_recipe_or_an_article",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a sale of neither",
            recipe: None,
            refused_by: "CHECK constraint failed: sale_a_recipe_or_an_article",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a price of zero",
            price: ["0", "1"],
            refused_by: "CHECK constraint failed: sale_price_above_zero",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a price below zero",
            price: ["-69", "10"],
            refused_by: "CHECK constraint failed: sale_price_above_zero",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a price over zero",
            price: ["69", "0"],
            refused_by: "CHECK constraint failed: sale_price_denominator_above_zero",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a rate of 100 %",
            vat_rate: [Some("100"), Some("1")],
            refused_by: "CHECK constraint failed: sale_vat_rate_in_bounds",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a rate without its denominator",
            vat_rate: [Some("10"), None],
            refused_by: "CHECK constraint failed: sale_vat_rate_whole",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "an identifier in upper case",
            id: "00000000-0000-4000-8000-000000005A91",
            refused_by: "CHECK constraint failed: sale_id_a_uuid",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a channel none has",
            channel: "00000000-0000-4000-8000-000000000c09",
            refused_by: "FOREIGN KEY constraint failed",
            ..A_TART_SALE
        },
        RefusedSale {
            what: "a recipe none has",
            recipe: Some("00000000-0000-4000-8000-000000000e99"),
            refused_by: "FOREIGN KEY constraint failed",
            ..A_TART_SALE
        },
    ];
    for sale in &wrong {
        let inserted = insert_sale(&harness, sale).await;
        assert_eq!(
            refused_with(inserted, sale.what),
            sale.refused_by,
            "{}",
            sale.what
        );
    }
    insert_sale(&harness, &A_TART_SALE).await.expect("the tart");
    let sold_twice = RefusedSale {
        id: ANOTHER_SALE,
        price: ["72", "10"],
        ..A_TART_SALE
    };
    assert_eq!(
        refused_with(
            insert_sale(&harness, &sold_twice).await,
            "the tart sold twice"
        ),
        "UNIQUE constraint failed: sale.channel_id, sale.recipe_id"
    );
    let packaging: [RefusedPackaging; 5] = [
        (
            "a quantity of zero",
            A_SALE,
            BOX,
            1,
            ["0", "1"],
            "CHECK constraint failed: sale_packaging_quantity_per_piece_above_zero",
        ),
        (
            "a quantity over zero",
            A_SALE,
            BOX,
            1,
            ["1", "0"],
            "CHECK constraint failed: sale_packaging_quantity_per_piece_denominator_above_zero",
        ),
        (
            "a position of zero",
            A_SALE,
            BOX,
            0,
            ["1", "1"],
            "CHECK constraint failed: sale_packaging_position_above_zero",
        ),
        (
            "a sale none has",
            ANOTHER_SALE,
            BOX,
            1,
            ["1", "1"],
            "FOREIGN KEY constraint failed",
        ),
        (
            "an article none has",
            A_SALE,
            "00000000-0000-4000-8000-000000000a99",
            1,
            ["1", "1"],
            "FOREIGN KEY constraint failed",
        ),
    ];
    for (what, sale, article, position, quantity, refused_by) in packaging {
        let inserted =
            insert_packaging(&harness, A_PACKAGING, sale, article, position, quantity).await;
        assert_eq!(refused_with(inserted, what), refused_by, "{what}");
    }
    insert_packaging(&harness, A_PACKAGING, A_SALE, BOX, 1, ["1", "1"])
        .await
        .expect("the box");
    let packing_twice =
        insert_packaging(&harness, ANOTHER_PACKAGING, A_SALE, BOX, 2, ["2", "1"]).await;
    let same_place =
        insert_packaging(&harness, ANOTHER_PACKAGING, A_SALE, LEMONADE, 1, ["1", "1"]).await;
    assert_eq!(
        refused_with(packing_twice, "the box packing the tart twice"),
        "UNIQUE constraint failed: sale_packaging.sale_id, sale_packaging.article_id"
    );
    assert_eq!(
        refused_with(same_place, "a position taken"),
        "UNIQUE constraint failed: sale_packaging.sale_id, sale_packaging.position"
    );
    for (what, statement, id) in [
        (
            "the deletion of the tart sold",
            "DELETE FROM recipe WHERE id = ?",
            TART,
        ),
        (
            "the deletion of the box used",
            "DELETE FROM article WHERE id = ?",
            BOX,
        ),
        (
            "the deletion of the sale packed",
            "DELETE FROM sale WHERE id = ?",
            A_SALE,
        ),
        (
            "the deletion of the channel",
            "DELETE FROM channel WHERE id = ?",
            CHANNEL,
        ),
    ] {
        let deleted = sqlx::query(statement)
            .bind(id)
            .execute(harness.database.pool())
            .await
            .map(|_| ());
        assert_eq!(
            refused_with(deleted, what),
            "FOREIGN KEY constraint failed",
            "{what}"
        );
    }
}

/// The sale of the product on the example channel, read in a unit as for a change, the unit undone.
async fn for_a_change(harness: &Sqlite, product: Product) -> Result<(), sqlx::Error> {
    let channel = a_channel().build().id();
    let actor = Actor::Person;
    let unit = harness.unit.run(
        &actor,
        async |stores: &mut SqliteStores, _: &mut Entries| {
            let read = stores.find_sale_for_change(channel, product).await;
            Ok(Outcome::Undo(read.map(|_| ())))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// AC2: a sale of a price of zero and a packaging of a quantity of zero, kept past the checks of
/// the tables, make every read of the sale fail naming it.
#[tokio::test]
async fn ac2_a_row_the_domain_refuses_makes_its_read_fail() {
    let harness = with_a_channel_and_its_products().await;
    insert_past_the_checks(
        &harness,
        "INSERT INTO sale (id, channel_id, recipe_id, price_numerator, price_denominator) \
         VALUES (?, ?, ?, '0', '1')",
        &[A_SALE, CHANNEL, TART],
    )
    .await;
    insert_sale(
        &harness,
        &RefusedSale {
            id: ANOTHER_SALE,
            recipe: None,
            article: Some(LEMONADE),
            ..A_TART_SALE
        },
    )
    .await
    .expect("the lemonade");
    insert_past_the_checks(
        &harness,
        "INSERT INTO sale_packaging (id, sale_id, article_id, position, \
         quantity_per_piece_numerator, quantity_per_piece_denominator) \
         VALUES (?, ?, ?, 1, '0', '7')",
        &[A_PACKAGING, ANOTHER_SALE, BOX],
    )
    .await;
    let channel = a_channel().build().id();
    let tart = Product::Recipe(uuid(TART).into());
    let lemonade = Product::Article(uuid(LEMONADE).into());
    let reads = [
        (
            A_SALE,
            "the tart for a change",
            for_a_change(&harness, tart).await,
        ),
        (
            A_SALE,
            "the sales of the tart",
            harness.unit.sales_of_product(tart).await.map(|_| ()),
        ),
        (
            A_SALE,
            "the sales of the channel",
            harness.unit.sales_on_channel(channel).await.map(|_| ()),
        ),
        (
            ANOTHER_SALE,
            "the lemonade for a change",
            for_a_change(&harness, lemonade).await,
        ),
        (
            ANOTHER_SALE,
            "the sales of the lemonade",
            harness.unit.sales_of_product(lemonade).await.map(|_| ()),
        ),
    ];
    for (sale, read, result) in reads {
        let message = result.expect_err(read).to_string();
        assert!(
            message.contains(&format!(
                "the sale {sale} is kept in a row the domain refuses"
            )),
            "{read}: {message}"
        );
    }
}
