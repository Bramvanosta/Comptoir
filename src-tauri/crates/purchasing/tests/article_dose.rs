//! The unit an article is dosed in changed, and what follows it (CPT-6): the domain judging each
//! offer, line of a recipe and packaging for every pair of units, then the change and its preview
//! on the stores of Purchasing in memory, written through the in-memory write unit with a fixed
//! clock and given identifiers. Every name and figure is an example of a fictional pastry shop.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{Actor, ChangeRecorder};
use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryArticleDoseReading, InMemoryArticleSales, InMemoryDoseFollowers, InMemoryPurchasing,
    a_variant, an_article, an_offer,
};
use comptoir_purchasing::{
    Article, ArticleDose, ArticleDoseOutcome, ArticleField, ArticleId, ArticleReading, ArticleType,
    ChangeArticleDoseOutcome, ChangeArticleDosePorts, ChangeArticleDoseRequest, ChannelId,
    ComponentId, ComponentToDose, DoseAsked, DoseRow, Fate, HeldByTheArticle, NamedChannel, Offer,
    OfferId, OfferReading, PackagingId, PackagingToDose, PreviewArticleDoseRequest, RecipeId,
    ValuesGiven, Variant, VariantId, WeightField, change_article_dose, dosed_again,
    preview_article_dose,
};
use uuid::Uuid;

const NOW: &str = "2026-12-20T12:00:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn grams(value: i64) -> Quantity {
    Quantity::of(value, Unit::Gram)
}

fn pieces(value: i64) -> Quantity {
    Quantity::of(value, Unit::Piece)
}

fn egg_id() -> ArticleId {
    id(0xc1).into()
}

/// "Œufs exemple", an ingredient dosed in grams, without weights.
fn eggs() -> Article {
    an_article().with_id(egg_id()).named("Œufs exemple").build()
}

/// Grossiste exemple's carton of 3 kg, the preferred offer.
fn the_carton() -> Offer {
    an_offer()
        .with_id(id(0xb1).into())
        .of_article(egg_id())
        .packed_by(Quantity::of(3, Unit::Kilogram))
        .in_a_pack_named("carton")
        .preferred()
        .build()
}

/// Ferme exemple's plateau of 30 pieces.
fn the_plateau() -> Offer {
    an_offer()
        .with_id(id(0xb2).into())
        .of_article(egg_id())
        .packed_by(pieces(30))
        .in_a_pack_named("plateau")
        .build()
}

fn a_line(last: u128, recipe: &str, quantity: Quantity) -> ComponentToDose {
    ComponentToDose {
        id: ComponentId::from(id(0xa0 | last)),
        recipe_id: RecipeId::from(id(0xd0 | last)),
        recipe_name: recipe.to_string(),
        quantity,
        variant_id: None,
        offer_id: None,
    }
}

fn the_flan() -> ComponentToDose {
    a_line(1, "Flan vanille", grams(400))
}

fn the_madeleine() -> ComponentToDose {
    a_line(2, "Madeleine au miel", grams(200))
}

fn marche() -> NamedChannel {
    NamedChannel {
        id: ChannelId::from(id(0x51)),
        name: "Marché".to_string(),
    }
}

fn asked(unit: Unit) -> DoseAsked {
    DoseAsked {
        unit,
        piece_weight: None,
        litre_weight: None,
        given: ValuesGiven::default(),
    }
}

fn giving(mut dose: DoseAsked, values: &[(DoseRow, Ratio)]) -> DoseAsked {
    dose.given = ValuesGiven {
        values: values.to_vec(),
    };
    dose
}

struct Held {
    offers: Vec<Offer>,
    variants: Vec<Variant>,
    components: Vec<ComponentToDose>,
    packaging: Vec<PackagingToDose>,
    sold_on: Vec<NamedChannel>,
}

impl Held {
    fn the_eggs() -> Self {
        Self {
            offers: vec![the_carton(), the_plateau()],
            variants: Vec::new(),
            components: vec![the_flan(), the_madeleine()],
            packaging: Vec::new(),
            sold_on: Vec::new(),
        }
    }

    fn nothing() -> Self {
        Self {
            offers: Vec::new(),
            variants: Vec::new(),
            components: Vec::new(),
            packaging: Vec::new(),
            sold_on: Vec::new(),
        }
    }

    fn dose(
        &self,
        article: &Article,
        asked: &DoseAsked,
    ) -> Result<ArticleDose, Refusal<ArticleDoseOutcome>> {
        let held = HeldByTheArticle {
            offers: &self.offers,
            variants: &self.variants,
            components: &self.components,
            packaging: &self.packaging,
            sold_on: &self.sold_on,
        };
        dosed_again(article, held, asked)
    }
}

fn fates(dose: &ArticleDose) -> (Vec<Fate>, Vec<Fate>, Vec<Fate>) {
    (
        dose.offers.iter().map(|o| o.fate.clone()).collect(),
        dose.components.iter().map(|c| c.fate.clone()).collect(),
        dose.packaging.iter().map(|p| p.fate.clone()).collect(),
    )
}

fn converts(quantity: Quantity) -> Fate {
    Fate::Converts {
        converted: quantity,
    }
}

fn rewritten(value: Quantity, given: bool) -> Fate {
    Fate::Rewritten { value, given }
}

// Every pair of units.

#[test]
fn grams_to_kilograms_convert_everything_in_the_mass_and_rewrite_nothing() {
    let dose = Held::the_eggs()
        .dose(&eggs(), &asked(Unit::Kilogram))
        .expect("the dose");

    let (offers, components, _) = fates(&dose);
    assert_eq!(dose.after.unit(), Unit::Kilogram);
    assert_eq!(dose.changed_fields, vec![ArticleField::Unit]);
    assert_eq!(offers[0], Fate::InTheUnit);
    assert_eq!(
        components[0],
        converts(Quantity::of(Ratio::of(2, 5), Unit::Kilogram))
    );
    assert!(dose.offers.iter().all(|o| o.before == o.after));
}

#[test]
fn kilograms_to_grams_convert_back() {
    let in_kilograms = an_article()
        .with_id(egg_id())
        .named("Œufs exemple")
        .dosed_in(Unit::Kilogram)
        .build();

    let dose = Held::the_eggs()
        .dose(&in_kilograms, &asked(Unit::Gram))
        .expect("the dose");

    let (offers, components, _) = fates(&dose);
    assert_eq!(offers[0], converts(grams(3000)));
    assert_eq!(components[0], Fate::InTheUnit);
}

#[test]
fn grams_to_pieces_with_the_weight_of_a_piece_keep_everything_as_typed() {
    let weighing = an_article()
        .with_id(egg_id())
        .named("Œufs exemple")
        .with_piece_weight(grams(50))
        .build();

    let dose = Held::the_eggs()
        .dose(&weighing, &asked(Unit::Piece))
        .expect("the dose");

    let (offers, components, _) = fates(&dose);
    assert_eq!(offers, vec![converts(pieces(60)), Fate::InTheUnit]);
    assert_eq!(components, vec![converts(pieces(8)), converts(pieces(4))]);
    assert!(!dose.offers.iter().any(|o| o.fate.is_rewritten()));
    assert!(!dose.components.iter().any(|c| c.fate.is_rewritten()));
}

#[test]
fn grams_to_pieces_without_a_weight_leave_rows_without_or_take_the_values_given() {
    let carton = DoseRow::Offer(the_carton().id());
    let flan = DoseRow::Component(the_flan().id);
    let asked = giving(
        asked(Unit::Piece),
        &[(carton, Ratio::of(60, 1)), (flan, Ratio::of(8, 1))],
    );

    let dose = Held::the_eggs().dose(&eggs(), &asked).expect("the dose");

    let (offers, components, _) = fates(&dose);
    assert_eq!(offers, vec![rewritten(pieces(60), true), Fate::InTheUnit]);
    assert_eq!(dose.offers[0].after.pack().size(), &pieces(60));
    assert_eq!(dose.offers[0].after.pack().name(), Some("carton"));
    assert_eq!(
        components,
        vec![rewritten(pieces(8), true), Fate::LeftWithout]
    );
    assert_eq!(dose.components[1].quantity, grams(200));
}

#[test]
fn the_weight_given_with_the_dose_is_kept_and_converts_the_rows() {
    let asked = DoseAsked {
        piece_weight: Some(grams(50)),
        ..asked(Unit::Piece)
    };

    let dose = Held::the_eggs().dose(&eggs(), &asked).expect("the dose");

    assert_eq!(dose.after.piece_weight(), Some(&grams(50)));
    assert_eq!(
        dose.changed_fields,
        vec![ArticleField::Unit, ArticleField::PieceWeight]
    );
    assert_eq!(fates(&dose).0[0], converts(pieces(60)));
}

#[test]
fn grams_to_litres_convert_with_the_weight_of_a_litre_exactly() {
    let milk = an_article()
        .with_id(egg_id())
        .named("Lait exemple")
        .with_litre_weight(Quantity::of(Ratio::of(103, 100), Unit::Kilogram))
        .build();
    let held = Held {
        components: vec![a_line(1, "Flan vanille", grams(103))],
        ..Held::nothing()
    };

    let dose = held.dose(&milk, &asked(Unit::Litre)).expect("the dose");

    assert_eq!(
        fates(&dose).1,
        vec![converts(Quantity::of(Ratio::of(1, 10), Unit::Litre))]
    );
}

#[test]
fn pieces_to_litres_rewrite_through_the_mass_exactly_as_costs_never_convert_between_them() {
    let syrup = an_article()
        .with_id(egg_id())
        .named("Sirop exemple")
        .dosed_in(Unit::Piece)
        .with_piece_weight(grams(60))
        .with_litre_weight(Quantity::of(Ratio::of(103, 100), Unit::Kilogram))
        .build();
    let held = Held {
        offers: vec![the_plateau()],
        components: vec![a_line(1, "Flan vanille", pieces(1)), the_madeleine()],
        ..Held::nothing()
    };

    let dose = held.dose(&syrup, &asked(Unit::Litre)).expect("the dose");

    let (offers, components, _) = fates(&dose);
    let litres = |numerator: i64, denominator: i64| {
        Quantity::of(Ratio::of(numerator, denominator), Unit::Litre)
    };
    assert_eq!(offers, vec![rewritten(litres(1800, 1030), false)]);
    assert_eq!(
        components,
        vec![
            rewritten(litres(6, 103), false),
            converts(litres(200, 1030))
        ]
    );
}

#[test]
fn litres_to_pieces_rewrite_through_the_mass_and_leave_without_a_weight() {
    let syrup = an_article()
        .with_id(egg_id())
        .named("Sirop exemple")
        .dosed_in(Unit::Litre)
        .with_litre_weight(grams(1000))
        .build();
    let held = Held {
        components: vec![a_line(
            1,
            "Flan vanille",
            Quantity::of(Ratio::of(1, 10), Unit::Litre),
        )],
        ..Held::nothing()
    };

    let without = held.dose(&syrup, &asked(Unit::Piece)).expect("the dose");
    let with = held
        .dose(
            &syrup,
            &DoseAsked {
                piece_weight: Some(grams(50)),
                ..asked(Unit::Piece)
            },
        )
        .expect("the dose");

    assert_eq!(fates(&without).1, vec![Fate::LeftWithout]);
    assert_eq!(fates(&with).1, vec![rewritten(pieces(2), false)]);
}

// Variants and what converts with them.

#[test]
fn an_offer_of_a_variant_and_the_lines_that_ask_for_it_convert_with_its_weights() {
    let large: VariantId = id(0xe1).into();
    let weighing = an_article()
        .with_id(egg_id())
        .named("Œufs exemple")
        .with_piece_weight(grams(50))
        .build();
    let of_the_large = an_offer()
        .with_id(id(0xb3).into())
        .of_article(egg_id())
        .packed_by(Quantity::of(3, Unit::Kilogram))
        .of_variant(large, true)
        .build();
    let pinned = ComponentToDose {
        offer_id: Some(of_the_large.id()),
        ..a_line(3, "Pâte sucrée", grams(120))
    };
    let asking = ComponentToDose {
        variant_id: Some(large),
        ..a_line(4, "Tartelette citron", grams(120))
    };
    let held = Held {
        offers: vec![the_carton(), of_the_large],
        variants: vec![
            a_variant()
                .with_id(large)
                .of_article(egg_id())
                .named("Gros")
                .weighing_a_piece(grams(60))
                .build(),
        ],
        components: vec![the_flan(), pinned, asking],
        ..Held::nothing()
    };

    let dose = held.dose(&weighing, &asked(Unit::Piece)).expect("the dose");

    let (offers, components, _) = fates(&dose);
    assert_eq!(offers, vec![converts(pieces(60)), converts(pieces(50))]);
    assert_eq!(
        components,
        vec![
            converts(pieces(8)),
            converts(pieces(2)),
            converts(pieces(2))
        ]
    );
}

#[test]
fn a_variant_without_a_weight_converts_with_the_weight_of_its_article() {
    let large: VariantId = id(0xe1).into();
    let weighing = an_article()
        .with_id(egg_id())
        .named("Œufs exemple")
        .with_piece_weight(grams(50))
        .build();
    let held = Held {
        variants: vec![a_variant().with_id(large).of_article(egg_id()).build()],
        components: vec![ComponentToDose {
            variant_id: Some(large),
            ..the_flan()
        }],
        ..Held::nothing()
    };

    let dose = held.dose(&weighing, &asked(Unit::Piece)).expect("the dose");

    assert_eq!(fates(&dose).1, vec![converts(pieces(8))]);
}

// Packaging, always rewritten.

fn a_box() -> PackagingToDose {
    PackagingToDose {
        id: PackagingId::from(id(0x91)),
        channel: marche(),
        product: "Tartelette citron".to_string(),
        quantity_per_piece: Ratio::of(1, 1),
    }
}

fn boxes(weight: Option<Quantity>) -> Article {
    let article = an_article()
        .with_id(egg_id())
        .named("Boîte exemple")
        .of_type(ArticleType::Packaging)
        .dosed_in(Unit::Piece);
    match weight {
        Some(weight) => article.with_piece_weight(weight).build(),
        None => article.build(),
    }
}

#[test]
fn a_packaging_is_rewritten_through_the_weight_of_a_piece_or_with_its_value() {
    let held = Held {
        packaging: vec![a_box()],
        ..Held::nothing()
    };
    let row = DoseRow::Packaging(a_box().id);

    let through = held
        .dose(&boxes(Some(grams(12))), &asked(Unit::Gram))
        .expect("the dose");
    let without = held
        .dose(&boxes(None), &asked(Unit::Gram))
        .expect("the dose");
    let given = held
        .dose(
            &boxes(None),
            &giving(asked(Unit::Gram), &[(row, Ratio::of(15, 1))]),
        )
        .expect("the dose");

    assert_eq!(fates(&through).2, vec![rewritten(grams(12), false)]);
    assert_eq!(through.packaging[0].quantity_per_piece, Ratio::of(12, 1));
    assert_eq!(fates(&without).2, vec![Fate::LeftWithout]);
    assert_eq!(without.packaging_without_a_value(), vec![a_box().id]);
    assert_eq!(fates(&given).2, vec![rewritten(grams(15), true)]);
}

// Refusals.

#[test]
fn an_article_sold_on_a_channel_never_leaves_pieces() {
    let held = Held {
        sold_on: vec![marche()],
        ..Held::nothing()
    };
    let in_pieces = an_article()
        .with_id(egg_id())
        .named("Œufs exemple")
        .dosed_in(Unit::Piece)
        .build();

    let refused = held.dose(&in_pieces, &asked(Unit::Gram));

    assert_eq!(
        refused.map_err(|refusal| refusal.outcome),
        Err(ArticleDoseOutcome::ArticleSold {
            channels: vec![marche()]
        })
    );
}

#[test]
fn the_unit_it_has_a_weight_that_is_no_mass_and_a_value_not_above_zero_are_refused() {
    let flan = DoseRow::Component(the_flan().id);
    let cases = [
        (asked(Unit::Gram), ArticleDoseOutcome::SameUnit),
        (
            DoseAsked {
                piece_weight: Some(pieces(2)),
                ..asked(Unit::Piece)
            },
            ArticleDoseOutcome::InvalidWeight {
                field: WeightField::PieceWeight,
            },
        ),
        (
            giving(asked(Unit::Piece), &[(flan, Ratio::zero())]),
            ArticleDoseOutcome::InvalidValue { row: flan },
        ),
    ];

    for (asked, outcome) in cases {
        let refused = Held::the_eggs().dose(&eggs(), &asked);
        assert_eq!(refused.map_err(|refusal| refusal.outcome), Err(outcome));
    }
}

#[test]
fn a_value_given_to_a_row_that_still_converts_is_refused_as_nothing_converts_needlessly() {
    let weighing = an_article()
        .with_id(egg_id())
        .named("Œufs exemple")
        .with_piece_weight(grams(50))
        .build();
    let flan = DoseRow::Component(the_flan().id);
    let unknown = DoseRow::Offer(OfferId::from(id(0xbf)));

    for row in [flan, unknown] {
        let asked = giving(asked(Unit::Piece), &[(row, Ratio::of(8, 1))]);
        let refused = Held::the_eggs().dose(&weighing, &asked);
        assert_eq!(
            refused.map_err(|refusal| refusal.outcome),
            Err(ArticleDoseOutcome::ValueNotAsked { row })
        );
    }
}

// The change and its preview, in memory.

fn an_actor() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    sales: InMemoryArticleSales,
}

impl Given {
    fn with(stores: InMemoryPurchasing) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=9).map(|n| id(0xf0 | n)))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            sales: InMemoryArticleSales::default(),
        }
    }

    fn the_boxes() -> Self {
        let line = comptoir_purchasing::testing::ComponentOfRecipe {
            id: id(0xa1),
            recipe_id: id(0xd1).into(),
            recipe_name: "Coffret exemple".to_string(),
            article_id: egg_id(),
            quantity: pieces(2),
            ..comptoir_purchasing::testing::a_component()
        };
        Self::with(
            InMemoryPurchasing::default()
                .holding_article(
                    an_article()
                        .with_id(egg_id())
                        .named("Boîte exemple")
                        .of_type(ArticleType::Packaging)
                        .dosed_in(Unit::Piece)
                        .with_piece_weight(grams(12))
                        .with_litre_weight(grams(1200))
                        .build(),
                )
                .holding_offer(
                    an_offer()
                        .with_id(id(0xb2).into())
                        .of_article(egg_id())
                        .packed_by(pieces(100))
                        .preferred()
                        .build(),
                )
                .holding_component(line)
                .holding_packaging(egg_id(), a_box()),
        )
    }

    fn changing(&self, asked: DoseAsked) -> Result<ArticleDose, Refusal<ChangeArticleDoseOutcome>> {
        let ports = ChangeArticleDosePorts {
            writes: &self.unit,
            follows: &InMemoryDoseFollowers,
            sales: &self.sales,
        };
        let request = ChangeArticleDoseRequest {
            article_id: egg_id(),
            asked,
            actor: an_actor(),
        };
        at_once(change_article_dose(ports, request))
            .unwrap_or_else(|e| panic!("the change: {e}"))
            .map(|changed| changed.dose)
    }

    fn previewing(
        &self,
        asked: DoseAsked,
    ) -> Result<ArticleDose, Refusal<ChangeArticleDoseOutcome>> {
        let reading = InMemoryArticleDoseReading {
            unit: self.unit.clone(),
            sales: self.sales.clone(),
        };
        let request = PreviewArticleDoseRequest {
            article_id: egg_id(),
            asked,
        };
        at_once(preview_article_dose(&reading, request))
            .unwrap_or_else(|e| panic!("the preview: {e}"))
    }
}

#[test]
fn the_change_writes_the_article_then_its_offers_lines_and_packaging_in_one_write_led_by_the_article()
 {
    let given = Given::the_boxes();
    let litres = |numerator: i64, denominator: i64| {
        Quantity::of(Ratio::of(numerator, denominator), Unit::Litre)
    };

    let previewed = given.previewing(asked(Unit::Litre));
    let changed = given.changing(asked(Unit::Litre));

    assert_eq!(previewed, changed);
    let stores = given.unit.stores();
    let article = at_once(given.unit.find_article(egg_id())).expect("read");
    assert_eq!(article.map(|a| a.unit()), Some(Unit::Litre));
    let offer = at_once(given.unit.find_offer(id(0xb2).into())).expect("read");
    assert_eq!(offer.map(|o| o.pack().size().clone()), Some(litres(1, 1)));
    assert_eq!(stores.components()[0].quantity, litres(1, 50));
    assert_eq!(stores.packaging()[0].quantity_per_piece, Ratio::of(1, 100));
    let recorded = given.unit.recorded();
    let kinds: Vec<&str> = recorded.iter().map(|r| r.entry.object_kind()).collect();
    assert_eq!(
        kinds,
        vec!["article", "offer", "recipe-component", "sale-packaging"]
    );
    let writes: Vec<_> = recorded.iter().map(|r| r.entry.write()).collect();
    assert!(writes.iter().all(|write| *write == writes[0]));
}

#[test]
fn what_still_converts_is_not_written_only_the_packaging_is() {
    let given = Given::the_boxes();

    given.changing(asked(Unit::Gram)).expect("the change");

    let stores = given.unit.stores();
    let offer = at_once(given.unit.find_offer(id(0xb2).into())).expect("read");
    assert_eq!(offer.map(|o| o.pack().size().clone()), Some(pieces(100)));
    assert_eq!(stores.components()[0].quantity, pieces(2));
    assert_eq!(stores.packaging()[0].quantity_per_piece, Ratio::of(12, 1));
    let kinds: Vec<String> = given
        .unit
        .recorded()
        .iter()
        .map(|r| r.entry.object_kind().to_string())
        .collect();
    assert_eq!(kinds, vec!["article", "sale-packaging"]);
}

#[test]
fn a_packaging_left_without_a_value_is_refused_by_the_change_and_said_by_its_preview() {
    let given = Given::with(
        InMemoryPurchasing::default()
            .holding_article(boxes(None))
            .holding_packaging(egg_id(), a_box()),
    );

    let previewed = given.previewing(asked(Unit::Gram)).expect("the preview");
    let changed = given.changing(asked(Unit::Gram));

    assert_eq!(previewed.packaging_without_a_value(), vec![a_box().id]);
    assert_eq!(
        changed.map_err(|refusal| refusal.outcome),
        Err(ChangeArticleDoseOutcome::PackagingWithoutAValue {
            packaging: vec![a_box().id]
        })
    );
    assert!(given.unit.recorded().is_empty());
    let article = at_once(given.unit.find_article(egg_id())).expect("read");
    assert_eq!(article.map(|a| a.unit()), Some(Unit::Piece));
}

#[test]
fn an_article_sold_keeps_its_pieces_and_nothing_is_written() {
    let mut given = Given::the_boxes();
    given.sales = InMemoryArticleSales::default().sold_on(egg_id(), &[marche()]);

    let changed = given.changing(asked(Unit::Gram));

    assert_eq!(
        changed.map_err(|refusal| refusal.outcome),
        Err(ChangeArticleDoseOutcome::Dose(
            ArticleDoseOutcome::ArticleSold {
                channels: vec![marche()]
            }
        ))
    );
    assert!(given.unit.recorded().is_empty());
}

#[test]
fn an_unknown_article_is_refused() {
    let given = Given::with(InMemoryPurchasing::default());

    let changed = given.changing(asked(Unit::Gram));

    assert_eq!(
        changed.map_err(|refusal| refusal.outcome),
        Err(ChangeArticleDoseOutcome::UnknownArticle)
    );
}
