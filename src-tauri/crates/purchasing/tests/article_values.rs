//! An article's nutrition values per 100 g, their source and its name on the label (CPT-26.2), on
//! the stores of Purchasing in memory holding the example data, written through the in-memory
//! write unit whose journal the stores read inside a unit: read, changed with their entry in the
//! change journal, undone with their write, and refused. Every name and figure is an example of a
//! fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{article_id, offer_id};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{Actor, ChangeAction, ChangeRecorder, FieldChange, RecordedEntry, WriteId};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{CalendarDay, Ratio, Refusal};
use comptoir_purchasing::testing::{InMemoryArticleSales, InMemoryArticleUses, InMemoryPurchasing};
use comptoir_purchasing::{
    Article, ArticleChange, ArticleChanging, ArticleField, ArticleId, ArticleReading,
    ChangeArticleOutcome, ChangeArticlePorts, ChangeArticleRequest, NutritionChange,
    UndoPurchasingWritePorts, UndoPurchasingWriteRequest, ValuesField, ValuesSource,
    change_article, undo_purchasing_write,
};
use serde_json::{Value, json};
use support::the_example_data;

/// Two days after the example data's today, at 10:00 at the venue, one hour ahead in winter.
const NOW: &str = "2026-12-02T09:00:00Z";

type Changed = Result<ArticleChanging, Refusal<ChangeArticleOutcome>>;

fn value(text: &str) -> Ratio {
    Ratio::parse(text).expect("a decimal number")
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day")
}

/// The seven values typed as a person types them, energy first, then fat, saturates,
/// carbohydrate, sugars, protein and salt, an empty text for a value not given.
fn typed(values: [&str; 7]) -> NutritionChange {
    let [energy, fat, saturates, carbohydrate, sugars, protein, salt] =
        values.map(|text| (!text.is_empty()).then(|| value(text)));
    NutritionChange {
        energy,
        fat,
        saturates,
        carbohydrate,
        sugars,
        protein,
        salt,
    }
}

/// The values of a citron vert, as an example: 30 kcal, 0,2 g of fat of which 0 g saturates,
/// 1,9 g of carbohydrate of which 1,7 g sugars, 0,7 g of protein and 0 g of salt.
const LIME: [&str; 7] = ["30", "0,2", "0", "1,9", "1,7", "0,7", "0"];

fn values_change(values: [&str; 7], source: &str) -> ArticleChange {
    ArticleChange {
        nutrition: Some(typed(values)),
        values_source: Some(source.to_string()),
        ..ArticleChange::default()
    }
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

    fn refusal(&self, id: uuid::Uuid, change: ArticleChange) -> ChangeArticleOutcome {
        self.change(id, change).expect_err("a refusal").outcome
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

    fn last_write(&self) -> WriteId {
        let recorded = self.recorded();
        let last = recorded.last().expect("an entry");
        last.entry.write().expect("the entry of a write")
    }
}

fn ratio_as_journaled(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// AC1: the chocolat noir 64 % gives 565 kcal, 41 g of fat of which 25 g saturates, 38 g of
/// carbohydrate of which 34 g sugars, 8,1 g of protein and 0,02 g of salt per 100 g, "Étiquette du
/// fournisseur" of 30 November 2026 with its preferred offer, and its name on the label with
/// "soja" and "lait" marked; the farine T55 gives "farine de blé" with "blé" marked; the citron
/// vert has no values.
#[test]
fn ac1_the_example_data_reads_with_its_values_their_source_and_its_name_on_the_label() {
    let given = Given::new();

    let chocolate = given.article(article_id::CHOCOLAT);
    let flour = given.article(article_id::FARINE);
    let lime = given.article(article_id::CITRON_VERT);

    let sourced = chocolate.values().expect("typed");
    let values = sourced.values();
    assert_eq!(
        [
            values.energy(),
            values.fat(),
            values.saturates(),
            values.carbohydrate(),
            values.sugars(),
            values.protein(),
            values.salt(),
        ],
        [
            &value("565"),
            &value("41"),
            &value("25"),
            &value("38"),
            &value("34"),
            &value("8,1"),
            &value("0,02"),
        ]
    );
    assert_eq!(
        (sourced.source(), sourced.source().name()),
        (ValuesSource::SupplierLabel, "Étiquette du fournisseur")
    );
    assert_eq!(
        (sourced.day(), sourced.offer()),
        (day("2026-11-30"), Some(offer_id::CHOCOLAT.into()))
    );
    let label = chocolate.name_on_the_label();
    assert_eq!(label.marked(), ["soja", "lait"]);
    assert_eq!(
        label.written(),
        "chocolat noir 64 % (pâte de cacao, sucre, beurre de cacao, émulsifiant : lécithine de \
         soja, lait entier en poudre)"
    );
    let label = flour.name_on_the_label();
    assert_eq!(
        (label.written().as_str(), label.marked()),
        ("farine de blé", vec!["blé"])
    );
    assert_eq!(
        flour.label_name().map(|n| n.typed()),
        Some("farine de *blé*")
    );
    assert_eq!(lime.values(), None);
    assert_eq!(lime.label_name(), None);
    assert_eq!(lime.name_on_the_label().written(), "Citron vert");
}

/// AC2: six values given to the citron vert without the salt are refused `incomplete_values`
/// naming `salt`, nothing written.
#[test]
fn ac2_six_values_without_the_salt_are_refused_incomplete_values_naming_the_salt() {
    let given = Given::new();
    let six = ["30", "0,2", "0", "1,9", "1,7", "0,7", ""];

    let refused = given.change(
        article_id::CITRON_VERT,
        values_change(six, "supplier_label"),
    );

    let refusal = refused.expect_err("a refusal");
    assert_eq!(
        refusal.outcome,
        ChangeArticleOutcome::IncompleteValues {
            missing: vec![ValuesField::Salt]
        }
    );
    assert_eq!(
        refusal.message,
        "the values are typed together, with their source, or not at all: the salt missing"
    );
    assert_eq!(refusal.outcome.field(), Some(ArticleField::Nutrition));
    assert_eq!(ValuesField::Salt.key(), "salt");
    assert_eq!(given.article(article_id::CITRON_VERT).values(), None);
    assert!(given.recorded().is_empty());
}

/// AC2: the seven given to the citron vert from its supplier's label are kept with the day of the
/// venue and its preferred offer that day, and one entry of the journal records them on the
/// fields `nutrition` and `valuesSource`; its write undone, it has no values again.
#[test]
fn ac2_the_seven_values_are_kept_with_the_day_of_the_venue_journaled_once_and_undone() {
    let given = Given::new();

    let changed = given.change(
        article_id::CITRON_VERT,
        values_change(LIME, "supplier_label"),
    );

    let changing = changed.expect("the change");
    assert_eq!(
        changing.changed_fields,
        [ArticleField::Nutrition, ArticleField::ValuesSource]
    );
    let lime = given.article(article_id::CITRON_VERT);
    let sourced = lime.values().expect("typed");
    assert_eq!(
        (sourced.source(), sourced.day(), sourced.offer()),
        (
            ValuesSource::SupplierLabel,
            day("2026-12-02"),
            Some(offer_id::CITRON_VERT.into())
        )
    );
    assert_eq!(sourced.values().fat(), &value("0,2"));
    assert_eq!(sourced.values().salt(), &value("0"));
    let recorded = given.recorded();
    assert_eq!(recorded.len(), 1);
    let entry = &recorded[0].entry;
    assert_eq!(entry.action(), ChangeAction::Changed);
    let one = || ratio_as_journaled("0", "1");
    assert_eq!(
        entry.fields(),
        [
            FieldChange::changed(
                "nutrition",
                Value::Null,
                json!({
                    "energy": ratio_as_journaled("30", "1"),
                    "fat": ratio_as_journaled("1", "5"),
                    "saturates": one(),
                    "carbohydrate": ratio_as_journaled("19", "10"),
                    "sugars": ratio_as_journaled("17", "10"),
                    "protein": ratio_as_journaled("7", "10"),
                    "salt": one(),
                })
            ),
            FieldChange::changed(
                "valuesSource",
                Value::Null,
                json!({
                    "source": "supplier_label",
                    "day": "2026-12-02",
                    "offerId": offer_id::CITRON_VERT.to_string(),
                })
            ),
        ]
    );

    given.undo(given.last_write());

    assert_eq!(given.article(article_id::CITRON_VERT).values(), None);
}

/// AC2, with choice 6: values from a reference table name no offer; zero is a value, given for
/// every one of the seven.
#[test]
fn values_from_a_reference_table_name_no_offer_and_zero_is_a_value() {
    let given = Given::new();

    let zeros = ["0", "0", "0", "0", "0", "0", "0"];
    given
        .change(
            article_id::CITRON_VERT,
            values_change(zeros, "reference_table"),
        )
        .expect("the change");

    let lime = given.article(article_id::CITRON_VERT);
    let sourced = lime.values().expect("typed");
    assert_eq!(
        (sourced.source(), sourced.offer()),
        (ValuesSource::ReferenceTable, None)
    );
    assert!(sourced.values().energy().is_zero());
}

/// Choice 6: the values given again as they were keep their day and record nothing; the source
/// changed alone takes the day of the venue and drops the offer.
#[test]
fn values_given_as_they_were_keep_their_day_and_a_new_source_takes_the_day_of_the_venue() {
    let given = Given::new();
    let chocolate = ["565", "41", "25", "38", "34", "8,10", "0,02"];

    let same = given.change(
        article_id::CHOCOLAT,
        values_change(chocolate, "supplier_label"),
    );
    let estimated = given.change(
        article_id::CHOCOLAT,
        ArticleChange {
            values_source: Some("estimated".to_string()),
            ..ArticleChange::default()
        },
    );

    assert_eq!(same.expect("the change").changed_fields, []);
    assert_eq!(
        estimated.expect("the change").changed_fields,
        [ArticleField::ValuesSource]
    );
    let read = given.article(article_id::CHOCOLAT);
    let sourced = read.values().expect("typed");
    assert_eq!(
        (sourced.source(), sourced.day(), sourced.offer()),
        (ValuesSource::Estimated, day("2026-12-02"), None)
    );
    assert_eq!(given.recorded().len(), 1);
}

/// Choice 2: the seven given empty take the values away with their source.
#[test]
fn the_seven_given_empty_take_the_values_away_with_their_source() {
    let given = Given::new();

    let changed = given.change(
        article_id::CHOCOLAT,
        ArticleChange {
            nutrition: Some(NutritionChange::default()),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        changed.expect("the change").changed_fields,
        [ArticleField::Nutrition, ArticleField::ValuesSource]
    );
    assert_eq!(given.article(article_id::CHOCOLAT).values(), None);
}

/// AC3: values whose saturates exceed the fat, whose sugars exceed the carbohydrate, or one of
/// which is below zero, are refused `invalid_values` naming the field; a name on the label with an
/// asterisk left open `invalid_label_name`; nothing written.
#[test]
fn ac3_values_out_of_their_rules_and_a_name_on_the_label_left_open_are_refused() {
    let given = Given::new();
    let lime = article_id::CITRON_VERT;
    let invalid = |field| ChangeArticleOutcome::InvalidValues { field };

    let saturates = ["30", "0,2", "0,3", "1,9", "1,7", "0,7", "0"];
    let sugars = ["30", "0,2", "0", "1,9", "2", "0,7", "0"];
    let below_zero = ["30", "0,2", "0", "1,9", "1,7", "-0,7", "0"];
    assert_eq!(
        given.refusal(lime, values_change(saturates, "supplier_label")),
        invalid(ValuesField::Saturates)
    );
    assert_eq!(
        given.refusal(lime, values_change(sugars, "supplier_label")),
        invalid(ValuesField::Sugars)
    );
    assert_eq!(
        given.refusal(lime, values_change(below_zero, "supplier_label")),
        invalid(ValuesField::Protein)
    );
    assert_eq!(
        given.refusal(lime, values_change(LIME, "label")),
        invalid(ValuesField::Source)
    );
    let refused = given.change(
        article_id::FARINE,
        ArticleChange {
            label_name: Some("farine de *blé".to_string()),
            ..ArticleChange::default()
        },
    );
    let refusal = refused.expect_err("a refusal");
    assert_eq!(refusal.outcome, ChangeArticleOutcome::InvalidLabelName);
    assert_eq!(refusal.outcome.field(), Some(ArticleField::LabelName));

    assert_eq!(given.article(lime).values(), None);
    let flour = given.article(article_id::FARINE);
    assert_eq!(
        flour.label_name().map(|n| n.typed()),
        Some("farine de *blé*")
    );
    assert!(given.recorded().is_empty());
}

/// AC4: the name on the label of the farine T55 changed to an empty text reads "Farine T55" with
/// no word marked; its write undone, "farine de *blé*" comes back.
#[test]
fn ac4_an_empty_name_on_the_label_gives_the_name_and_its_undo_brings_the_marks_back() {
    let given = Given::new();

    let changed = given.change(
        article_id::FARINE,
        ArticleChange {
            label_name: Some("   ".to_string()),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        changed.expect("the change").changed_fields,
        [ArticleField::LabelName]
    );
    let flour = given.article(article_id::FARINE);
    assert_eq!(flour.label_name(), None);
    let label = flour.name_on_the_label();
    assert_eq!(label.written(), "Farine T55");
    assert!(label.marked().is_empty());
    let recorded = given.recorded();
    assert_eq!(
        recorded[0].entry.fields(),
        [FieldChange::changed(
            "labelName",
            json!("farine de *blé*"),
            Value::Null
        )]
    );

    given.undo(given.last_write());

    let flour = given.article(article_id::FARINE);
    assert_eq!(
        flour.label_name().map(|n| n.typed()),
        Some("farine de *blé*")
    );
    assert_eq!(flour.name_on_the_label().marked(), ["blé"]);
}

/// Choice 1: values or a name on the label given to a packaging are refused `not_a_food`.
#[test]
fn values_or_a_name_on_the_label_given_to_a_packaging_are_refused_not_a_food() {
    let given = Given::new();
    let box_ = article_id::BOITE_A_TARTELETTE;

    let values = given.refusal(box_, values_change(LIME, "estimated"));
    let label_name = given.refusal(
        box_,
        ArticleChange {
            label_name: Some("boîte".to_string()),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        (values, label_name),
        (
            ChangeArticleOutcome::NotAFood {
                field: ArticleField::Nutrition
            },
            ChangeArticleOutcome::NotAFood {
                field: ArticleField::LabelName
            }
        )
    );
    assert!(given.recorded().is_empty());
}
