//! The sale of a product on a channel (CPT-13.2 AC4): a price of zero or below refused on the
//! price; an article that is packaging, an article dosed in grams and a recipe whose yield is a
//! mass or a volume refused naming the rule (Q-1102); what counts in pieces may be sold; a VAT
//! rate of its own and a packaging out of their bounds refused. Examples of a fictional tea room.

use comptoir_kernel::{Amount, Ratio, Unit};
use comptoir_profitability::testing::{a_channel_id, a_packaging_id, a_sale, a_sale_id};
use comptoir_profitability::{
    ArticleId, ArticleToSell, ArticleTypeToSell, DOSED_IN_PIECES_MESSAGE, PACKAGING_MESSAGE,
    PACKAGING_QUANTITY_MESSAGE, PRICE_MESSAGE, PRODUCT_VAT_RATE_MESSAGE, Product, ProductToSell,
    RecipeId, RecipeToSell, Sale, SaleDescription, SaleField, SaleOutcome, YIELD_IN_PIECES_MESSAGE,
};
use uuid::Uuid;

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn tart_id() -> RecipeId {
    id(0xe1).into()
}

fn recipe(name: &str, yield_unit: Unit) -> ProductToSell {
    ProductToSell::Recipe(RecipeToSell {
        id: tart_id(),
        name: name.to_string(),
        yield_unit,
    })
}

fn article(name: &str, article_type: ArticleTypeToSell, unit: Unit) -> ProductToSell {
    ProductToSell::Article(ArticleToSell {
        id: ArticleId::from(id(0xc1)),
        name: name.to_string(),
        article_type,
        unit,
    })
}

fn the_tart() -> Product {
    Product::Recipe(tart_id())
}

fn sold_at(price: Amount) -> Result<Sale, comptoir_kernel::Refusal<SaleOutcome>> {
    Sale::at_price(a_sale_id(1), a_channel_id(1), the_tart(), price)
}

#[test]
fn ac4_a_price_of_zero_or_below_is_refused_on_the_price() {
    for cents in [0, -1, -690] {
        let refusal = sold_at(Amount::of_cents(cents)).expect_err("a price not above zero");
        assert_eq!(refusal.outcome, SaleOutcome::InvalidPrice);
        assert_eq!(refusal.outcome.field(), Some(SaleField::Price));
        assert_eq!(refusal.message, PRICE_MESSAGE);
    }
    let sale = sold_at(Amount::of_cents(1)).expect("a cent is a price");
    assert_eq!(sale.price(), &Amount::of_cents(1));
}

#[test]
fn ac4_an_article_that_is_packaging_is_refused_naming_the_rule() {
    let the_box = article(
        "Boîte à tartelette",
        ArticleTypeToSell::Packaging,
        Unit::Piece,
    );

    let refusal = the_box.may_be_sold().expect_err("packaging");

    assert_eq!(refusal.outcome, SaleOutcome::ArticleIsPackaging);
    assert_eq!(
        refusal.message,
        format!(
            "the article \"Boîte à tartelette\" cannot be sold on a channel: {PACKAGING_MESSAGE}"
        )
    );
}

#[test]
fn ac4_an_article_dosed_in_grams_or_in_a_volume_is_refused_naming_the_rule() {
    for unit in [Unit::Gram, Unit::Kilogram, Unit::Millilitre, Unit::Litre] {
        for article_type in [
            ArticleTypeToSell::ResoldAsItIs,
            ArticleTypeToSell::Ingredient,
        ] {
            let tea = article("Thé vert exemple", article_type, unit);

            let refusal = tea.may_be_sold().expect_err("not in pieces");

            assert_eq!(refusal.outcome, SaleOutcome::NotCountedInPieces);
            assert_eq!(
                refusal.message,
                format!(
                    "the article \"Thé vert exemple\" cannot be sold on a channel: \
                     {DOSED_IN_PIECES_MESSAGE}"
                )
            );
        }
    }
}

#[test]
fn ac4_a_recipe_whose_yield_is_a_mass_or_a_volume_is_refused_naming_the_rule() {
    for unit in [Unit::Gram, Unit::Kilogram, Unit::Millilitre, Unit::Litre] {
        let cream = recipe("Crème citron", unit);

        let refusal = cream.may_be_sold().expect_err("not in pieces");

        assert_eq!(refusal.outcome, SaleOutcome::NotCountedInPieces);
        assert_eq!(
            refusal.message,
            format!(
                "the recipe \"Crème citron\" cannot be sold on a channel: {YIELD_IN_PIECES_MESSAGE}"
            )
        );
    }
}

#[test]
fn what_counts_in_pieces_may_be_sold_a_recipe_or_an_article_resold_or_not() {
    let products = [
        recipe("Tartelette citron meringuée", Unit::Piece),
        article(
            "Limonade exemple",
            ArticleTypeToSell::ResoldAsItIs,
            Unit::Piece,
        ),
        article("Œuf exemple", ArticleTypeToSell::Ingredient, Unit::Piece),
    ];
    for product in products {
        assert_eq!(product.may_be_sold(), Ok(()), "{}", product.name());
    }
}

#[test]
fn a_sale_keeps_its_price_exactly_and_tells_its_product_by_its_kind() {
    let sale = sold_at(Amount::of_cents(690)).expect("a price");

    assert_eq!(sale.price(), &Amount::of_euros(Ratio::of(69, 10)));
    assert_eq!(sale.product(), the_tart());
    assert_eq!(sale.product().kind_word(), "recipe");
    assert_eq!(Product::Article(id(0xc1).into()).kind_word(), "article");
    assert_eq!(sale.vat_rate(), None);
    assert!(sale.packaging().is_empty());
}

#[test]
fn a_price_written_otherwise_is_no_change_and_a_price_of_zero_is_refused() {
    let sale = sold_at(Amount::of_cents(690)).expect("a price");

    assert_eq!(
        sale.priced_at(Amount::of_euros(Ratio::of(690, 100))),
        Ok(None)
    );
    let raised = sale.priced_at(Amount::of_cents(720)).expect("a price");
    assert_eq!(
        raised.map(|after| after.price().clone()),
        Some(Amount::of_cents(720))
    );
    let refusal = sale.priced_at(Amount::zero()).expect_err("zero");
    assert_eq!(refusal.outcome, SaleOutcome::InvalidPrice);
}

#[test]
fn a_vat_rate_of_its_own_or_a_packaging_out_of_bounds_is_refused() {
    let described = |vat_rate: Option<Ratio>, quantity: Ratio| SaleDescription {
        id: a_sale_id(1),
        channel_id: a_channel_id(1),
        product: the_tart(),
        price: Amount::of_cents(690),
        vat_rate,
        packaging: vec![comptoir_profitability::Packaging {
            id: a_packaging_id(1),
            article_id: id(0xc2).into(),
            quantity_per_piece: quantity,
        }],
    };
    for rate in [Ratio::of(-1, 100), Ratio::of(100, 1)] {
        let refusal = Sale::define(described(Some(rate), Ratio::of(1, 1))).expect_err("a rate");
        assert_eq!(refusal.outcome, SaleOutcome::InvalidVatRate);
        assert_eq!(refusal.outcome.field(), Some(SaleField::VatRate));
        assert_eq!(refusal.message, PRODUCT_VAT_RATE_MESSAGE);
    }
    for quantity in [Ratio::of(0, 1), Ratio::of(-1, 1)] {
        let refusal = Sale::define(described(None, quantity)).expect_err("a quantity");
        assert_eq!(refusal.outcome, SaleOutcome::InvalidPackagingQuantity);
        assert_eq!(refusal.message, PACKAGING_QUANTITY_MESSAGE);
    }
    let kept = a_sale()
        .with_vat_rate(Ratio::of(10, 1))
        .packed_in(a_packaging_id(1), id(0xc2).into(), Ratio::of(1, 2))
        .build();
    assert_eq!(kept.vat_rate(), Some(&Ratio::of(10, 1)));
    assert_eq!(kept.packaging()[0].quantity_per_piece, Ratio::of(1, 2));
}

#[test]
fn an_article_packs_a_sale_once_and_its_quantity_changes_in_its_place() {
    let (box_id, bag_id): (ArticleId, ArticleId) = (id(0xc2).into(), id(0xc4).into());
    let twice = Sale::define(SaleDescription {
        id: a_sale_id(1),
        channel_id: a_channel_id(1),
        product: Product::Recipe(tart_id()),
        price: Amount::of_cents(690),
        vat_rate: None,
        packaging: [1, 2]
            .map(|number| comptoir_profitability::Packaging {
                id: a_packaging_id(number),
                article_id: box_id,
                quantity_per_piece: Ratio::of(1, 1),
            })
            .to_vec(),
    });
    let packed = a_sale()
        .packed_in(a_packaging_id(1), box_id, Ratio::of(1, 1))
        .packed_in(a_packaging_id(2), bag_id, Ratio::of(1, 1))
        .build();

    let changed = packed.with_packaging_quantity(box_id, Ratio::of(2, 1));
    let same = packed.with_packaging_quantity(box_id, Ratio::of(2, 2));

    assert_eq!(
        twice.map(|_| ()).map_err(|refusal| refusal.outcome),
        Err(SaleOutcome::AlreadyPacking)
    );
    let Ok(Some((after, before, changed))) = changed else {
        panic!("the quantity changed: {changed:?}");
    };
    assert_eq!(before.quantity_per_piece, Ratio::of(1, 1));
    assert_eq!(changed.quantity_per_piece, Ratio::of(2, 1));
    assert_eq!(after.packaging()[0], changed, "in its place");
    assert_eq!(after.packaging()[1].article_id, bag_id);
    assert_eq!(same, Ok(None));
}
