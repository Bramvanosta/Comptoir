//! An article's allergens and traces (CPT-26.1), on the stores of Purchasing in memory holding the
//! example data, written through the in-memory write unit whose journal the stores read inside a
//! unit: read, changed with their entry in the change journal, undone with their write, and
//! refused. Every name and figure is an example of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::article_id;
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, RecordedEntry, WriteId};
use comptoir_kernel::Refusal;
use comptoir_kernel::testing::FixedStationTime;
use comptoir_purchasing::testing::{InMemoryArticleSales, InMemoryArticleUses, InMemoryPurchasing};
use comptoir_purchasing::{
    Allergen, Allergens, Article, ArticleChange, ArticleChanging, ArticleField, ArticleId,
    ArticleReading, Cereal, ChangeArticleOutcome, ChangeArticlePorts, ChangeArticleRequest,
    DeleteArticlePorts, DeleteArticleRequest, UndoPurchasingWritePorts, UndoPurchasingWriteRequest,
    change_article, delete_article, undo_purchasing_write,
};
use serde_json::{Value, json};
use support::the_example_data;

/// The example data's today, at 10:00 at the venue.
const NOW: &str = "2026-11-30T09:00:00Z";

type Changed = Result<ArticleChanging, Refusal<ChangeArticleOutcome>>;

fn keys(keys: &[&str]) -> Option<Vec<String>> {
    Some(keys.iter().map(|key| (*key).to_string()).collect())
}

/// The stores holding the example data and the unit whose journal they read.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
}

impl Given {
    fn new() -> Self {
        let journal = InMemoryJournal::default();
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let recorder =
            ChangeRecorder::new(clock, Arc::new(IdsInOrder::default()), example_station());
        let stores = the_example_data().reading(journal.clone());
        Self {
            unit: InMemoryWriteUnit::on(journal, stores, recorder),
        }
    }

    fn article(&self, id: uuid::Uuid) -> Article {
        at_once(self.unit.find_article(id.into()))
            .expect("the read")
            .expect("the article")
    }

    fn change(&self, id: uuid::Uuid, change: ArticleChange) -> Changed {
        let ports = ChangeArticlePorts {
            articles: &self.unit,
            writes: &self.unit,
            uses: &InMemoryArticleUses::default(),
            sales: &InMemoryArticleSales::default(),
            station_time: &FixedStationTime::at(time(NOW), 1),
        };
        let request = ChangeArticleRequest {
            id: ArticleId::from(id),
            change,
            actor: Actor::Person,
        };
        at_once(change_article(ports, request)).unwrap_or_else(
            |e: comptoir_journal::WriteFailure<InMemoryFailure>| panic!("the change: {e}"),
        )
    }

    fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }

    fn undo(&self, write: WriteId) {
        let ports = UndoPurchasingWritePorts {
            writes: &self.unit,
            uses: &InMemoryArticleUses::default(),
            sales: &InMemoryArticleSales::default(),
        };
        let request = UndoPurchasingWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_purchasing_write(ports, request))
            .expect("no failure")
            .unwrap_or_else(|refusal| panic!("the undo: {}", refusal.message));
    }
}

/// AC1: the chocolat noir 64 % contains soja and lait, in the order of the regulation, with fruits
/// à coque as a trace; the farine T55 contains gluten, its cereal blé; the sucre semoule is typed
/// with none; the citron vert is not typed.
#[test]
fn ac1_the_example_data_reads_with_its_allergens_its_cereals_and_its_traces() {
    let given = Given::new();

    let chocolate = given.article(article_id::CHOCOLAT);
    let flour = given.article(article_id::FARINE);
    let sugar = given.article(article_id::SUCRE);
    let lime = given.article(article_id::CITRON_VERT);

    let chocolate = chocolate.allergens().as_typed().expect("typed");
    assert_eq!(chocolate.contained(), [Allergen::Soybeans, Allergen::Milk]);
    assert_eq!(chocolate.traces(), [Allergen::Nuts]);
    assert!(chocolate.nuts().is_empty());
    let flour = flour.allergens().as_typed().expect("typed");
    assert_eq!(
        (flour.contained(), flour.cereals()),
        (vec![Allergen::Gluten], vec![Cereal::Wheat])
    );
    assert_eq!(sugar.allergens(), &Allergens::none());
    assert_eq!(lime.allergens(), &Allergens::NotTyped);
}

/// CPT-26.17 (choice 8): an ingredient or a product resold is to complete while its allergens or
/// its values are not typed, a packaging never; in the example data, the citron vert alone.
#[test]
fn an_article_is_to_complete_while_its_allergens_or_its_values_are_not_typed() {
    let given = Given::new();
    let to_complete = |id| given.article(id).is_to_complete();

    assert_eq!(
        (
            to_complete(article_id::CITRON_VERT),
            to_complete(article_id::CHOCOLAT),
            to_complete(article_id::SUCRE),
            to_complete(article_id::BOITE_A_TARTELETTE),
        ),
        (true, false, false, false)
    );
    let typed_alone = given
        .change(
            article_id::CITRON_VERT,
            ArticleChange {
                allergens: keys(&[]),
                ..ArticleChange::default()
            },
        )
        .expect("the change");
    assert!(
        typed_alone.article.is_to_complete(),
        "its values are still to type"
    );
}

/// AC2: the citron vert's allergens changed to none: it is typed with none and one entry of the
/// journal records it, on the fields `allergens` and `traces`; its write undone, it is not typed
/// again.
#[test]
fn ac2_the_citron_vert_typed_with_none_is_journaled_once_and_undone_with_its_write() {
    let given = Given::new();

    let changed = given.change(
        article_id::CITRON_VERT,
        ArticleChange {
            allergens: keys(&[]),
            cereals: keys(&[]),
            nut_kinds: keys(&[]),
            traces: keys(&[]),
            ..ArticleChange::default()
        },
    );

    let changing = changed.expect("the change");
    assert_eq!(changing.article.allergens(), &Allergens::none());
    assert_eq!(
        given.article(article_id::CITRON_VERT).allergens(),
        &Allergens::none()
    );
    let recorded = given.recorded();
    assert_eq!(recorded.len(), 1);
    let entry = &recorded[0].entry;
    assert_eq!(
        (entry.object_kind(), entry.action()),
        ("article", ChangeAction::Changed)
    );
    assert_eq!(
        entry.fields(),
        [
            FieldChange::changed(
                "allergens",
                Value::Null,
                json!({ "contained": [], "cereals": [], "nuts": [] })
            ),
            FieldChange::changed("traces", Value::Null, json!([])),
        ]
    );

    given.undo(entry.write().expect("its write"));

    assert_eq!(
        given.article(article_id::CITRON_VERT).allergens(),
        &Allergens::NotTyped
    );
    assert_eq!(given.recorded().len(), 2);
}

/// AC2, the same journal for an article that contains allergens: the farine T55 given épeautre
/// beside blé and a trace of sésame, journaled with its kinds and undone back to blé alone.
#[test]
fn ac2_the_kinds_and_the_traces_of_the_farine_are_journaled_and_undone_with_their_write() {
    let given = Given::new();

    let changed = given.change(
        article_id::FARINE,
        ArticleChange {
            cereals: keys(&["spelt", "wheat"]),
            traces: keys(&["sesame"]),
            ..ArticleChange::default()
        },
    );

    assert!(changed.is_ok(), "{changed:?}");
    let entry = given.recorded().pop().expect("an entry").entry;
    assert_eq!(
        entry.fields(),
        [
            FieldChange::changed(
                "allergens",
                json!({ "contained": ["gluten"], "cereals": ["wheat"], "nuts": [] }),
                json!({ "contained": ["gluten"], "cereals": ["wheat", "spelt"], "nuts": [] })
            ),
            FieldChange::changed("traces", json!([]), json!(["sesame"])),
        ]
    );

    given.undo(entry.write().expect("its write"));

    let flour = given.article(article_id::FARINE);
    let flour = flour.allergens().as_typed().expect("typed");
    assert_eq!(
        (flour.cereals(), flour.traces()),
        (vec![Cereal::Wheat], vec![])
    );
}

/// AC3: an allergen given both as contained and as a trace is refused `invalid_traces` naming it,
/// and a key that is none of the fourteen `invalid_allergen`; nothing is written.
#[test]
fn ac3_an_allergen_contained_and_a_trace_or_an_unknown_key_is_refused_and_nothing_written() {
    let given = Given::new();

    let both = given.change(
        article_id::CITRON_VERT,
        ArticleChange {
            allergens: keys(&["sulphites"]),
            traces: keys(&["sulphites"]),
            ..ArticleChange::default()
        },
    );
    let unknown = given.change(
        article_id::CITRON_VERT,
        ArticleChange {
            allergens: keys(&["citrus"]),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        both.map_err(|refusal| refusal.outcome),
        Err(ChangeArticleOutcome::InvalidTraces {
            allergens: vec![Allergen::Sulphites]
        })
    );
    assert_eq!(
        unknown.map_err(|refusal| refusal.outcome),
        Err(ChangeArticleOutcome::InvalidAllergen {
            key: "citrus".to_string()
        })
    );
    assert_eq!(
        given.article(article_id::CITRON_VERT).allergens(),
        &Allergens::NotTyped
    );
    assert!(given.recorded().is_empty());
}

/// AC4: gluten without a cereal, fruits à coque without a nut, a cereal without gluten and a nut
/// without fruits à coque are refused, nothing written; épeautre and blé read back in the order of
/// Annex II.
#[test]
fn ac4_the_kinds_are_refused_without_their_allergen_or_missing_and_read_in_the_order_of_annex_ii() {
    let given = Given::new();
    let outcome = |change: ArticleChange| {
        given
            .change(article_id::CITRON_VERT, change)
            .map_err(|refusal| refusal.outcome)
            .map(|changing| changing.article)
    };

    let gluten = outcome(ArticleChange {
        allergens: keys(&["gluten"]),
        ..ArticleChange::default()
    });
    let nuts = outcome(ArticleChange {
        allergens: keys(&["nuts"]),
        ..ArticleChange::default()
    });
    let cereal = outcome(ArticleChange {
        cereals: keys(&["wheat"]),
        ..ArticleChange::default()
    });
    let nut = outcome(ArticleChange {
        allergens: keys(&["milk"]),
        nut_kinds: keys(&["walnuts"]),
        ..ArticleChange::default()
    });

    assert_eq!(
        gluten,
        Err(ChangeArticleOutcome::KindsMissing {
            allergens: vec![Allergen::Gluten]
        })
    );
    assert_eq!(
        nuts,
        Err(ChangeArticleOutcome::KindsMissing {
            allergens: vec![Allergen::Nuts]
        })
    );
    assert_eq!(
        cereal,
        Err(ChangeArticleOutcome::KindsWithoutAllergen {
            allergens: vec![Allergen::Gluten]
        })
    );
    assert_eq!(
        nut,
        Err(ChangeArticleOutcome::KindsWithoutAllergen {
            allergens: vec![Allergen::Nuts]
        })
    );
    assert!(given.recorded().is_empty());

    let spelt_and_wheat = outcome(ArticleChange {
        allergens: keys(&["gluten"]),
        cereals: keys(&["spelt", "wheat"]),
        ..ArticleChange::default()
    })
    .expect("the change");

    let typed = spelt_and_wheat.allergens().as_typed().expect("typed");
    assert_eq!(typed.cereals(), [Cereal::Wheat, Cereal::Spelt]);
}

/// AC5: allergens given to a packaging, the boîte à tartelette, are refused `not_a_food`, nothing
/// written; a change of its name alone is not.
#[test]
fn ac5_allergens_given_to_a_packaging_are_refused_not_a_food() {
    let given = Given::new();

    let refused = given.change(
        article_id::BOITE_A_TARTELETTE,
        ArticleChange {
            allergens: keys(&[]),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        refused,
        Err(Refusal {
            outcome: ChangeArticleOutcome::NotAFood {
                field: ArticleField::Allergens,
            },
            message: "the article \"Boîte à tartelette\" is packaging, which holds no allergens"
                .to_string(),
        })
    );
    assert!(given.recorded().is_empty());
    assert_eq!(
        given.article(article_id::BOITE_A_TARTELETTE).allergens(),
        &Allergens::NotTyped
    );
}

/// An ingredient made packaging gives up its allergens, journaled with its type and given back
/// with it by the undo of its write (Claude's call, Bram can reverse it).
#[test]
fn an_ingredient_made_packaging_gives_up_its_allergens_and_gets_them_back_with_its_undo() {
    let given = Given::new();

    let changed = given.change(
        article_id::SUCRE,
        ArticleChange {
            article_type: Some(comptoir_purchasing::ArticleType::Packaging),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        changed.expect("the change").article.allergens(),
        &Allergens::NotTyped
    );
    let entry = given.recorded().pop().expect("an entry").entry;
    let names: Vec<&str> = entry.fields().iter().map(FieldChange::name).collect();
    // Its values and its name on the label go with them (CPT-26.2).
    assert_eq!(
        names,
        [
            "type",
            "allergens",
            "traces",
            "nutrition",
            "valuesSource",
            "labelName"
        ]
    );

    given.undo(entry.write().expect("its write"));

    let sugar = given.article(article_id::SUCRE);
    assert_eq!(sugar.allergens(), &Allergens::none());
    assert!(sugar.values().is_some());
    assert_eq!(sugar.label_name().map(|n| n.typed()), Some("sucre"));
}

/// The chocolat noir 64 % deleted, its deletion undone: it comes back with its allergens and its
/// trace, which its deletion journaled.
#[test]
fn an_article_deleted_comes_back_with_its_allergens_by_the_undo_of_its_deletion() {
    let given = Given::new();
    let ports = DeleteArticlePorts {
        writes: &given.unit,
        uses: &InMemoryArticleUses::default(),
        sales: &InMemoryArticleSales::default(),
    };
    let request = DeleteArticleRequest {
        id: article_id::CHOCOLAT.into(),
        actor: Actor::Person,
    };
    at_once(delete_article(ports, request))
        .expect("no failure")
        .unwrap_or_else(|refusal| panic!("the deletion: {}", refusal.message));
    let write = given
        .recorded()
        .first()
        .and_then(|recorded| recorded.entry.write())
        .expect("the write of the deletion");

    given.undo(write);

    let chocolate = given.article(article_id::CHOCOLAT);
    let chocolate = chocolate.allergens().as_typed().expect("typed");
    assert_eq!(
        (chocolate.contained(), chocolate.traces()),
        (
            vec![Allergen::Soybeans, Allergen::Milk],
            vec![Allergen::Nuts]
        )
    );
}
