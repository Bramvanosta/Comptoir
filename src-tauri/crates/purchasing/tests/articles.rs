//! The cases of the TypeScript's use cases of the articles (removed in CPT-06.20), each kept, run
//! on the stores of Purchasing in memory, written through the in-memory write unit with a fixed
//! clock and given identifiers. Who writes is an example assistant, as the caller names it: each
//! entry names it. Beyond the TypeScript: the words of the types in the entries, an article resold
//! as it is that a single recipe uses refused as packaging, and the person at the station and the
//! system as actors.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, InMemoryWriteUnit, TheseIds, at_once};
use comptoir_journal::{
    Actor, ChangeAction, ChangeEntry, ChangeRecorder, EntryOutcome, FieldChange, ObjectChange,
    WriteFailure, WriteId,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Quantity, Ratio, Refusal, Unit};
use comptoir_purchasing::testing::{
    InMemoryArticleSales, InMemoryArticleUses, InMemoryArticleUsesReading, InMemoryPurchasing,
    an_article,
};
use comptoir_purchasing::{
    Article, ArticleChange, ArticleChanging, ArticleField, ArticleId, ArticleReading, ArticleType,
    ArticleUse, ChangeArticleOutcome, ChangeArticlePorts, ChangeArticleRequest, ChannelId,
    CreateArticleOutcome, CreateArticlePorts, CreateArticleRequest, DeleteArticleOutcome,
    DeleteArticlePorts, DeleteArticleRequest, NamedChannel, ReadArticleOutcome, WeightField,
    change_article, create_article, delete_article, list_articles, read_article, read_article_uses,
};
use serde_json::{Value, json};
use uuid::Uuid;

const NOW: &str = "2026-03-02T08:30:00Z";

fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

fn flour_id() -> ArticleId {
    id(0xc1).into()
}

fn second_id() -> ArticleId {
    id(0xc2).into()
}

fn unknown_id() -> ArticleId {
    id(0xc9).into()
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

fn sixty_grams() -> Quantity {
    Quantity::of(60, Unit::Gram)
}

fn sixty_grams_as_journaled() -> Value {
    json!({ "value": { "numerator": "60", "denominator": "1" }, "unit": "gram" })
}

/// An example offer that uses an article, by an example identifier.
fn an_offer_use(name: &str) -> ArticleUse {
    ArticleUse::Offer {
        id: id(0x9e1).into(),
        name: name.to_string(),
    }
}

/// An example recipe that uses an article, by an example identifier.
fn a_recipe_use(name: &str) -> ArticleUse {
    ArticleUse::Recipe {
        id: id(0x9e2).into(),
        name: name.to_string(),
    }
}

/// The stores in memory, the articles and the change journal written as one unit, and what uses
/// the articles. The articles created get the identifiers c1 then c2, the entries e1 to e4.
struct Given {
    unit: InMemoryWriteUnit<InMemoryPurchasing>,
    uses: InMemoryArticleUses,
    sales: InMemoryArticleSales,
    ids: TheseIds,
}

impl Given {
    fn new() -> Self {
        Self::with(
            InMemoryPurchasing::default(),
            InMemoryArticleUses::default(),
        )
    }

    fn used(uses: InMemoryArticleUses) -> Self {
        Self::with(InMemoryPurchasing::default(), uses)
    }

    /// No use, the articles sold where the port of the sales says.
    fn sold(sales: InMemoryArticleSales) -> Self {
        Self {
            sales,
            ..Self::new()
        }
    }

    fn with(stores: InMemoryPurchasing, uses: InMemoryArticleUses) -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(TheseIds::new((1..=6).map(entry_id))),
            example_station(),
        );
        Self {
            unit: InMemoryWriteUnit::new(stores, recorder),
            uses,
            sales: InMemoryArticleSales::default(),
            ids: TheseIds::new([id(0xc1), id(0xc2)]),
        }
    }

    fn create(
        &self,
        request: CreateArticleRequest,
    ) -> Result<Article, Refusal<CreateArticleOutcome>> {
        let ports = CreateArticlePorts {
            articles: &self.unit,
            writes: &self.unit,
            ids: &self.ids,
        };
        at_once(create_article(ports, request)).unwrap_or_else(|e| panic!("the creation: {e}"))
    }

    fn change(
        &self,
        id: ArticleId,
        change: ArticleChange,
    ) -> Result<ArticleChanging, Refusal<ChangeArticleOutcome>> {
        self.change_by(an_actor(), id, change)
            .unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn change_by(
        &self,
        actor: Actor,
        id: ArticleId,
        change: ArticleChange,
    ) -> Result<
        Result<ArticleChanging, Refusal<ChangeArticleOutcome>>,
        WriteFailure<comptoir_journal::testing::InMemoryFailure>,
    > {
        let ports = ChangeArticlePorts {
            articles: &self.unit,
            writes: &self.unit,
            uses: &self.uses,
            sales: &self.sales,
            station_time: &FixedStationTime::at(time(NOW), 1),
        };
        let request = ChangeArticleRequest { id, change, actor };
        at_once(change_article(ports, request))
    }

    fn delete(&self, id: ArticleId) -> Result<(), Refusal<DeleteArticleOutcome>> {
        self.delete_by(an_actor(), id)
    }

    fn delete_by(&self, actor: Actor, id: ArticleId) -> Result<(), Refusal<DeleteArticleOutcome>> {
        let ports = DeleteArticlePorts {
            writes: &self.unit,
            uses: &self.uses,
            sales: &self.sales,
        };
        at_once(delete_article(ports, DeleteArticleRequest { id, actor }))
            .unwrap_or_else(|e| panic!("the deletion: {e}"))
    }

    fn list(&self) -> Vec<Article> {
        at_once(list_articles(&self.unit)).unwrap_or_else(|e| panic!("the list: {e}"))
    }

    fn read(&self, id: ArticleId) -> Result<Article, Refusal<ReadArticleOutcome>> {
        at_once(read_article(&self.unit, id)).unwrap_or_else(|e| panic!("the read: {e}"))
    }

    fn uses(&self, id: ArticleId) -> Result<Vec<ArticleUse>, Refusal<ReadArticleOutcome>> {
        let reading = InMemoryArticleUsesReading {
            unit: self.unit.clone(),
            uses: self.uses.clone(),
        };
        at_once(read_article_uses(&reading, id)).unwrap_or_else(|e| panic!("the uses: {e}"))
    }

    fn entries(&self) -> Vec<ChangeEntry> {
        self.unit.recorded().into_iter().map(|r| r.entry).collect()
    }
}

/// The request that creates the example flour, an ingredient dosed in grams.
fn flour() -> CreateArticleRequest {
    CreateArticleRequest {
        name: "Farine exemple T55".to_string(),
        article_type: ArticleType::Ingredient,
        unit: Unit::Gram,
        piece_weight: None,
        litre_weight: None,
        icon: None,
        actor: an_actor(),
    }
}

fn flour_named(name: &str) -> CreateArticleRequest {
    CreateArticleRequest {
        name: name.to_string(),
        ..flour()
    }
}

fn typed(article_type: ArticleType) -> ArticleChange {
    ArticleChange {
        article_type: Some(article_type),
        ..ArticleChange::default()
    }
}

/// The entry of a change of an article, by an actor, on the example station, now.
fn entry_by(
    actor: &Actor,
    n: u128,
    object_id: ArticleId,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> ChangeEntry {
    let change = ObjectChange {
        object_kind: "article".to_string(),
        object_id: object_id.to_string(),
        action,
        fields,
    };
    ChangeEntry::of(entry_id(n), actor, example_station(), time(NOW), change)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .in_write(Some(WriteId::new(entry_id(n))))
}

/// The entry of a change of an article by the example actor.
fn entry(
    n: u128,
    object_id: ArticleId,
    action: ChangeAction,
    fields: Vec<FieldChange>,
) -> ChangeEntry {
    entry_by(&an_actor(), n, object_id, action, fields)
}

fn names_listed(given: &Given) -> Vec<String> {
    let listed = given.list();
    listed
        .iter()
        .map(|a| a.name().value().to_string())
        .collect()
}

fn refused_as_packaging(
    name: &str,
    said: &str,
    uses: &[ArticleUse],
) -> Refusal<ChangeArticleOutcome> {
    Refusal {
        outcome: ChangeArticleOutcome::ArticleUsedAsAnIngredient {
            uses: uses.to_vec(),
        },
        message: format!("the article \"{name}\" cannot become packaging: it is used by {said}"),
    }
}

// Creating an article.

#[test]
fn creates_an_article_with_a_name_a_type_and_a_unit_and_lists_it_with_them() {
    let given = Given::new();

    let result = given.create(CreateArticleRequest {
        article_type: ArticleType::Packaging,
        unit: Unit::Piece,
        ..flour_named("Boîte exemple")
    });

    let created = an_article()
        .named("Boîte exemple")
        .of_type(ArticleType::Packaging)
        .dosed_in(Unit::Piece)
        .build();
    assert_eq!(result, Ok(created.clone()));
    let listed = given.list();
    assert_eq!(listed, [created]);
    let (article_id, name) = (listed[0].id(), listed[0].name().value());
    let (article_type, unit) = (listed[0].article_type(), listed[0].unit());
    assert_eq!(
        (article_id, name, article_type, unit),
        (
            flour_id(),
            "Boîte exemple",
            ArticleType::Packaging,
            Unit::Piece
        )
    );
}

/// Beyond the TypeScript's data: "Sucre" comes before "farine" by their bytes, after it whatever
/// the case of their letters.
#[test]
fn lists_the_articles_by_their_name_whatever_the_case_of_its_letters() {
    let given = Given::new();
    given.create(flour_named("Sucre exemple")).ok();
    given.create(flour_named("farine exemple T55")).ok();

    assert_eq!(
        names_listed(&given),
        ["farine exemple T55", "Sucre exemple"]
    );
}

#[test]
fn refuses_the_name_of_an_article_in_another_letter_case_and_names_the_article() {
    let given = Given::new();
    given.create(flour()).ok();

    let result = given.create(flour_named("FARINE  exemple t55"));

    assert_eq!(
        result,
        Err(Refusal {
            outcome: CreateArticleOutcome::NameAlreadyUsed {
                existing: Some(Box::new(an_article().build())),
            },
            message: "the name is already used by the article \"Farine exemple T55\"".to_string(),
        })
    );
    assert_eq!(given.list().len(), 1);
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn records_the_creation_with_the_value_of_every_field_a_weight_in_the_exact_wire_form() {
    let given = Given::new();

    given
        .create(CreateArticleRequest {
            piece_weight: Some(sixty_grams()),
            ..flour()
        })
        .ok();

    assert_eq!(
        given.entries(),
        [entry(
            1,
            flour_id(),
            ChangeAction::Created,
            vec![
                FieldChange::created("name", json!("Farine exemple T55")),
                FieldChange::created("type", json!("ingredient")),
                FieldChange::created("unit", json!("gram")),
                FieldChange::created("pieceWeight", sixty_grams_as_journaled()),
                FieldChange::created("litreWeight", Value::Null),
                FieldChange::created("icon", json!("farine")),
            ],
        )]
    );
}

#[test]
fn refuses_a_name_that_is_not_one_and_a_weight_that_is_not_a_mass_and_keeps_nothing() {
    let given = Given::new();

    let unnamed = given.create(flour_named("  "));
    let weighed_in_litres = given.create(CreateArticleRequest {
        litre_weight: Some(Quantity::of(1, Unit::Litre)),
        ..flour()
    });

    assert_eq!(
        unnamed,
        Err(Refusal {
            outcome: CreateArticleOutcome::InvalidName,
            message: "the name of an article is empty: expected 1 to 120 characters".to_string(),
        })
    );
    assert_eq!(
        weighed_in_litres,
        Err(Refusal {
            outcome: CreateArticleOutcome::InvalidWeight {
                field: WeightField::LitreWeight,
            },
            message: "the weight of a litre is a mass, in grams or kilograms, such as 60 g: it \
                      was given in litre"
                .to_string(),
        })
    );
    let fields: Vec<_> = [unnamed, weighed_in_litres]
        .into_iter()
        .map(|result| result.err().and_then(|refusal| refusal.outcome.field()))
        .collect();
    assert_eq!(
        fields,
        [Some(ArticleField::Name), Some(ArticleField::LitreWeight)]
    );
    assert_eq!(given.list(), []);
    assert_eq!(given.entries(), []);
}

// "is given no write of an article outside the unit of work, which the type check holds": the
// compiler holds it, `ArticleReading` declaring no write. Its `compile_fail` examples are the
// crate's doctests, one for each of `add_article`, `replace_article`, `remove_article` and
// `find_article_for_change`.

// Changing an article.

#[test]
fn stores_the_weight_of_a_piece_set_on_an_article_dosed_in_grams_and_journals_the_value_before_and_after()
 {
    let given = Given::new();
    given.create(flour()).ok();

    let result = given.change(
        flour_id(),
        ArticleChange {
            piece_weight: Some(Some(sixty_grams())),
            ..ArticleChange::default()
        },
    );

    let weighed = an_article().with_piece_weight(sixty_grams()).build();
    assert_eq!(
        result,
        Ok(ArticleChanging {
            article: weighed.clone(),
            changed_fields: vec![ArticleField::PieceWeight],
        })
    );
    assert_eq!(given.read(flour_id()), Ok(weighed));
    assert_eq!(
        given.entries()[1],
        entry(
            2,
            flour_id(),
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "pieceWeight",
                Value::Null,
                sixty_grams_as_journaled()
            )],
        )
    );
}

#[test]
fn stores_the_weight_of_a_litre_set_changed_and_removed_and_journals_each_time_the_value_before_and_after_in_the_unit_it_was_given_in()
 {
    let given = Given::new();
    given.create(flour()).ok();
    let litre_weight = |weight: Option<Quantity>| ArticleChange {
        litre_weight: Some(weight),
        ..ArticleChange::default()
    };
    let a_litre_weighs = Quantity::of(Ratio::of(103, 100), Unit::Kilogram);

    let weighed = given.change(flour_id(), litre_weight(Some(a_litre_weighs.clone())));
    let then_weighs = Quantity::of(1300, Unit::Gram);
    given
        .change(flour_id(), litre_weight(Some(then_weighs)))
        .ok();
    let unweighed = given.change(flour_id(), litre_weight(None));

    assert_eq!(
        weighed,
        Ok(ArticleChanging {
            article: an_article().with_litre_weight(a_litre_weighs).build(),
            changed_fields: vec![ArticleField::LitreWeight],
        })
    );
    assert_eq!(
        unweighed.map(|changing| changing.article),
        Ok(an_article().build())
    );
    assert_eq!(given.read(flour_id()), Ok(an_article().build()));
    let in_kilograms =
        json!({ "value": { "numerator": "103", "denominator": "100" }, "unit": "kilogram" });
    let in_grams = json!({ "value": { "numerator": "1300", "denominator": "1" }, "unit": "gram" });
    let fields: Vec<Vec<FieldChange>> = given.entries()[1..]
        .iter()
        .map(|entry| entry.fields().to_vec())
        .collect();
    assert_eq!(
        fields,
        [
            vec![FieldChange::changed(
                "litreWeight",
                Value::Null,
                in_kilograms.clone()
            )],
            vec![FieldChange::changed(
                "litreWeight",
                in_kilograms,
                in_grams.clone()
            )],
            vec![FieldChange::changed("litreWeight", in_grams, Value::Null)],
        ]
    );
}

#[test]
fn journals_only_the_fields_that_changed_each_with_its_value_before_and_after() {
    let given = Given::new();
    given
        .create(CreateArticleRequest {
            piece_weight: Some(sixty_grams()),
            ..flour()
        })
        .ok();

    given
        .change(
            flour_id(),
            ArticleChange {
                name: Some("Farine exemple T65".to_string()),
                article_type: Some(ArticleType::Ingredient),
                piece_weight: Some(None),
                ..ArticleChange::default()
            },
        )
        .ok();

    assert_eq!(
        given.entries()[1].fields(),
        [
            FieldChange::changed(
                "name",
                json!("Farine exemple T55"),
                json!("Farine exemple T65")
            ),
            FieldChange::changed("pieceWeight", sixty_grams_as_journaled(), Value::Null),
        ]
    );
}

#[test]
fn records_no_entry_for_a_change_that_changes_nothing_and_answers_the_article_as_it_is() {
    let given = Given::new();
    given.create(flour()).ok();

    let result = given.change(
        flour_id(),
        ArticleChange {
            name: Some("Farine exemple T55".to_string()),
            unit: Some(Unit::Gram),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        result,
        Ok(ArticleChanging {
            article: an_article().build(),
            changed_fields: vec![],
        })
    );
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn refuses_to_turn_into_packaging_an_article_used_as_an_ingredient_names_what_uses_it_and_keeps_and_journals_nothing()
 {
    let uses = [a_recipe_use("Scone exemple"), a_recipe_use("Tarte exemple")];
    let given =
        Given::used(InMemoryArticleUses::default().used_as_an_ingredient_by(flour_id(), &uses));
    given.create(flour()).ok();

    let result = given.change(
        flour_id(),
        ArticleChange {
            name: Some("Boîte exemple".to_string()),
            ..typed(ArticleType::Packaging)
        },
    );

    let said = "the recipe \"Scone exemple\", the recipe \"Tarte exemple\"";
    assert_eq!(
        result,
        Err(refused_as_packaging("Farine exemple T55", said, &uses))
    );
    let read = given.read(flour_id()).ok();
    assert_eq!(
        read.map(|article| (article.name().value().to_string(), article.article_type())),
        Some(("Farine exemple T55".to_string(), ArticleType::Ingredient))
    );
    assert_eq!(given.entries().len(), 1);
}

/// Beyond the TypeScript: an article resold as it is that a single recipe uses as an ingredient
/// does not become packaging either, and the refusal names that recipe alone.
#[test]
fn refuses_to_turn_into_packaging_an_article_resold_as_it_is_that_a_single_recipe_uses_as_an_ingredient()
 {
    let uses = [a_recipe_use("Scone exemple")];
    let given =
        Given::used(InMemoryArticleUses::default().used_as_an_ingredient_by(flour_id(), &uses));
    given
        .create(CreateArticleRequest {
            article_type: ArticleType::ResoldAsItIs,
            ..flour_named("Confiture exemple")
        })
        .ok();

    let result = given.change(flour_id(), typed(ArticleType::Packaging));

    let said = "the recipe \"Scone exemple\"";
    assert_eq!(
        result,
        Err(refused_as_packaging("Confiture exemple", said, &uses))
    );
    let kept = given.read(flour_id()).map(|article| article.article_type());
    assert_eq!(kept, Ok(ArticleType::ResoldAsItIs));
    assert_eq!(given.entries().len(), 1);
}

/// The entries say the types by their words: `packaging`, `resold_as_it_is`.
#[test]
fn turns_into_packaging_an_article_that_offers_alone_use_and_gives_another_type_or_another_name_to_an_article_used_as_an_ingredient()
 {
    let given = Given::used(
        InMemoryArticleUses::default()
            .used_by(flour_id(), &[an_offer_use("Moulin exemple, sac, 25 kg")])
            .used_as_an_ingredient_by(second_id(), &[a_recipe_use("Scone exemple")]),
    );
    given.create(flour()).ok();
    given.create(flour_named("Confiture exemple")).ok();

    let results = [
        given.change(flour_id(), typed(ArticleType::Packaging)),
        given.change(
            second_id(),
            ArticleChange {
                name: Some("Confiture exemple de fraise".to_string()),
                ..typed(ArticleType::ResoldAsItIs)
            },
        ),
    ];

    let changed: Vec<_> = results
        .into_iter()
        .map(|result| result.map(|changing| changing.changed_fields))
        .collect();
    let (name, kind) = (ArticleField::Name, ArticleField::Type);
    assert_eq!(changed, [Ok(vec![kind]), Ok(vec![name, kind])]);
    let types: Vec<ArticleType> = given.list().iter().map(Article::article_type).collect();
    assert_eq!(types, [ArticleType::ResoldAsItIs, ArticleType::Packaging]);
    let ingredient = json!("ingredient");
    assert_eq!(
        given.entries()[2..],
        [
            entry(
                3,
                flour_id(),
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "type",
                    ingredient.clone(),
                    json!("packaging")
                )],
            ),
            entry(
                4,
                second_id(),
                ChangeAction::Changed,
                vec![
                    FieldChange::changed(
                        "name",
                        json!("Confiture exemple"),
                        json!("Confiture exemple de fraise")
                    ),
                    FieldChange::changed("type", ingredient, json!("resold_as_it_is")),
                ],
            ),
        ]
    );
}

#[test]
fn refuses_the_name_of_another_article_in_another_letter_case_and_names_that_article() {
    let given = Given::new();
    given.create(flour()).ok();
    given.create(flour_named("Sucre exemple")).ok();

    let result = given.change(
        second_id(),
        ArticleChange {
            name: Some("farine EXEMPLE T55".to_string()),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        result,
        Err(Refusal {
            outcome: ChangeArticleOutcome::NameAlreadyUsed {
                existing: Some(Box::new(an_article().build())),
            },
            message: "the name is already used by the article \"Farine exemple T55\"".to_string(),
        })
    );
    let kept = at_once(given.unit.find_article(second_id())).ok().flatten();
    assert_eq!(
        kept.map(|article| article.name().value().to_string()),
        Some("Sucre exemple".to_string())
    );
    assert_eq!(given.entries().len(), 2);
}

#[test]
fn writes_the_name_of_an_article_in_another_letter_case_which_is_its_own_name() {
    let given = Given::new();
    given.create(flour()).ok();

    let result = given.change(
        flour_id(),
        ArticleChange {
            name: Some("FARINE exemple T55".to_string()),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        result.map(|changing| changing.article.name().value().to_string()),
        Ok("FARINE exemple T55".to_string())
    );
}

#[test]
fn refuses_an_identifier_no_article_has_and_a_weight_that_is_not_above_zero() {
    let given = Given::new();
    given.create(flour()).ok();

    let unknown = given.change(
        unknown_id(),
        ArticleChange {
            name: Some("Sucre exemple".to_string()),
            ..ArticleChange::default()
        },
    );
    let weightless = given.change(
        flour_id(),
        ArticleChange {
            piece_weight: Some(Some(Quantity::of(0, Unit::Gram))),
            ..ArticleChange::default()
        },
    );

    assert_eq!(
        unknown,
        Err(Refusal {
            outcome: ChangeArticleOutcome::UnknownArticle,
            message: format!("no article has the identifier {}", unknown_id()),
        })
    );
    assert_eq!(
        weightless,
        Err(Refusal {
            outcome: ChangeArticleOutcome::InvalidWeight {
                field: WeightField::PieceWeight,
            },
            message: "the weight of a piece is a mass above zero, such as 60 g".to_string(),
        })
    );
    assert_eq!(
        weightless.err().and_then(|refusal| refusal.outcome.field()),
        Some(ArticleField::PieceWeight)
    );
    assert_eq!(given.entries().len(), 1);
}

/// AC3: the journal refuses the entry of the change, here the name of an assistant that declared
/// none, and the unit keeps neither the article changed nor any entry.
#[test]
fn keeps_the_article_as_it_was_when_the_journal_cannot_record_the_change() {
    let given = Given::with(
        InMemoryPurchasing::default().holding_article(an_article().build()),
        InMemoryArticleUses::default(),
    );
    let nameless = Actor::Assistant {
        name: "  ".to_string(),
    };

    let changing = given.change_by(nameless, flour_id(), typed(ArticleType::Packaging));

    let Err(WriteFailure::Refused(refusal)) = changing else {
        panic!("the change was not refused its entry: {changing:?}");
    };
    assert_eq!(refusal.outcome, EntryOutcome::EmptyText);
    assert_eq!(given.read(flour_id()), Ok(an_article().build()));
    assert_eq!(given.entries(), []);
}

/// AC2, beyond the TypeScript: the person at the station and the system, named after what acted,
/// are recorded as the caller gives them.
#[test]
fn records_the_person_at_the_station_and_the_system_as_the_caller_gives_them() {
    let given = Given::new();
    given.create(flour()).ok();
    let system = Actor::System {
        name: "import".to_string(),
    };

    given
        .change_by(Actor::Person, flour_id(), typed(ArticleType::Packaging))
        .ok();
    given.delete_by(system.clone(), flour_id()).ok();

    let actors: Vec<Actor> = given.entries().iter().map(|e| e.actor().clone()).collect();
    assert_eq!(actors, [an_actor(), Actor::Person, system]);
}

// Deleting an article.

#[test]
fn deletes_an_article_that_nothing_uses_which_leaves_the_list_and_journals_the_value_every_field_had()
 {
    let given = Given::new();
    given.create(flour()).ok();

    let result = given.delete(flour_id());

    assert_eq!(result, Ok(()));
    assert_eq!(given.list(), []);
    assert_eq!(
        given.entries()[1],
        entry(
            2,
            flour_id(),
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("name", json!("Farine exemple T55")),
                FieldChange::deleted("type", json!("ingredient")),
                FieldChange::deleted("unit", json!("gram")),
                FieldChange::deleted("pieceWeight", Value::Null),
                FieldChange::deleted("litreWeight", Value::Null),
                FieldChange::deleted("icon", json!("farine")),
            ],
        )
    );
}

/// CPT-10: its offers, deleted with it, no longer keep it; a recipe still does.
#[test]
fn refuses_to_delete_an_article_that_a_recipe_uses_and_names_the_recipe_not_its_offers() {
    let uses = [
        an_offer_use("Moulin exemple, sac de 25 kg"),
        a_recipe_use("Scone exemple"),
    ];
    let given = Given::used(InMemoryArticleUses::default().used_by(flour_id(), &uses));
    given.create(flour()).ok();

    let result = given.delete(flour_id());

    assert_eq!(
        result,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleInUse {
                uses: uses[1..].to_vec()
            },
            message: "the article \"Farine exemple T55\" cannot be deleted: it is used by the \
                      recipe \"Scone exemple\""
                .to_string(),
        })
    );
    assert_eq!(given.list().len(), 1);
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn refuses_to_delete_an_article_that_one_thing_alone_uses() {
    let uses = [a_recipe_use("Scone exemple")];
    let given = Given::used(InMemoryArticleUses::default().used_by(flour_id(), &uses));
    given.create(flour()).ok();

    let result = given.delete(flour_id());

    assert_eq!(
        result,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleInUse {
                uses: uses.to_vec()
            },
            message: "the article \"Farine exemple T55\" cannot be deleted: it is used by the \
                      recipe \"Scone exemple\""
                .to_string(),
        })
    );
    assert_eq!(given.list().len(), 1);
}

#[test]
fn names_the_first_three_uses_of_an_article_that_five_things_use_says_how_many_more_there_are_and_gives_all_five_beside_the_message_names_all_three_of_an_article_that_three_things_use()
 {
    let uses: Vec<ArticleUse> = ["Scone", "Cake", "Sablé", "Brioche", "Tarte"]
        .into_iter()
        .map(|recipe| a_recipe_use(&format!("{recipe} exemple")))
        .collect();
    let given = Given::used(
        InMemoryArticleUses::default()
            .used_by(flour_id(), &uses)
            .used_by(second_id(), &uses[..3]),
    );
    given.create(flour()).ok();
    given.create(flour_named("Beurre exemple")).ok();

    let of_five = given.delete(flour_id());
    let of_three = given.delete(second_id());

    let first_three =
        "the recipe \"Scone exemple\", the recipe \"Cake exemple\", the recipe \"Sablé exemple\"";
    assert_eq!(
        of_five,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleInUse { uses },
            message: format!(
                "the article \"Farine exemple T55\" cannot be deleted: it is used by {first_three} \
                 and 2 more"
            ),
        })
    );
    assert_eq!(
        of_three.err().map(|refusal| refusal.message),
        Some(format!(
            "the article \"Beurre exemple\" cannot be deleted: it is used by {first_three}"
        ))
    );
}

#[test]
fn refuses_an_identifier_no_article_has_for_a_deletion_and_for_a_read() {
    let given = Given::new();
    let message = format!("no article has the identifier {}", unknown_id());

    assert_eq!(
        given.delete(unknown_id()),
        Err(Refusal {
            outcome: DeleteArticleOutcome::UnknownArticle,
            message: message.clone(),
        })
    );
    assert_eq!(
        given.read(unknown_id()),
        Err(Refusal {
            outcome: ReadArticleOutcome::UnknownArticle,
            message,
        })
    );
    assert_eq!(given.entries(), []);
}

// Where an article is used.

#[test]
fn names_what_uses_an_article_as_its_deletion_names_it_its_offer_then_its_six_recipes_in_the_order_told_and_nothing_for_an_article_nothing_uses()
 {
    let recipes = ["Brioche", "Abricot", "Kouign", "zeste", "Mousse", "éclair"];
    let mut uses = vec![an_offer_use("Moulin exemple, sac, 25 kg")];
    uses.extend(recipes.map(|name| a_recipe_use(&format!("{name} exemple"))));
    let given = Given::used(InMemoryArticleUses::default().used_by(flour_id(), &uses));
    given.create(flour()).ok();
    given.create(flour_named("Sucre exemple")).ok();

    assert_eq!(given.uses(flour_id()), Ok(uses));
    assert_eq!(given.uses(second_id()), Ok(vec![]));
}

#[test]
fn refuses_to_tell_where_an_article_no_one_has_is_used() {
    let uses = [an_offer_use("Moulin exemple, sac, 25 kg")];
    let given = Given::used(InMemoryArticleUses::default().used_by(unknown_id(), &uses));

    assert_eq!(
        given.uses(unknown_id()),
        Err(Refusal {
            outcome: ReadArticleOutcome::UnknownArticle,
            message: format!("no article has the identifier {}", unknown_id()),
        })
    );
}

// An article sold on channels (CPT-13.2).

/// The channels Profitability would answer: Marché, then Commande, neither in the order of their
/// names.
fn the_market_and_the_order() -> [NamedChannel; 2] {
    [
        NamedChannel {
            id: ChannelId::from(id(0x0c03)),
            name: "Marché".to_string(),
        },
        NamedChannel {
            id: ChannelId::from(id(0x0c02)),
            name: "Commande".to_string(),
        },
    ]
}

/// The lemonade, an article resold as it is and dosed in pieces, sold on Marché and Commande.
fn the_lemonade_sold_on_two_channels() -> Given {
    let given = Given::sold(
        InMemoryArticleSales::default().sold_on(flour_id(), &the_market_and_the_order()),
    );
    given
        .create(CreateArticleRequest {
            article_type: ArticleType::ResoldAsItIs,
            unit: Unit::Piece,
            ..flour_named("Limonade exemple")
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
}

fn sold_on_both(becomes: &str) -> String {
    format!(
        "the article \"Limonade exemple\" cannot {becomes}: it is sold on the channel \"Commande\", \
         the channel \"Marché\""
    )
}

#[test]
fn cpt_13_2_ac5_refuses_to_delete_an_article_sold_on_two_channels_naming_both_in_the_order_of_their_names_and_deletes_and_journals_nothing()
 {
    let given = the_lemonade_sold_on_two_channels();
    let [market, order] = the_market_and_the_order();

    let result = given.delete(flour_id());

    assert_eq!(
        result,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleSold {
                channels: vec![order, market],
            },
            message: sold_on_both("be deleted"),
        })
    );
    assert!(given.read(flour_id()).is_ok());
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn cpt_13_2_ac5_refuses_to_make_packaging_an_article_sold_on_two_channels_naming_both_and_keeps_and_journals_nothing()
 {
    let given = the_lemonade_sold_on_two_channels();
    let [market, order] = the_market_and_the_order();

    assert_eq!(
        given.change(flour_id(), typed(ArticleType::Packaging)),
        Err(Refusal {
            outcome: ChangeArticleOutcome::ArticleSold {
                channels: vec![order, market],
            },
            message: sold_on_both("become packaging"),
        })
    );
    let kept = given.read(flour_id()).ok();
    assert_eq!(
        kept.map(|article| (article.article_type(), article.unit())),
        Some((ArticleType::ResoldAsItIs, Unit::Piece))
    );
    assert_eq!(given.entries().len(), 1);
}

/// CPT-6: the unit of an article changes through a change of its dose alone, which says and
/// writes what follows: a plain change of the article refuses it, sold or not, packaging or not,
/// and keeps and journals nothing.
#[test]
fn cpt_6_a_change_of_the_article_refuses_another_unit_which_changes_through_its_dose() {
    for given in [
        the_lemonade_sold_on_two_channels(),
        the_box_packing_on_two_channels(),
    ] {
        for unit in [Unit::Gram, Unit::Litre] {
            let changed = given.change(
                flour_id(),
                ArticleChange {
                    unit: Some(unit),
                    ..ArticleChange::default()
                },
            );
            assert_eq!(
                changed.map_err(|refusal| refusal.outcome),
                Err(ChangeArticleOutcome::UnitChangesThroughItsDose)
            );
        }
        let kept = given.read(flour_id()).ok();
        assert_eq!(kept.map(|article| article.unit()), Some(Unit::Piece));
        assert_eq!(given.entries().len(), 1);
    }
}

#[test]
fn cpt_13_2_an_article_sold_keeps_its_other_changes_and_one_sold_nowhere_becomes_packaging() {
    let given = the_lemonade_sold_on_two_channels();
    given.create(flour_named("Boîte exemple")).ok();

    let renamed = given.change(
        flour_id(),
        ArticleChange {
            name: Some("Limonade exemple au citron".to_string()),
            ..typed(ArticleType::Ingredient)
        },
    );
    let made_packaging = given.change(second_id(), typed(ArticleType::Packaging));

    assert!(renamed.is_ok(), "{renamed:?}");
    assert!(made_packaging.is_ok(), "{made_packaging:?}");
}

// An article used as packaging on channels (CPT-13.4).

/// The box, an article of the type packaging dosed in pieces, packing a product on Marché and on
/// Commande, as Profitability would answer: neither in the order of their names.
fn the_box_packing_on_two_channels() -> Given {
    let given = Given::sold(
        InMemoryArticleSales::default().packaging_on(flour_id(), &the_market_and_the_order()),
    );
    given
        .create(CreateArticleRequest {
            article_type: ArticleType::Packaging,
            unit: Unit::Piece,
            ..flour_named("Boîte exemple")
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
}

fn packaging_on_both(refused: &str) -> String {
    format!(
        "the article \"Boîte exemple\" cannot {refused}: it is packaging on the channel \
         \"Commande\", the channel \"Marché\""
    )
}

#[test]
fn cpt_13_4_ac5_refuses_to_delete_an_article_used_as_packaging_on_two_channels_naming_both_in_the_order_of_their_names_and_deletes_and_journals_nothing()
 {
    let given = the_box_packing_on_two_channels();
    let [market, order] = the_market_and_the_order();

    let result = given.delete(flour_id());

    assert_eq!(
        result,
        Err(Refusal {
            outcome: DeleteArticleOutcome::ArticleUsedAsPackaging {
                channels: vec![order, market],
            },
            message: packaging_on_both("be deleted"),
        })
    );
    assert!(given.read(flour_id()).is_ok());
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn cpt_13_4_ac5_refuses_to_change_the_type_of_an_article_used_as_packaging_on_two_channels_naming_both_and_keeps_and_journals_nothing()
 {
    let given = the_box_packing_on_two_channels();
    let [market, order] = the_market_and_the_order();

    let cases = [
        (typed(ArticleType::Ingredient), "stop being packaging"),
        (typed(ArticleType::ResoldAsItIs), "stop being packaging"),
    ];

    for (change, refused) in cases {
        assert_eq!(
            given.change(flour_id(), change),
            Err(Refusal {
                outcome: ChangeArticleOutcome::ArticleUsedAsPackaging {
                    channels: vec![order.clone(), market.clone()],
                },
                message: packaging_on_both(refused),
            })
        );
    }
    let kept = given.read(flour_id()).ok();
    assert_eq!(
        kept.map(|article| (article.article_type(), article.unit())),
        Some((ArticleType::Packaging, Unit::Piece))
    );
    assert_eq!(given.entries().len(), 1);
}

#[test]
fn cpt_13_4_an_article_used_as_packaging_keeps_its_other_changes_and_one_packing_nothing_changes_its_type_and_is_deleted()
 {
    let given = the_box_packing_on_two_channels();
    given
        .create(CreateArticleRequest {
            article_type: ArticleType::Packaging,
            unit: Unit::Piece,
            ..flour_named("Sachet exemple")
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let renamed = given.change(
        flour_id(),
        ArticleChange {
            name: Some("Boîte exemple à tartelette".to_string()),
            ..typed(ArticleType::Packaging)
        },
    );
    let made_an_ingredient = given.change(second_id(), typed(ArticleType::Ingredient));
    let deleted = given.delete(second_id());

    assert!(renamed.is_ok(), "{renamed:?}");
    assert!(made_an_ingredient.is_ok(), "{made_an_ingredient:?}");
    assert_eq!(deleted, Ok(()));
}
