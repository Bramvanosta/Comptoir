//! The contract of the articles: their repository and their reads (`article-repository`), the
//! articles by identifier (`articles-by-identifier`), the articles kept from deletion
//! (`articles-kept-from-deletion`) and the writes of an article with their entries
//! (`journaled-article-writes`). The cases that run units at the same time start them together;
//! a store of a database takes them one after the other, as its write unit holds the lock of
//! writing from its first statement.

use comptoir_journal::testing::{IdsInOrder, TheseIds};
use comptoir_journal::{
    ChangeAction, ChangeEntry, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteId,
    WriteUnit,
};
use comptoir_kernel::{CalendarDay, Dimension, Quantity, Ratio, Refusal, Unit};
use futures_util::future::join_all;
use serde_json::{Value, json};

use super::{
    NOW, PurchasingHarness, an_actor, an_example_write, example_id, in_a_unit, read, recorder,
    station_time, tried_in_a_unit,
};
use crate::testing::{InMemoryArticleSales, a_supplier, an_article, an_offer};
use crate::{
    Allergen, Allergens, Article, ArticleAddition, ArticleChange, ArticleField, ArticleId,
    ArticleReading, ArticleReplacement, ArticleRepository, ArticleType, ArticlesByIdentifier,
    ArticlesKeptFromDeletion, Cereal, ChangeArticleOutcome, ChangeArticlePorts,
    ChangeArticleRequest, CreateArticleOutcome, CreateArticlePorts, CreateArticleRequest,
    DeleteArticleOutcome, DeleteArticlePorts, DeleteArticleRequest, LabelName, Nut,
    NutritionChange, NutritionValues, OfferId, OfferRepository, SourcedValues, SupplierRepository,
    ValuesSource, ValuesStamp, change_article, create_article, delete_article,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_kernel::BigInt;

/// How many additions of one name the case of the additions at the same time starts.
const SAME_TIME_ADDITIONS: usize = 8;

fn id(last: u128) -> ArticleId {
    example_id(last).into()
}

fn sixty_grams() -> Quantity {
    Quantity::of(60, Unit::Gram)
}

async fn harness<H: PurchasingHarness>() -> H {
    H::new(recorder(IdsInOrder::default())).await
}

async fn find<H: PurchasingHarness>(harness: &H, id: ArticleId) -> Option<Article> {
    read(harness.unit().find_article(id).await, "the article")
}

async fn find_named<H: PurchasingHarness>(harness: &H, name: &str) -> Option<Article> {
    let name = an_article().named(name).build().name().clone();
    read(
        harness.unit().find_article_by_name(&name).await,
        "the article by its name",
    )
}

async fn add<H: PurchasingHarness>(harness: &H, article: &Article) -> ArticleAddition {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.add_article(article).await
    })
    .await
}

async fn replace<H: PurchasingHarness>(harness: &H, article: &Article) -> ArticleReplacement {
    in_a_unit(harness, async |stores: &mut H::Stores| {
        stores.replace_article(article).await
    })
    .await
}

// The repository of the articles.

/// CPT-06.2 AC1: lists an added article with its name, its type and its unit, and finds it by its
/// identifier and by its name.
pub async fn lists_an_added_article_and_finds_it_by_its_identifier_and_by_its_name<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let box_ = an_article()
        .with_id(id(0x101))
        .named("Boîte exemple")
        .of_type(ArticleType::Packaging)
        .dosed_in(Unit::Piece)
        .build();

    let addition = add(&harness, &box_).await;

    assert_eq!(addition, ArticleAddition::Added);
    let listed = read(harness.unit().list_articles().await, "the list");
    let listed = listed.into_iter().find(|a| a.id() == box_.id());
    assert_eq!(listed.as_ref(), Some(&box_));
    let fields = listed.map(|a| (a.name().value().to_string(), a.article_type(), a.unit()));
    assert_eq!(
        fields,
        Some((
            "Boîte exemple".to_string(),
            ArticleType::Packaging,
            Unit::Piece
        ))
    );
    assert_eq!(find(&harness, box_.id()).await.as_ref(), Some(&box_));
    assert_eq!(find_named(&harness, "BOÎTE exemple").await, Some(box_));
}

/// Keeps the weight of a piece and the weight of a litre exactly, each in its unit.
pub async fn keeps_the_weight_of_a_piece_and_of_a_litre_exactly_each_in_its_unit<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let cream = an_article()
        .with_id(id(0x102))
        .named("Crème exemple")
        .dosed_in(Unit::Millilitre)
        .with_piece_weight(Quantity::of(Ratio::of(125, 2), Unit::Gram))
        .with_litre_weight(Quantity::of(Ratio::of(103, 100), Unit::Kilogram))
        .build();

    add(&harness, &cream).await;

    let kept = find(&harness, cream.id()).await;
    assert_eq!(kept.as_ref(), Some(&cream));
    let piece = kept.as_ref().and_then(|a| a.piece_weight()).cloned();
    let litre = kept.as_ref().and_then(|a| a.litre_weight()).cloned();
    assert_eq!(piece, Some(Quantity::of(Ratio::of(125, 2), Unit::Gram)));
    assert_eq!(
        litre,
        Some(Quantity::of(Ratio::of(103, 100), Unit::Kilogram))
    );
}

/// AC2: keeps an article of every type, dosed in every unit, with a weight in every unit of mass.
pub async fn keeps_an_article_of_every_type_dosed_in_every_unit_with_a_weight_in_every_unit_of_mass<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let masses = Unit::ALL
        .into_iter()
        .filter(|unit| unit.dimension() == Dimension::Mass);
    let builders = ArticleType::ALL
        .into_iter()
        .map(|t| an_article().of_type(t))
        .chain(Unit::ALL.into_iter().map(|u| an_article().dosed_in(u)))
        .chain(
            masses
                .clone()
                .map(|u| an_article().with_piece_weight(Quantity::of(1, u))),
        )
        .chain(masses.map(|u| an_article().with_litre_weight(Quantity::of(1, u))));
    let of_every_kind: Vec<Article> = builders
        .zip(0x140..)
        .map(|(builder, n)| {
            builder
                .with_id(id(n))
                .named(&format!("Sorte exemple {n}"))
                .build()
        })
        .collect();

    in_a_unit(&harness, async |stores: &mut H::Stores| {
        for article in &of_every_kind {
            stores.add_article(article).await?;
        }
        Ok(())
    })
    .await;

    for article in &of_every_kind {
        assert_eq!(find(&harness, article.id()).await.as_ref(), Some(article));
    }
}

/// AC2: keeps a weight whose numerator and denominator have forty digits, the longest that travel,
/// and reads it back exactly.
pub async fn keeps_a_weight_whose_numerator_and_denominator_have_forty_digits_and_reads_it_back_exactly<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let ten_to = |power: u32| BigInt::from(10).pow(power);
    let forty_digits = Quantity::of(Ratio::of(ten_to(40) - 1, ten_to(39)), Unit::Gram);
    let precise = an_article()
        .with_id(id(0x160))
        .named("Précis exemple")
        .with_piece_weight(forty_digits.clone())
        .with_litre_weight(forty_digits)
        .build();

    add(&harness, &precise).await;

    let kept = find(&harness, precise.id()).await;
    assert_eq!(kept.as_ref(), Some(&precise));
    let piece = kept.as_ref().and_then(|a| a.piece_weight());
    let digits = piece.map(|w| {
        (
            w.value().numerator().to_string(),
            w.value().denominator().to_string(),
        )
    });
    assert_eq!(
        digits,
        Some(("9".repeat(40), format!("1{}", "0".repeat(39))))
    );
}

/// Lists every article kept, each once (beyond the TypeScript, which lists one).
pub async fn lists_every_article_kept_each_once<H: PurchasingHarness>() {
    let harness = harness::<H>().await;
    let kept: Vec<Article> = (0x170..0x173)
        .map(|n| {
            an_article()
                .with_id(id(n))
                .named(&format!("Liste exemple {n}"))
                .build()
        })
        .collect();
    for article in &kept {
        add(&harness, article).await;
    }

    let mut listed = read(harness.unit().list_articles().await, "the list");

    listed.sort_by_key(|a| a.id().to_string());
    assert_eq!(listed, kept);
}

/// An article added under the identifier of another fails its unit, which keeps nothing, and the
/// first stays: an identifier is made by the core, so a second one is a fault, never a value
/// (beyond the TypeScript).
pub async fn fails_the_unit_of_an_article_added_under_an_identifier_an_article_has_and_keeps_the_first<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let first = an_article()
        .with_id(id(0x175))
        .named("Premier exemple")
        .build();
    let second = an_article()
        .with_id(id(0x175))
        .named("Second exemple")
        .build();
    add(&harness, &first).await;

    let tried = tried_in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&second).await
    })
    .await;

    assert!(
        matches!(tried, Err(WriteFailure::Failed(_))),
        "the unit did not fail: {tried:?}"
    );
    assert_eq!(find(&harness, first.id()).await, Some(first));
    assert_eq!(find_named(&harness, "Second exemple").await, None);
}

/// Finds no article by an identifier or a name no article has.
pub async fn finds_no_article_by_an_identifier_or_a_name_no_article_has<H: PurchasingHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(find(&harness, id(0x103)).await, None);
    assert_eq!(find_named(&harness, "Absent exemple").await, None);
}

/// CPT-06.2 AC2: refuses an article whose name an article has in another letter case, an accented
/// letter too, and keeps the first.
pub async fn refuses_an_article_whose_name_an_article_has_in_another_letter_case_and_keeps_the_first<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let first = an_article()
        .with_id(id(0x104))
        .named("Éclair exemple")
        .build();
    add(&harness, &first).await;

    let second = an_article()
        .with_id(id(0x105))
        .named("éCLAIR EXEMPLE")
        .build();
    let addition = add(&harness, &second).await;

    assert_eq!(addition, ArticleAddition::NameAlreadyUsed);
    assert_eq!(find_named(&harness, "Éclair exemple").await, Some(first));
    assert_eq!(find(&harness, id(0x105)).await, None);
}

/// CPT-06.2 AC2, AC3: keeps one of the articles added with one name at the same time, and refuses
/// the others, every unit ending.
pub async fn keeps_one_of_the_articles_added_with_one_name_at_the_same_time_and_refuses_the_others<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let same_time: Vec<Article> = (0..SAME_TIME_ADDITIONS)
        .map(|n| {
            an_article()
                .with_id(id(0x110 + n as u128))
                .named("Même instant exemple")
                .build()
        })
        .collect();

    let additions = join_all(same_time.iter().map(|article| add(&harness, article))).await;

    let added = additions
        .iter()
        .filter(|a| **a == ArticleAddition::Added)
        .count();
    let refused = additions
        .iter()
        .filter(|a| **a == ArticleAddition::NameAlreadyUsed)
        .count();
    assert_eq!((added, refused), (1, SAME_TIME_ADDITIONS - 1));
}

/// CPT-06.2 AC2: refuses to replace an article by one whose name another article has in another
/// letter case, and keeps both as they were.
pub async fn refuses_to_replace_an_article_by_one_whose_name_another_article_has_and_keeps_both<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let sugar = an_article()
        .with_id(id(0x120))
        .named("Sucre exemple")
        .build();
    let salt = an_article().with_id(id(0x121)).named("Sel exemple").build();
    let renamed = an_article()
        .with_id(salt.id())
        .named("SUCRE exemple")
        .build();

    let replacement = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&sugar).await?;
        stores.add_article(&salt).await?;
        stores.replace_article(&renamed).await
    })
    .await;

    assert_eq!(replacement, ArticleReplacement::NameAlreadyUsed);
    assert_eq!(find(&harness, salt.id()).await, Some(salt));
    assert_eq!(find(&harness, sugar.id()).await, Some(sugar));
}

/// Replaces an article by one that has its own name in another letter case.
pub async fn replaces_an_article_by_one_that_has_its_own_name_in_another_letter_case<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let butter = an_article()
        .with_id(id(0x122))
        .named("Beurre exemple")
        .build();
    let rewritten = an_article()
        .with_id(id(0x122))
        .named("BEURRE exemple")
        .build();

    let replacement = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&butter).await?;
        stores.replace_article(&rewritten).await
    })
    .await;

    assert_eq!(replacement, ArticleReplacement::Replaced);
    assert_eq!(find(&harness, id(0x122)).await, Some(rewritten));
}

/// Replaces every field of an article, the type, the unit and both weights, then removes both
/// weights, and reads it back whole.
pub async fn replaces_every_field_of_an_article_then_removes_both_weights_and_reads_it_back_whole<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let syrup = an_article()
        .with_id(id(0x126))
        .named("Sirop entier exemple")
        .with_piece_weight(sixty_grams())
        .with_litre_weight(Quantity::of(1300, Unit::Gram))
        .build();
    let bottle = || {
        an_article()
            .with_id(syrup.id())
            .named("Bouteille entière exemple")
            .of_type(ArticleType::Packaging)
            .dosed_in(Unit::Litre)
    };
    let replaced = bottle()
        .with_piece_weight(Quantity::of(Ratio::of(3, 4), Unit::Kilogram))
        .with_litre_weight(Quantity::of(Ratio::of(133, 100), Unit::Kilogram))
        .build();
    let unweighed = bottle().build();
    add(&harness, &syrup).await;

    replace(&harness, &replaced).await;
    let kept_whole = find(&harness, syrup.id()).await;
    replace(&harness, &unweighed).await;

    assert_eq!(kept_whole, Some(replaced));
    assert_eq!(find(&harness, syrup.id()).await, Some(unweighed));
}

/// CPT-25.7 AC2 and AC3: keeps the icon of an article, and the icon of its replacement, read by
/// every read.
pub async fn keeps_the_icon_of_an_article_and_of_its_replacement_read_by_every_read<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let lemon = an_article()
        .with_id(id(0x127))
        .named("Citron exemple")
        .with_icon("citron")
        .build();
    let buttered = an_article()
        .with_id(lemon.id())
        .named("Citron exemple")
        .with_icon("beurre")
        .build();
    add(&harness, &lemon).await;
    let added = find(&harness, lemon.id()).await.map(|a| a.icon().as_str());

    replace(&harness, &buttered).await;

    assert_eq!(added, Some("citron"));
    let icon = |article: Option<Article>| article.map(|a| a.icon().as_str());
    assert_eq!(icon(find(&harness, lemon.id()).await), Some("beurre"));
    assert_eq!(
        icon(find_named(&harness, "citron EXEMPLE").await),
        Some("beurre")
    );
    let listed = read(harness.unit().list_articles().await, "the list");
    assert_eq!(
        icon(listed.into_iter().find(|a| a.id() == lemon.id())),
        Some("beurre")
    );
    let by_id = read(
        harness.unit().find_articles_by_ids(&[lemon.id()]).await,
        "the articles by identifier",
    );
    assert_eq!(icon(by_id.into_iter().next()), Some("beurre"));
}

/// CPT-06.2 AC3: keeps the weight of a piece set on an article dosed in grams, read for its change.
pub async fn keeps_the_weight_of_a_piece_set_on_an_article_dosed_in_grams_read_for_its_change<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let lemon = an_article()
        .with_id(id(0x123))
        .named("Citron exemple")
        .build();
    add(&harness, &lemon).await;

    let replacement = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let before = stores.find_article_for_change(lemon.id()).await?;
        let change = ArticleChange {
            piece_weight: Some(Some(sixty_grams())),
            ..ArticleChange::default()
        };
        let stamp = ValuesStamp {
            day: day_of("2026-03-02"),
            preferred_offer: None,
        };
        let changed = before.as_ref().map(|b| b.changed_by(change, &stamp));
        let outcome = match changed {
            Some(Ok(changing)) => Some(stores.replace_article(&changing.article).await?),
            _ => None,
        };
        Ok((before, outcome))
    })
    .await;

    assert_eq!(
        replacement,
        (Some(lemon.clone()), Some(ArticleReplacement::Replaced))
    );
    let weighed = an_article()
        .with_id(id(0x123))
        .named("Citron exemple")
        .with_piece_weight(sixty_grams())
        .build();
    assert_eq!(find(&harness, lemon.id()).await, Some(weighed));
}

/// Says that no article has the identifier of a replacement, reads none for a change, and keeps
/// nothing.
pub async fn says_that_no_article_has_the_identifier_of_a_replacement_reads_none_for_a_change_and_keeps_nothing<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let unknown = an_article()
        .with_id(id(0x124))
        .named("Inconnu exemple")
        .build();

    let outcome = in_a_unit(&harness, async |stores: &mut H::Stores| {
        let read = stores.find_article_for_change(unknown.id()).await?;
        Ok((read, stores.replace_article(&unknown).await?))
    })
    .await;

    assert_eq!(outcome, (None, ArticleReplacement::UnknownArticle));
    assert_eq!(find(&harness, unknown.id()).await, None);
}

/// CPT-06.2 AC4: removes an article, which leaves the list, and says that it removed none the
/// second time.
pub async fn removes_an_article_which_leaves_the_list_and_says_that_it_removed_none_the_second_time<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let vanilla = an_article()
        .with_id(id(0x125))
        .named("Vanille exemple")
        .build();
    add(&harness, &vanilla).await;

    let removals = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok([
            stores.remove_article(vanilla.id()).await?,
            stores.remove_article(vanilla.id()).await?,
        ])
    })
    .await;

    assert_eq!(removals, [true, false]);
    let listed = read(harness.unit().list_articles().await, "the list");
    assert!(!listed.contains(&vanilla), "the article is still listed");
    assert_eq!(find(&harness, vanilla.id()).await, None);
}

// The articles by identifier.

/// Read the articles the identifiers name, each once with its own identifier, name as it is
/// written and unit, and none for an identifier no article has.
pub async fn read_the_articles_the_identifiers_name_each_once_and_none_for_an_identifier_no_article_has<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let egg = an_article()
        .with_id(id(0x602))
        .named("Oeuf exemple 1")
        .dosed_in(Unit::Piece)
        .build();
    let box_ = an_article()
        .with_id(id(0x603))
        .named("Boîte exemple 1")
        .of_type(ArticleType::Packaging)
        .dosed_in(Unit::Piece)
        .build();
    let flour = an_article()
        .with_id(id(0x601))
        .named("Farine  exemple 1")
        .build();
    let milk = an_article()
        .with_id(id(0x604))
        .named("Lait exemple 1")
        .dosed_in(Unit::Litre)
        .build();
    // Kept in an order that is neither the one of their identifiers nor its reverse.
    for article in [&egg, &box_, &flour, &milk] {
        add(&harness, article).await;
    }

    let asked = [id(0x604), id(0x601), id(0x609), id(0x602), id(0x601)];
    let read_back = read(
        harness.unit().find_articles_by_ids(&asked).await,
        "the articles by identifier",
    );

    let mut by_id: Vec<(String, String, Unit)> = read_back
        .iter()
        .map(|a| (a.id().to_string(), a.name().value().to_string(), a.unit()))
        .collect();
    by_id.sort_by(|first, second| first.0.cmp(&second.0));
    let expected = |a: &Article, name: &str| (a.id().to_string(), name.to_string(), a.unit());
    assert_eq!(
        by_id,
        [
            expected(&flour, "Farine exemple 1"),
            expected(&egg, "Oeuf exemple 1"),
            expected(&milk, "Lait exemple 1"),
        ]
    );
    assert_eq!(read_back.len(), 3, "each article once");
}

/// Read no article for no identifier.
pub async fn read_no_article_for_no_identifier<H: PurchasingHarness>() {
    let harness = harness::<H>().await;
    let flour = an_article()
        .with_id(id(0x611))
        .named("Farine exemple 2")
        .build();
    add(&harness, &flour).await;

    let read_back = read(
        harness.unit().find_articles_by_ids(&[]).await,
        "the articles by identifier",
    );

    assert_eq!(read_back, []);
}

// The articles kept from deletion.

/// CPT-07.1 AC4: reads an article with its identifier, its name as it is written, its type and its
/// unit, each article with its own, and nothing for an identifier no article has; several at once
/// each once (CPT-10.3).
pub async fn reads_an_article_kept_from_deletion_each_with_its_own_fields_and_nothing_for_an_unknown_identifier<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let box_ = an_article()
        .with_id(id(0x701))
        .named("Boîte exemple 1")
        .of_type(ArticleType::Packaging)
        .dosed_in(Unit::Piece)
        .build();
    let jam = an_article()
        .with_id(id(0x702))
        .named("Confiture exemple 1")
        .of_type(ArticleType::ResoldAsItIs)
        .dosed_in(Unit::Kilogram)
        .build();
    let not_asked = an_article()
        .with_id(id(0x703))
        .named("Farine exemple 1")
        .of_type(ArticleType::Ingredient)
        .dosed_in(Unit::Kilogram)
        .build();

    let read_back = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_article(&box_).await?;
        stores.add_article(&jam).await?;
        stores.add_article(&not_asked).await?;
        let one_by_one = [
            stores.find_article_kept_from_deletion(jam.id()).await?,
            stores.find_article_kept_from_deletion(box_.id()).await?,
            stores.find_article_kept_from_deletion(id(0x709)).await?,
        ];
        let at_once = stores
            .find_articles_kept_from_deletion(&[jam.id(), id(0x709), box_.id(), jam.id()])
            .await?;
        let none_asked = stores.find_articles_kept_from_deletion(&[]).await?;
        Ok((one_by_one, at_once, none_asked))
    })
    .await;
    let (one_by_one, mut at_once, none_asked) = read_back;
    at_once.sort_by_key(|article| article.name().value().to_string());

    assert_eq!(one_by_one, [Some(jam.clone()), Some(box_.clone()), None]);
    assert_eq!(
        at_once,
        [box_, jam],
        "each once, the unknown and the one not asked left out"
    );
    assert_eq!(none_asked, []);
}

// The writes of an article with their entries.

fn entry_id(last: u128) -> uuid::Uuid {
    example_id(0x2e00 | last)
}

/// The entry of a write of an article by the example actor, now.
fn entry(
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
    ChangeEntry::of(
        entry_id(n),
        &an_actor(),
        example_station(),
        time(NOW),
        change,
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    // Each entry the first of its write, unless a case says otherwise.
    .in_write(Some(WriteId::new(entry_id(n))))
}

fn grams_as_journaled(grams: u32) -> Value {
    json!({ "value": { "numerator": grams.to_string(), "denominator": "1" }, "unit": "gram" })
}

fn create<'a, H: PurchasingHarness>(
    harness: &'a H,
    ids: &'a TheseIds,
    name: &str,
) -> impl Future<Output = Result<Result<Article, Refusal<CreateArticleOutcome>>, WriteFailure<H::Error>>>
+ 'a {
    let ports = CreateArticlePorts {
        articles: harness.unit(),
        writes: harness.unit(),
        ids,
    };
    create_article(
        ports,
        CreateArticleRequest {
            name: name.to_string(),
            article_type: ArticleType::Ingredient,
            unit: Unit::Gram,
            piece_weight: None,
            litre_weight: None,
            icon: None,
            actor: an_actor(),
        },
    )
}

async fn change_weight<H: PurchasingHarness>(
    harness: &H,
    id: ArticleId,
    grams: u32,
) -> Result<(), ChangeArticleOutcome> {
    let ports = ChangeArticlePorts {
        articles: harness.unit(),
        writes: harness.unit(),
        uses: harness.uses(),
        sales: &InMemoryArticleSales::default(),
        station_time: &station_time(),
    };
    let change = ArticleChange {
        piece_weight: Some(Some(Quantity::of(grams, Unit::Gram))),
        ..ArticleChange::default()
    };
    let request = ChangeArticleRequest {
        id,
        change,
        actor: an_actor(),
    };
    let changed = read(change_article(ports, request).await, "the change");
    changed.map(|_| ()).map_err(|refusal| refusal.outcome)
}

async fn delete<H: PurchasingHarness>(
    harness: &H,
    id: ArticleId,
) -> Result<(), Refusal<DeleteArticleOutcome>> {
    let ports = DeleteArticlePorts {
        writes: harness.unit(),
        uses: harness.uses(),
        sales: &InMemoryArticleSales::default(),
    };
    let request = DeleteArticleRequest {
        id,
        actor: an_actor(),
    };
    read(delete_article(ports, request).await, "the deletion")
}

async fn entries<H: PurchasingHarness>(harness: &H) -> Vec<ChangeEntry> {
    let recorded = harness.recorded().await;
    recorded.into_iter().map(|r| r.entry).collect()
}

/// Keeps neither the row of an article nor an entry written through its stores when its work fails
/// after both.
pub async fn keeps_neither_the_article_nor_an_entry_when_the_work_fails_after_both<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new([entry_id(1)]))).await;
    let article = an_article()
        .with_id(id(0x2c1))
        .named("Défait exemple")
        .build();
    let failure = harness.a_failure();
    let failure_said = failure.to_string();

    let unit = harness
        .unit()
        .run(
            &an_actor(),
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_article(&article).await?;
                entries.record(ObjectChange {
                    object_kind: "article".to_string(),
                    object_id: article.id().to_string(),
                    action: ChangeAction::Created,
                    fields: vec![FieldChange::created("name", json!("Défait exemple"))],
                });
                Err::<Outcome<()>, _>(failure)
            },
        )
        .await;

    match unit {
        Err(WriteFailure::Failed(e)) => assert_eq!(e.to_string(), failure_said),
        other => panic!("the unit did not fail with the failure of its work: {other:?}"),
    }
    assert_eq!(find(&harness, article.id()).await, None);
    assert_eq!(entries(&harness).await, []);
}

/// CPT-06.2 AC1, AC3, AC4: keeps the row of an article and the entry of each write together:
/// created, the weight of a piece set with its value before and after, deleted.
pub async fn keeps_the_article_and_the_entry_of_each_write_together_created_changed_deleted<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new((1..=3).map(entry_id)))).await;
    let article_id = id(0x2c2);
    let ids = TheseIds::new([article_id.into()]);

    let created = read(create(&harness, &ids, "Oeuf exemple").await, "the creation");
    let changed = change_weight(&harness, article_id, 60).await;
    let kept = find(&harness, article_id).await;
    let deleted = delete(&harness, article_id).await;

    assert!(created.is_ok(), "the creation: {created:?}");
    assert_eq!((changed, deleted), (Ok(()), Ok(())));
    assert_eq!(
        kept.and_then(|a| a.piece_weight().cloned()),
        Some(sixty_grams())
    );
    assert_eq!(find(&harness, article_id).await, None);
    assert_eq!(
        entries(&harness).await,
        [
            entry(
                1,
                article_id,
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Oeuf exemple")),
                    FieldChange::created("type", json!("ingredient")),
                    FieldChange::created("unit", json!("gram")),
                    FieldChange::created("pieceWeight", Value::Null),
                    FieldChange::created("litreWeight", Value::Null),
                    FieldChange::created("icon", json!("egg")),
                ],
            ),
            entry(
                2,
                article_id,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "pieceWeight",
                    Value::Null,
                    grams_as_journaled(60)
                )],
            ),
            entry(
                3,
                article_id,
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("name", json!("Oeuf exemple")),
                    FieldChange::deleted("type", json!("ingredient")),
                    FieldChange::deleted("unit", json!("gram")),
                    FieldChange::deleted("pieceWeight", grams_as_journaled(60)),
                    FieldChange::deleted("litreWeight", Value::Null),
                    FieldChange::deleted("icon", json!("egg")),
                ],
            ),
        ]
    );
}

/// CPT-06.2 AC2: refuses the name of an article in another letter case with that article, the unit
/// ending, and journals nothing.
pub async fn refuses_the_name_of_an_article_in_another_letter_case_with_that_article_and_journals_nothing<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new([entry_id(5), entry_id(6)]))).await;
    let ids = TheseIds::new([id(0x2c3).into(), id(0x2c4).into()]);
    read(create(&harness, &ids, "Thé exemple").await, "the creation").ok();

    let refused = read(create(&harness, &ids, "THÉ exemple").await, "the creation");

    let first = an_article().with_id(id(0x2c3)).named("Thé exemple").build();
    assert_eq!(
        refused,
        Err(Refusal {
            outcome: CreateArticleOutcome::NameAlreadyUsed {
                existing: Some(Box::new(first)),
            },
            message: "the name is already used by the article \"Thé exemple\"".to_string(),
        })
    );
    let journaled: Vec<String> = entries(&harness)
        .await
        .iter()
        .map(|e| e.object_id().to_string())
        .collect();
    assert_eq!(journaled, [id(0x2c3).to_string()]);
}

/// The fields of the entries of an action on the article, in the order of their recording.
async fn journaled<H: PurchasingHarness>(
    harness: &H,
    article_id: ArticleId,
    actions: &[ChangeAction],
) -> Vec<(ChangeAction, Vec<FieldChange>)> {
    let of_the_article = entries(harness)
        .await
        .into_iter()
        .filter(|e| e.object_id() == article_id.to_string() && actions.contains(&e.action()));
    of_the_article
        .map(|e| (e.action(), e.fields().to_vec()))
        .collect()
}

/// CPT-06.2 AC3, AC4 of CPT-06.14: applies two changes of one article made at the same time one
/// after the other, each journaling the true value before.
pub async fn applies_two_changes_of_one_article_made_at_the_same_time_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let article_id = id(0x2c5);
    let ids = TheseIds::new([article_id.into()]);
    read(
        create(&harness, &ids, "Pomme exemple").await,
        "the creation",
    )
    .ok();

    let changes = join_all([60, 70].map(|grams| change_weight(&harness, article_id, grams))).await;

    assert_eq!(changes, [Ok(()), Ok(())], "both changed");
    let changed = journaled(&harness, article_id, &[ChangeAction::Changed]).await;
    let chained = |first: u32, second: u32| {
        vec![
            (
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "pieceWeight",
                    Value::Null,
                    grams_as_journaled(first),
                )],
            ),
            (
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "pieceWeight",
                    grams_as_journaled(first),
                    grams_as_journaled(second),
                )],
            ),
        ]
    };
    assert!(
        changed == chained(60, 70) || changed == chained(70, 60),
        "the entries do not chain: {changed:?}"
    );
}

/// CPT-06.2 AC3, AC4: applies a change and a deletion of one article made at the same time one
/// after the other: the deletion journals the value the change kept, or the change finds no
/// article, never a deletion that journals the value before the change.
pub async fn applies_a_change_and_a_deletion_of_one_article_made_at_the_same_time_one_after_the_other<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let article_id = id(0x2c8);
    let ids = TheseIds::new([article_id.into()]);
    read(
        create(&harness, &ids, "Poire exemple").await,
        "the creation",
    )
    .ok();

    let (change, deletion) = futures_util::future::join(
        change_weight(&harness, article_id, 60),
        delete(&harness, article_id),
    )
    .await;

    let after = journaled(
        &harness,
        article_id,
        &[ChangeAction::Changed, ChangeAction::Deleted],
    )
    .await;
    let actions: Vec<ChangeAction> = after.iter().map(|(action, _)| *action).collect();
    let weight_deleted: Vec<FieldChange> = after
        .iter()
        .filter(|(action, _)| *action == ChangeAction::Deleted)
        .flat_map(|(_, fields)| fields.iter().filter(|f| f.name() == "pieceWeight").cloned())
        .collect();
    let seen = (change, deletion.is_ok(), actions, weight_deleted);
    let change_then_deletion = (
        Ok(()),
        true,
        vec![ChangeAction::Changed, ChangeAction::Deleted],
        vec![FieldChange::deleted("pieceWeight", grams_as_journaled(60))],
    );
    let deletion_then_nothing = (
        Err(ChangeArticleOutcome::UnknownArticle),
        true,
        vec![ChangeAction::Deleted],
        vec![FieldChange::deleted("pieceWeight", Value::Null)],
    );
    assert!(
        seen == change_then_deletion || seen == deletion_then_nothing,
        "neither the change then the deletion nor the deletion alone: {seen:?}"
    );
}

// The allergens of an article (CPT-26.1).

/// The allergens of an article containing gluten of blé and épeautre, fruits à coque of noisettes,
/// and lait, with traces of soja and sésame, as an example.
fn allergens_of_an_example() -> Allergens {
    Allergens::typed(
        [Allergen::Nuts, Allergen::Milk, Allergen::Gluten],
        [Cereal::Spelt, Cereal::Wheat],
        [Nut::Hazelnuts],
        [Allergen::Sesame, Allergen::Soybeans],
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// CPT-26.1 AC6: keeps the allergens of an article, their cereals and nuts, and its traces, read
/// back as written by every read, in the order of Annex II; an article typed with none reads so,
/// and one not typed reads not typed.
pub async fn keeps_the_allergens_their_cereals_and_nuts_and_the_traces_of_an_article_read_back_by_every_read<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let praline = an_article()
        .with_id(id(0x261))
        .named("Praliné exemple")
        .with_allergens(allergens_of_an_example())
        .build();
    let sugar = an_article()
        .with_id(id(0x262))
        .named("Sucre exemple")
        .with_allergens(Allergens::none())
        .build();
    let lime = an_article()
        .with_id(id(0x263))
        .named("Citron vert exemple")
        .build();
    for article in [&praline, &sugar, &lime] {
        add(&harness, article).await;
    }

    let allergens = |article: Option<Article>| article.map(|a| a.allergens().clone());
    let example = Some(allergens_of_an_example());
    assert_eq!(allergens(find(&harness, praline.id()).await), example);
    assert_eq!(
        allergens(find_named(&harness, "PRALINÉ exemple").await),
        example
    );
    let typed = find(&harness, praline.id()).await.expect("the article");
    let typed = typed.allergens().as_typed().expect("typed").clone();
    assert_eq!(
        (
            typed.contained(),
            typed.cereals(),
            typed.nuts(),
            typed.traces()
        ),
        (
            vec![Allergen::Gluten, Allergen::Milk, Allergen::Nuts],
            vec![Cereal::Wheat, Cereal::Spelt],
            vec![Nut::Hazelnuts],
            vec![Allergen::Soybeans, Allergen::Sesame],
        )
    );
    let listed = read(harness.unit().list_articles().await, "the list");
    let listed: Vec<(ArticleId, Allergens)> = listed
        .into_iter()
        .map(|a| (a.id(), a.allergens().clone()))
        .collect();
    for article in [&praline, &sugar, &lime] {
        assert!(
            listed.contains(&(article.id(), article.allergens().clone())),
            "{} listed with its allergens: {listed:?}",
            article.name().value()
        );
    }
    let by_id = read(
        harness
            .unit()
            .find_articles_by_ids(&[praline.id(), sugar.id(), lime.id()])
            .await,
        "the articles by identifier",
    );
    let mut by_id: Vec<Article> = by_id;
    by_id.sort_by_key(|a| a.id().to_string());
    assert_eq!(by_id, [praline.clone(), sugar.clone(), lime.clone()]);
    let for_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.find_article_for_change(praline.id()).await?,
            stores.find_article_kept_from_deletion(sugar.id()).await?,
        ))
    })
    .await;
    assert_eq!(
        (
            allergens(for_change.0),
            for_change.1.map(|a| a.allergens().clone())
        ),
        (example, Some(Allergens::none()))
    );
}

/// CPT-26.1 AC6: replaces the allergens of an article by others, then by none typed, each read back
/// as written, its other fields as they were.
pub async fn replaces_the_allergens_of_an_article_and_reads_back_those_it_was_given<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let flour = an_article()
        .with_id(id(0x264))
        .named("Farine exemple")
        .with_piece_weight(sixty_grams())
        .with_allergens(allergens_of_an_example())
        .build();
    add(&harness, &flour).await;
    let rye = Allergens::typed([Allergen::Gluten], [Cereal::Rye], [], [Allergen::Nuts])
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let of_rye = flour
        .clone()
        .with_allergens(rye.clone())
        .expect("an ingredient");
    let of_none = flour
        .clone()
        .with_allergens(Allergens::none())
        .expect("an ingredient");

    let replaced = replace(&harness, &of_rye).await;
    let read_of_rye = find(&harness, flour.id()).await;
    replace(&harness, &of_none).await;

    assert_eq!(replaced, ArticleReplacement::Replaced);
    assert_eq!(read_of_rye, Some(of_rye));
    let read_of_none = find(&harness, flour.id()).await.expect("the article");
    assert_eq!(read_of_none, of_none);
    assert_eq!(read_of_none.piece_weight(), Some(&sixty_grams()));
}

/// CPT-26.1 AC6: keeps the change of the allergens of an article and its entry together, on the
/// fields `allergens` and `traces`; its deletion journals them with the fields of its definition.
pub async fn keeps_the_change_of_the_allergens_and_its_entry_together_then_journals_them_with_its_deletion<
    H: PurchasingHarness,
>() {
    let harness = H::new(recorder(TheseIds::new((1..=3).map(entry_id)))).await;
    let article_id = id(0x265);
    let ids = TheseIds::new([article_id.into()]);
    read(
        create(&harness, &ids, "Noisette exemple").await,
        "the creation",
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let ports = ChangeArticlePorts {
        articles: harness.unit(),
        writes: harness.unit(),
        uses: harness.uses(),
        sales: &InMemoryArticleSales::default(),
        station_time: &station_time(),
    };
    let keys = |keys: &[&str]| Some(keys.iter().map(|key| (*key).to_string()).collect());
    let request = ChangeArticleRequest {
        id: article_id,
        change: ArticleChange {
            allergens: keys(&["nuts"]),
            nut_kinds: keys(&["hazelnuts"]),
            traces: keys(&["peanuts"]),
            ..ArticleChange::default()
        },
        actor: an_actor(),
    };

    let changed = read(change_article(ports, request).await, "the change");
    let kept = find(&harness, article_id).await;
    let deleted = delete(&harness, article_id).await;

    let changed = changed.map(|changing| changing.changed_fields);
    assert_eq!(
        changed,
        Ok(vec![ArticleField::Allergens, ArticleField::Traces])
    );
    let traces = kept.and_then(|a| a.allergens().as_typed().map(|t| t.traces()));
    assert_eq!(traces, Some(vec![Allergen::Peanuts]));
    assert_eq!(deleted, Ok(()));
    let allergens = json!({ "contained": ["nuts"], "cereals": [], "nuts": ["hazelnuts"] });
    assert_eq!(
        journaled(
            &harness,
            article_id,
            &[ChangeAction::Changed, ChangeAction::Deleted]
        )
        .await,
        [
            (
                ChangeAction::Changed,
                vec![
                    FieldChange::changed("allergens", Value::Null, allergens.clone()),
                    FieldChange::changed("traces", Value::Null, json!(["peanuts"])),
                ]
            ),
            (
                ChangeAction::Deleted,
                vec![
                    FieldChange::deleted("name", json!("Noisette exemple")),
                    FieldChange::deleted("type", json!("ingredient")),
                    FieldChange::deleted("unit", json!("gram")),
                    FieldChange::deleted("pieceWeight", Value::Null),
                    FieldChange::deleted("litreWeight", Value::Null),
                    FieldChange::deleted("icon", json!("nut")),
                    FieldChange::deleted("allergens", allergens),
                    FieldChange::deleted("traces", json!(["peanuts"])),
                ]
            ),
        ]
    );
}

// The values and the name on the label of an article (CPT-26.2).

/// Energy, fat, saturates, carbohydrate, sugars, protein and salt per 100 g, as typed.
fn values_of(typed: [&str; 7]) -> NutritionValues {
    let [energy, fat, saturates, carbohydrate, sugars, protein, salt] =
        typed.map(|text| Some(Ratio::parse(text).expect("a decimal number")));
    let change = NutritionChange {
        energy,
        fat,
        saturates,
        carbohydrate,
        sugars,
        protein,
        salt,
    };
    NutritionValues::typed(&change)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .expect("seven values")
}

/// The values of a praliné, as an example, with an exact third of a gram of salt.
fn values_of_an_example() -> NutritionValues {
    let values = values_of(["548", "34,5", "4,2", "51", "48,25", "8", "0"]);
    let with_a_third = NutritionChange {
        salt: Some(Ratio::of(1, 3)),
        ..NutritionChange::of(&values)
    };
    NutritionValues::typed(&with_a_third)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        .expect("seven values")
}

fn day_of(text: &str) -> CalendarDay {
    CalendarDay::parse(text).expect("a day")
}

/// An example supplier, and an offer of the article from it, preferred, kept in one unit.
async fn add_an_offer<H: PurchasingHarness>(harness: &H, article_id: ArticleId) -> OfferId {
    let supplier = a_supplier().with_id(example_id(0x2f1).into()).build();
    let offer = an_offer()
        .with_id(example_id(0x2b1).into())
        .of_article(article_id)
        .from_supplier(supplier.id())
        .preferred()
        .build();
    let actor = an_actor();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            stores.add_supplier(&supplier).await?;
            stores.add_offer(&offer).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(()))
        },
    );
    read(unit.await, "the offer");
    offer.id()
}

/// CPT-26.2 AC5: keeps the values of an article, exactly, with their source, its day and its
/// offer, and its name on the label as typed, read back by every read; an article without them
/// reads without them, its name standing for its name on the label.
pub async fn keeps_the_values_their_source_and_the_name_on_the_label_of_an_article_read_back_by_every_read<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let praline = an_article()
        .with_id(id(0x266))
        .named("Praliné exemple")
        .with_label_name("praliné (*noisettes*, sucre)")
        .build();
    add(&harness, &praline).await;
    let offer = add_an_offer(&harness, praline.id()).await;
    let sourced = SourcedValues::of(
        values_of_an_example(),
        ValuesSource::SupplierLabel,
        day_of("2026-03-02"),
        Some(offer),
    );
    let praline = praline
        .with_values(Some(sourced.clone()))
        .expect("an ingredient");
    replace(&harness, &praline).await;
    let table = an_article()
        .with_id(id(0x267))
        .named("Sucre exemple")
        .with_values(SourcedValues::of(
            values_of(["400", "0", "0", "100", "100", "0", "0"]),
            ValuesSource::ReferenceTable,
            day_of("2026-02-27"),
            None,
        ))
        .build();
    let lime = an_article()
        .with_id(id(0x268))
        .named("Citron vert exemple")
        .build();
    for article in [&table, &lime] {
        add(&harness, article).await;
    }

    let facts = |article: Option<Article>| {
        article.map(|a| {
            let label = a.label_name().map(|name| name.typed().to_string());
            (a.values().cloned(), label)
        })
    };
    let expected = Some((
        Some(sourced.clone()),
        Some("praliné (*noisettes*, sucre)".to_string()),
    ));
    assert_eq!(facts(find(&harness, praline.id()).await), expected);
    assert_eq!(
        facts(find_named(&harness, "PRALINÉ exemple").await),
        expected
    );
    let read_back = find(&harness, praline.id()).await.expect("the article");
    let values = read_back.values().expect("typed");
    assert_eq!(values.values().salt(), &Ratio::of(1, 3));
    assert_eq!(values.values().sugars(), &Ratio::of(193, 4));
    assert_eq!(read_back.name_on_the_label().marked(), ["noisettes"]);
    let listed = read(harness.unit().list_articles().await, "the list");
    for article in [&praline, &table, &lime] {
        assert!(
            listed.contains(article),
            "{} listed with its values and its name on the label: {listed:?}",
            article.name().value()
        );
    }
    let by_id = read(
        harness
            .unit()
            .find_articles_by_ids(&[praline.id(), table.id(), lime.id()])
            .await,
        "the articles by identifier",
    );
    let mut by_id: Vec<Article> = by_id;
    by_id.sort_by_key(|a| a.id().to_string());
    assert_eq!(by_id, [praline.clone(), table.clone(), lime.clone()]);
    let for_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.find_article_for_change(praline.id()).await?,
            stores.find_article_kept_from_deletion(lime.id()).await?,
        ))
    })
    .await;
    assert_eq!(facts(for_change.0), expected);
    let lime_read = for_change.1.expect("the article");
    assert_eq!((lime_read.values(), lime_read.label_name()), (None, None));
    assert_eq!(
        lime_read.name_on_the_label().written(),
        "Citron vert exemple"
    );
}

/// CPT-26.2 AC5: replaces the values of an article and its name on the label by others, then
/// takes both away, each read back as written, its other fields as they were.
pub async fn replaces_the_values_and_the_name_on_the_label_of_an_article_and_reads_back_those_it_was_given<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let flour = an_article()
        .with_id(id(0x269))
        .named("Farine exemple")
        .with_piece_weight(sixty_grams())
        .with_values(SourcedValues::of(
            values_of(["349", "1,2", "0,2", "72", "1,5", "10", "0"]),
            ValuesSource::SupplierSheet,
            day_of("2026-02-27"),
            None,
        ))
        .with_label_name("farine de *blé*")
        .build();
    add(&harness, &flour).await;
    let of_rye = flour
        .clone()
        .with_values(Some(SourcedValues::of(
            values_of(["340", "1", "0,1", "70", "1", "11", "0,01"]),
            ValuesSource::Estimated,
            day_of("2026-03-02"),
            None,
        )))
        .expect("an ingredient")
        .with_label_name(LabelName::parse("farine de *seigle*").expect("a name"))
        .expect("an ingredient");
    let bare = flour
        .clone()
        .with_values(None)
        .expect("an ingredient")
        .with_label_name(None)
        .expect("an ingredient");

    let replaced = replace(&harness, &of_rye).await;
    let read_of_rye = find(&harness, flour.id()).await;
    replace(&harness, &bare).await;

    assert_eq!(replaced, ArticleReplacement::Replaced);
    assert_eq!(read_of_rye, Some(of_rye));
    let read_bare = find(&harness, flour.id()).await.expect("the article");
    assert_eq!(read_bare, bare);
    assert_eq!(read_bare.piece_weight(), Some(&sixty_grams()));
}

/// CPT-26.2 AC5: keeps the change of the values, their source and the name on the label and its
/// entry together, on the fields `nutrition`, `valuesSource` and `labelName`, the source stamped
/// with the day at the venue and the preferred offer; its deletion journals them with the fields
/// of its definition.
pub async fn keeps_the_change_of_the_values_and_its_entry_together_then_journals_them_with_its_deletion<
    H: PurchasingHarness,
>() {
    // The creation, the offer's unit, the change, and the deletion with its offer.
    let harness = H::new(recorder(TheseIds::new((1..=8).map(entry_id)))).await;
    let article_id = id(0x26a);
    let ids = TheseIds::new([article_id.into()]);
    read(
        create(&harness, &ids, "Amande exemple").await,
        "the creation",
    )
    .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let offer = add_an_offer(&harness, article_id).await;
    let ports = ChangeArticlePorts {
        articles: harness.unit(),
        writes: harness.unit(),
        uses: harness.uses(),
        sales: &InMemoryArticleSales::default(),
        station_time: &station_time(),
    };
    let values = values_of(["600", "50", "4", "10", "4,5", "21", "0,01"]);
    let request = ChangeArticleRequest {
        id: article_id,
        change: ArticleChange {
            nutrition: Some(NutritionChange::of(&values)),
            values_source: Some("supplier_label".to_string()),
            label_name: Some("*amandes*".to_string()),
            ..ArticleChange::default()
        },
        actor: an_actor(),
    };

    let changed = read(change_article(ports, request).await, "the change");
    let kept = find(&harness, article_id).await.expect("the article");
    let deleted = delete(&harness, article_id).await;

    let changed = changed.map(|changing| changing.changed_fields);
    assert_eq!(
        changed,
        Ok(vec![
            ArticleField::Nutrition,
            ArticleField::ValuesSource,
            ArticleField::LabelName
        ])
    );
    let sourced = SourcedValues::of(
        values,
        ValuesSource::SupplierLabel,
        day_of("2026-03-02"),
        Some(offer),
    );
    assert_eq!(kept.values(), Some(&sourced));
    assert_eq!(deleted, Ok(()));
    let ratio = |numerator: &str, denominator: &str| json!({ "numerator": numerator, "denominator": denominator });
    let nutrition = json!({
        "energy": ratio("600", "1"),
        "fat": ratio("50", "1"),
        "saturates": ratio("4", "1"),
        "carbohydrate": ratio("10", "1"),
        "sugars": ratio("9", "2"),
        "protein": ratio("21", "1"),
        "salt": ratio("1", "100"),
    });
    let source = json!({
        "source": "supplier_label",
        "day": "2026-03-02",
        "offerId": offer.to_string(),
    });
    let icon = json!(kept.icon().as_str());
    let deleted_fields = journaled(&harness, article_id, &[ChangeAction::Deleted]).await;
    assert_eq!(
        journaled(&harness, article_id, &[ChangeAction::Changed]).await,
        [(
            ChangeAction::Changed,
            vec![
                FieldChange::changed("nutrition", Value::Null, nutrition.clone()),
                FieldChange::changed("valuesSource", Value::Null, source.clone()),
                FieldChange::changed("labelName", Value::Null, json!("*amandes*")),
            ]
        )]
    );
    assert_eq!(
        deleted_fields,
        [(
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("name", json!("Amande exemple")),
                FieldChange::deleted("type", json!("ingredient")),
                FieldChange::deleted("unit", json!("gram")),
                FieldChange::deleted("pieceWeight", Value::Null),
                FieldChange::deleted("litreWeight", Value::Null),
                FieldChange::deleted("icon", icon),
                FieldChange::deleted("nutrition", nutrition),
                FieldChange::deleted("valuesSource", source),
                FieldChange::deleted("labelName", json!("*amandes*")),
            ]
        )]
    );
}

/// CPT-26.16: the preferred offer named by the values of an article, deleted since, leaves its
/// identifier on them as they were typed, read back by every read (docs/decisions.md, "The
/// allergens and values of an article on SQLite").
pub async fn keeps_the_offer_of_the_values_of_an_article_once_that_offer_is_deleted<
    H: PurchasingHarness,
>() {
    let harness = harness::<H>().await;
    let hazelnut = an_article()
        .with_id(id(0x26b))
        .named("Noisette exemple")
        .build();
    add(&harness, &hazelnut).await;
    let offer = add_an_offer(&harness, hazelnut.id()).await;
    let hazelnut = hazelnut
        .with_values(Some(SourcedValues::of(
            values_of(["628", "61", "4,5", "17", "4,3", "15", "0"]),
            ValuesSource::SupplierSheet,
            day_of("2026-03-02"),
            Some(offer),
        )))
        .expect("an ingredient");
    replace(&harness, &hazelnut).await;

    let removed = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.remove_offer(offer).await
    })
    .await;

    assert!(removed, "the offer removed");
    let read_back = find(&harness, hazelnut.id()).await.expect("the article");
    assert_eq!(
        read_back.values().and_then(SourcedValues::offer),
        Some(offer)
    );
    assert_eq!(read_back, hazelnut);
    let listed = read(harness.unit().list_articles().await, "the list");
    assert!(
        listed.contains(&hazelnut),
        "listed with its offer: {listed:?}"
    );
}

/// The tests of every case of this suite for a harness: `articles_contract!(Harness, #[test] with
/// at_once)` or `articles_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! articles_contract {
    ($($form:tt)*) => {
        $crate::__purchasing_contract_tests!(articles; [$($form)*];
            lists_an_added_article_and_finds_it_by_its_identifier_and_by_its_name,
            keeps_the_weight_of_a_piece_and_of_a_litre_exactly_each_in_its_unit,
            keeps_an_article_of_every_type_dosed_in_every_unit_with_a_weight_in_every_unit_of_mass,
            keeps_a_weight_whose_numerator_and_denominator_have_forty_digits_and_reads_it_back_exactly,
            lists_every_article_kept_each_once,
            fails_the_unit_of_an_article_added_under_an_identifier_an_article_has_and_keeps_the_first,
            finds_no_article_by_an_identifier_or_a_name_no_article_has,
            refuses_an_article_whose_name_an_article_has_in_another_letter_case_and_keeps_the_first,
            keeps_one_of_the_articles_added_with_one_name_at_the_same_time_and_refuses_the_others,
            refuses_to_replace_an_article_by_one_whose_name_another_article_has_and_keeps_both,
            replaces_an_article_by_one_that_has_its_own_name_in_another_letter_case,
            replaces_every_field_of_an_article_then_removes_both_weights_and_reads_it_back_whole,
            keeps_the_icon_of_an_article_and_of_its_replacement_read_by_every_read,
            keeps_the_weight_of_a_piece_set_on_an_article_dosed_in_grams_read_for_its_change,
            says_that_no_article_has_the_identifier_of_a_replacement_reads_none_for_a_change_and_keeps_nothing,
            removes_an_article_which_leaves_the_list_and_says_that_it_removed_none_the_second_time,
            read_the_articles_the_identifiers_name_each_once_and_none_for_an_identifier_no_article_has,
            read_no_article_for_no_identifier,
            reads_an_article_kept_from_deletion_each_with_its_own_fields_and_nothing_for_an_unknown_identifier,
            keeps_neither_the_article_nor_an_entry_when_the_work_fails_after_both,
            keeps_the_article_and_the_entry_of_each_write_together_created_changed_deleted,
            refuses_the_name_of_an_article_in_another_letter_case_with_that_article_and_journals_nothing,
            applies_two_changes_of_one_article_made_at_the_same_time_one_after_the_other,
            applies_a_change_and_a_deletion_of_one_article_made_at_the_same_time_one_after_the_other,
            keeps_the_allergens_their_cereals_and_nuts_and_the_traces_of_an_article_read_back_by_every_read,
            replaces_the_allergens_of_an_article_and_reads_back_those_it_was_given,
            keeps_the_change_of_the_allergens_and_its_entry_together_then_journals_them_with_its_deletion,
            keeps_the_values_their_source_and_the_name_on_the_label_of_an_article_read_back_by_every_read,
            replaces_the_values_and_the_name_on_the_label_of_an_article_and_reads_back_those_it_was_given,
            keeps_the_change_of_the_values_and_its_entry_together_then_journals_them_with_its_deletion,
            keeps_the_offer_of_the_values_of_an_article_once_that_offer_is_deleted,
        );
    };
}
