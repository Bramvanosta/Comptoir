//! The requests to validate (CPT-16.11) as the application composes them on the example data set on
//! SQLite: asked by `Assistant exemple` through `ask_request_inner`, each operation through the use
//! case of its context, listed on top of Activité with their sentences and their count, accepted
//! and refused by the person at the station, and said by the journal. The words are those of the
//! mockups `Activite-demandes` and `Activite-demande-refusee`. Examples of a fictional pastry shop.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;
#[allow(dead_code, reason = "each test file uses a part of the support")]
mod undo_support;

use comptoir_example_data::{
    article_id, category_id, channel_id, fixed_charge_id, forecast_id, offer_id, recipe_id,
    supplier_id,
};
use comptoir_lib::commands::{
    ArticleMergeAsked, accept_request_inner, add_component_inner, add_offer_inner,
    ask_request_inner, create_article_inner, create_recipe_inner, duplicate_recipe_inner,
    list_full_costs_inner, list_requests_inner, list_shown_changes_inner,
    preview_article_merge_inner, read_request_inner, refuse_request_inner, sell_product_inner,
};
use comptoir_lib::contract::{
    CountedParts, ErrorDto, RequestDecisionWritten, ShownJournalChange, ShownRequestToDecide,
    ShownRequests,
};
use comptoir_lib::profitability::{CostsPorts, FullCostsPorts};
use serde_json::{Value, json};
use support::{arguments, id_of, json_of};
use undo_support::UndoOnSqlite;
use uuid::Uuid;

/// The example set with a copy of Pâte sucrée, `Pâte sucrée (copie)`: its identifier.
async fn with_a_copy(set: &UndoOnSqlite) -> String {
    duplicate_recipe_inner(&set.recipes.ports(), recipe_id::PATE_SUCREE)
        .await
        .expect("the copy")
        .id
}

/// A request asked by `Assistant exemple`, as the tools send it: its identifier, or its refusal.
async fn asked(set: &UndoOnSqlite, asks: Value) -> Result<String, ErrorDto> {
    ask_request_inner(&set.assistant.ports().await, arguments(asks)).await
}

/// The requests the query asks, as Activité lists them.
async fn listed(set: &UndoOnSqlite, query: Value) -> ShownRequests {
    let journal = set.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    list_requests_inner(purchasing.unit, &journal, &costs, arguments(query))
        .await
        .expect("the requests")
}

fn deletion_of(kind: &str, id: &str) -> Value {
    json!({ "asks": "deletion", "objectKind": kind, "objectId": id })
}

/// Six prices of Grossiste exemple from 1 December 2026, none priced that day yet.
fn six_prices() -> Value {
    let price = |offer: uuid::Uuid, amount: &str| json!({ "offerId": offer, "amount": amount });
    json!({
        "asks": "supplierPrices",
        "supplierId": supplier_id::GROSSISTE,
        "day": "2026-12-01",
        "prices": [
            price(offer_id::SUCRE, "14,10"),
            price(offer_id::OEUFS, "23,40"),
            price(offer_id::THE_VERT, "31,00"),
            price(offer_id::LIMONADE, "18,90"),
            price(offer_id::CAFE, "27,50"),
            price(offer_id::MATCHA, "42,00"),
        ],
    })
}

/// A recipe written whole: `Tarte amandine exemple`, four components, two of them new articles,
/// and three steps.
fn almond_tart() -> Value {
    let line = |content: Value, value: &str, unit: &str| json!({ "content": content, "quantity": { "value": value, "unit": unit } });
    let article = |id: uuid::Uuid| json!({ "kind": "article", "id": id });
    let new = |name: &str| json!({ "kind": "new_ingredient", "name": name, "unit": "gram" });
    json!({
        "asks": "wholeRecipe",
        "recipe": {
            "name": "Tarte amandine exemple",
            "yield": { "value": "8", "unit": "piece" },
            "yieldNoun": "parts",
            "lines": [
                line(json!({ "kind": "recipe", "id": recipe_id::PATE_SUCREE }), "250", "gram"),
                line(article(article_id::BEURRE), "100", "gram"),
                line(new("Poudre d'amande exemple"), "100", "gram"),
                line(new("Amandes effil\u{E9}es exemple"), "30", "gram"),
            ],
            "steps": [
                { "text": "Foncer le cercle.", "workingTime": "10" },
                { "text": "Garnir de cr\u{E8}me d'amande.", "workingTime": "5" },
                { "text": "Cuire \u{E0} 170 \u{B0}C.", "appliance": "Four exemple", "applianceTime": "30" },
            ],
        },
    })
}

/// The three requests of AC1, asked in that order: their identifiers.
async fn three_requests(set: &UndoOnSqlite, copy: &str) -> [String; 3] {
    let deletion = asked(set, deletion_of("recipe", copy))
        .await
        .expect("asked");
    let prices = asked(set, six_prices()).await.expect("asked");
    let recipe = asked(set, almond_tart()).await.expect("asked");
    [deletion, prices, recipe]
}

/// CPT-16.11 AC1: three requests asked are listed the earliest asked first (CPT-16.21, decided on
/// 2026-12-17), each with its sentence and its detail, and the count said.
#[tokio::test]
async fn ac1_three_requests_are_listed_earliest_first_with_their_sentences_and_their_count() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let [deletion, prices, recipe] = three_requests(&set, &copy).await;

    let shown = json_of(listed(&set, json!({})).await);

    assert_eq!(shown["countShown"], "3 demandes \u{E0} valider");
    assert_eq!(shown["waitingShown"], "3");
    let lines = shown["requests"].as_array().expect("the requests");
    let ids: Vec<&str> = lines
        .iter()
        .map(|line| line["id"].as_str().expect("an id"))
        .collect();
    assert_eq!(ids, [deletion.as_str(), prices.as_str(), recipe.as_str()]);
    let said = |line: &Value| {
        (
            line["actor"]["nameShown"]
                .as_str()
                .expect("its actor")
                .to_string(),
            line["verbShown"].as_str().expect("its verb").to_string(),
            line["objectShown"]
                .as_str()
                .expect("its object")
                .to_string(),
        )
    };
    assert_eq!(
        lines.iter().map(said).collect::<Vec<_>>(),
        [
            (
                "Assistant exemple",
                "demande de supprimer la recette",
                "P\u{E2}te sucr\u{E9}e (copie)"
            ),
            (
                "Assistant exemple",
                "propose de changer 6 prix de",
                "Grossiste exemple"
            ),
            (
                "Assistant exemple",
                "propose de cr\u{E9}er la recette",
                "Tarte amandine exemple"
            ),
        ]
        .map(|(actor, verb, object)| (
            actor.to_string(),
            verb.to_string(),
            object.to_string()
        ))
    );
    let detail = |line: &Value| line["detailShown"].as_str().expect("a detail").to_string();
    let time = |line: &Value| line["time"].as_str().expect("a time").to_string();
    assert_eq!(
        detail(&lines[2]),
        format!(
            "4 composants dont 2 nouveaux articles, 3 \u{E9}tapes. Demand\u{E9} \u{E0} {}.",
            time(&lines[2])
        )
    );
    assert_eq!(
        detail(&lines[1]),
        format!(
            "Sucre semoule, oeufs entiers liquides, th\u{E9} vert en vrac et 3 autres, \u{E0} partir du 1er d\u{E9}c. Demand\u{E9} \u{E0} {}.",
            time(&lines[1])
        )
    );
    assert!(
        detail(&lines[0]).ends_with(&format!("Demand\u{E9} \u{E0} {}.", time(&lines[0]))),
        "{}",
        detail(&lines[0])
    );
    assert!(lines.iter().all(|line| line["state"] == "waiting"));
}

/// A request whose operation its own rules refuse is refused at once with that refusal, as its
/// command refuses it, and nothing is written: neither the operation nor the request.
#[tokio::test]
async fn a_request_its_operation_refuses_is_refused_at_once_and_writes_nothing() {
    let set = UndoOnSqlite::new().await;
    let entries_before = set.database.recorded().await.len();

    // Pâte sucrée is used by recipes: its deletion is refused as the command refuses it.
    let in_use = asked(
        &set,
        deletion_of("recipe", &recipe_id::PATE_SUCREE.to_string()),
    )
    .await
    .expect_err("refused");
    let mut carton = six_prices();
    carton["prices"][2] = json!({ "offerId": offer_id::BEURRE_GROSSISTE, "amount": "91,00" });
    let priced = asked(&set, carton).await.expect_err("refused");

    assert_eq!(json_of(&in_use)["kind"], "recipe_in_use");
    let priced = json_of(&priced);
    assert_eq!(priced["kind"], "price_of_the_list_refused");
    assert_eq!(priced["data"]["place"], 2);
    assert_eq!(priced["data"]["reason"], "date_already_priced");
    assert_eq!(
        priced["data"]["said"],
        "Le prix 3 de la liste est refus\u{E9}\u{A0}: son offre a d\u{E9}j\u{E0} un prix ce jour-l\u{E0}."
    );
    assert_eq!(set.database.recorded().await.len(), entries_before);
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "Aucune demande \u{E0} valider"
    );
}

/// Only an assistant asks: the person at the station is refused, and an object of a kind no
/// request deletes is refused on its field.
#[tokio::test]
async fn only_an_assistant_asks_and_only_a_kind_a_request_deletes() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;

    let by_the_person = ask_request_inner(
        &set.purchasing.ports().await,
        arguments(deletion_of("recipe", &copy)),
    )
    .await
    .expect_err("refused");
    let of_a_request = asked(&set, deletion_of("request", &copy))
        .await
        .expect_err("refused");

    assert_eq!(json_of(&by_the_person)["kind"], "not_an_assistant");
    assert_eq!(json_of(&of_a_request)["data"]["field"], "objectKind");
}

/// The request accepted by the person at the station, as the command accepts it.
async fn accepted(set: &UndoOnSqlite, id: &str) -> Result<RequestDecisionWritten, ErrorDto> {
    let journal = set.journal.ports().await.expect("the journal");
    accept_request_inner(&set.purchasing.ports().await, &journal, id_of(id)).await
}

/// The request refused by the person at the station, as the command refuses it.
async fn refused(set: &UndoOnSqlite, id: &str) -> Result<RequestDecisionWritten, ErrorDto> {
    refuse_request_inner(&set.purchasing.ports().await, id_of(id)).await
}

/// A number the database answers.
async fn number(set: &UndoOnSqlite, statement: &'static str, bound: &str) -> i64 {
    sqlx::query_scalar(statement)
        .bind(bound)
        .fetch_one(set.database.pool())
        .await
        .expect("a number")
}

const RECIPES_OF_THE_ID: &str = "SELECT count(*) FROM recipe WHERE id = ?";
const ARTICLES_OF_THE_ID: &str = "SELECT count(*) FROM article WHERE id = ?";
const PRICES_OF_THE_DAY: &str = "SELECT count(*) FROM purchase_price WHERE date = ?";

/// Who, the verb, the object and the detail of a change, as the page says them.
fn line_of(change: &ShownJournalChange) -> (String, String, String, Option<String>) {
    let said = json_of(change);
    (
        said["actor"]["nameShown"]
            .as_str()
            .expect("an actor")
            .to_string(),
        said["verbShown"].as_str().unwrap_or_default().to_string(),
        said["namesShown"]["name"]
            .as_str()
            .expect("a name")
            .to_string(),
        said["detailShown"].as_str().map(str::to_string),
    )
}

/// CPT-16.11 AC2: the deletion accepted removes the copy in the write of the acceptance, the
/// request leaves the list, and the journal's first change is the deletion by the person at the
/// station, said with the assistant that asked it and when.
#[tokio::test]
async fn ac2_the_deletion_accepted_removes_the_copy_and_the_journal_says_who_asked() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let asked_at = listed(&set, json!({})).await.requests[0].time.clone();

    let written = accepted(&set, &request).await.expect("accepted");

    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 0);
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "Aucune demande \u{E0} valider"
    );
    let accepted_too = listed(&set, json!({ "states": ["accepted"] })).await;
    assert_eq!(accepted_too.requests[0].id, request);
    let changes = set.changes().await;
    let (actor, verb, object, detail) = line_of(&changes[0]);
    // CPT-16.4: the acceptance answers the write of its line, which the screen focuses.
    assert_eq!(changes[0].write, written.write);
    assert_eq!(json_of(&changes[0])["said"], "recipe");
    assert_eq!(json_of(&changes[0])["action"], "deleted");
    assert_eq!((actor.as_str(), verb.as_str()), ("Ce poste", ""));
    assert_eq!(object, "P\u{E2}te sucr\u{E9}e (copie)");
    let detail = detail.expect("a detail");
    assert!(
        detail.starts_with(&format!(
            "Demand\u{E9} par Assistant exemple \u{E0} {asked_at}."
        )),
        "{detail}"
    );
    assert!(!detail.contains("demande"), "{detail}");
    // The asking is folded into the line of its acceptance.
    assert!(
        changes
            .iter()
            .all(|change| json_of(change)["said"] != "request")
    );
}

/// CPT-16.11 AC2: a merge of "Beurre doux", made for the test, into Beurre doux 82 %, asked and
/// accepted, leaves Beurre doux 82 % with the offers of both, "Beurre doux" gone.
#[tokio::test]
async fn ac2_a_merge_accepted_keeps_the_offers_of_both_in_the_article_kept() {
    let set = UndoOnSqlite::new().await;
    let ports = set.purchasing.ports().await;
    let creation = json!({ "name": "Beurre doux", "type": "ingredient", "unit": "gram" });
    let created = create_article_inner(&ports, arguments(creation)).await;
    let merged = id_of(&created.expect("the article").id);
    let motte = json!({
        "supplierId": supplier_id::LAITERIE,
        "packSize": { "value": "5", "unit": "kilogram" },
        "packName": "motte",
    });
    let added = add_offer_inner(&ports, merged, arguments(motte)).await;
    let motte = json_of(added.expect("the offer"))["id"]
        .as_str()
        .expect("an id")
        .to_string();
    let merge = json!({
        "asks": "merge",
        "mergedArticleId": merged,
        "keptArticleId": article_id::BEURRE,
    });
    let request = asked(&set, merge).await.expect("asked");
    let line = listed(&set, json!({})).await.requests[0].clone();

    accepted(&set, &request).await.expect("accepted");

    assert_eq!(
        (line.verb_shown.as_str(), line.object_shown.as_str()),
        ("propose de fusionner", "Beurre doux")
    );
    assert!(
        line.detail_shown.starts_with("dans Beurre doux 82 %."),
        "{}",
        line.detail_shown
    );
    assert_eq!(
        number(&set, ARTICLES_OF_THE_ID, &merged.to_string()).await,
        0
    );
    let offers: Vec<String> = sqlx::query_scalar("SELECT id FROM offer WHERE article_id = ?")
        .bind(article_id::BEURRE.to_string())
        .fetch_all(set.database.pool())
        .await
        .expect("the offers");
    for offer in [
        offer_id::BEURRE_LAITERIE.to_string(),
        offer_id::BEURRE_GROSSISTE.to_string(),
        motte,
    ] {
        assert!(offers.contains(&offer), "{offer} among {offers:?}");
    }
}

/// CPT-16.11 AC3: the deletion refused writes nothing but the decision, the journal's first change
/// says the person refused it with who asked and when, and the count goes down.
#[tokio::test]
async fn ac3_the_deletion_refused_is_said_by_the_journal_and_the_count_goes_down() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let [deletion, _, _] = three_requests(&set, &copy).await;
    let asked_at = listed(&set, json!({})).await.requests[0].time.clone();

    let written = refused(&set, &deletion).await.expect("refused");

    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 1);
    let still = listed(&set, json!({})).await;
    assert_eq!(
        (still.count_shown.as_str(), still.waiting_shown.as_str()),
        ("2 demandes \u{E0} valider", "2")
    );
    let changes = set.changes().await;
    assert_eq!(
        line_of(&changes[0]),
        (
            "Ce poste".to_string(),
            "a refus\u{E9} de supprimer".to_string(),
            "P\u{E2}te sucr\u{E9}e (copie)".to_string(),
            Some(format!(
                "Demand\u{E9} par Assistant exemple \u{E0} {asked_at}. Rien n'a chang\u{E9}."
            )),
        )
    );
    assert_eq!(json_of(&changes[0])["said"], "request");
    // CPT-16.4: the refusal answers the write of its line, which the screen focuses.
    assert_eq!(changes[0].write, written.write);
    // CPT-16.21: the line of the refusal names its request, which it opens; no other line does.
    assert_eq!(changes[0].request.as_deref(), Some(deletion.as_str()));
    assert!(changes[1..].iter().all(|change| change.request.is_none()));
    // The one refused is said by its refusal; the two still waiting show only under `À valider`,
    // their askings no line of the day.
    let requests: Vec<String> = changes
        .iter()
        .filter(|change| json_of(change)["said"] == "request")
        .map(|change| line_of(change).1)
        .collect();
    assert_eq!(requests, ["a refus\u{E9} de supprimer"]);
}

/// CPT-16.11 AC4: the six prices accepted are each the price of their offer from 1 December 2026,
/// in the one write of the acceptance.
#[tokio::test]
async fn ac4_the_six_prices_accepted_are_added_in_one_write() {
    let set = UndoOnSqlite::new().await;
    let priced_before = number(&set, PRICES_OF_THE_DAY, "2026-12-01").await;
    let request = asked(&set, six_prices()).await.expect("asked");

    accepted(&set, &request).await.expect("accepted");

    assert_eq!(
        number(&set, PRICES_OF_THE_DAY, "2026-12-01").await,
        priced_before + 6
    );
    let recorded = set.database.recorded().await;
    let last = recorded.last().expect("an entry").entry.write();
    let of_the_write: Vec<&str> = recorded
        .iter()
        .filter(|recorded| recorded.entry.write() == last)
        .map(|recorded| recorded.entry.object_kind())
        .collect();
    assert_eq!(
        of_the_write,
        [["purchase-price"; 6].as_slice(), &["request"]].concat()
    );
}

/// Accepting twice: the second is refused as no longer waiting, said in French, and writes
/// nothing; refusing an accepted request too.
#[tokio::test]
async fn a_request_decided_is_never_decided_again() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    accepted(&set, &request).await.expect("accepted");
    let entries = set.database.recorded().await.len();

    let twice = accepted(&set, &request).await.expect_err("refused");
    let then_refused = refused(&set, &request).await.expect_err("refused");
    let unknown = accepted(&set, &Uuid::nil().to_string())
        .await
        .expect_err("refused");

    let twice = json_of(&twice);
    assert_eq!(twice["kind"], "no_longer_waiting");
    assert_eq!(
        twice["data"]["said"],
        "Cette demande a d\u{E9}j\u{E0} \u{E9}t\u{E9} valid\u{E9}e ou refus\u{E9}e."
    );
    assert_eq!(json_of(&then_refused)["kind"], "no_longer_waiting");
    assert_eq!(json_of(&unknown)["kind"], "unknown_request");
    assert_eq!(set.database.recorded().await.len(), entries);
}

/// Only the person decides: the assistant that asked is refused as no person.
#[tokio::test]
async fn only_the_person_decides() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let journal = set.journal.ports().await.expect("the journal");

    let by_the_assistant =
        accept_request_inner(&set.assistant.ports().await, &journal, id_of(&request))
            .await
            .expect_err("refused");

    assert_eq!(json_of(&by_the_assistant)["kind"], "not_a_person");
    assert_eq!(
        json_of(&by_the_assistant)["data"]["said"],
        "Seule une personne valide ou refuse une demande."
    );
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "1 demande \u{E0} valider"
    );
}

/// An operation its own rules refuse at the acceptance, the copy nested in a recipe since, refuses
/// the acceptance as its command refuses, writes nothing, and leaves the request waiting.
#[tokio::test]
async fn an_operation_refused_at_the_acceptance_writes_nothing_and_leaves_the_request_waiting() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let creation =
        json!({ "name": "Tarte essai exemple", "yield": { "value": "1", "unit": "kilogram" } });
    let tart = create_recipe_inner(&set.recipes.ports(), arguments(creation))
        .await
        .expect("the recipe");
    let nested = json!({ "recipeId": copy, "quantity": { "value": "200", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&tart.id), arguments(nested))
        .await
        .expect("the copy nested");
    let entries = set.database.recorded().await.len();

    let refusal = json_of(accepted(&set, &request).await.expect_err("refused"));

    assert_eq!(refusal["kind"], "operation_refused");
    assert_eq!(refusal["data"]["refused"]["kind"], "recipe_in_use");
    let uses = refusal["data"]["refused"]["data"]["usesShown"]
        .as_str()
        .expect("the recipes");
    assert!(uses.contains("Tarte essai exemple"));
    assert_eq!(
        refusal["data"]["said"],
        format!(
            "Cette recette ne peut pas \u{EA}tre supprim\u{E9}e tant qu'elle est utilis\u{E9}e dans {uses}. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."
        )
    );
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 1);
    let still = listed(&set, json!({})).await;
    assert_eq!(
        (still.requests[0].id.as_str(), still.count_shown.as_str()),
        (request.as_str(), "1 demande \u{E0} valider")
    );
}

/// CPT-16.4: a recipe sold since it was asked refuses the acceptance of its deletion, said in
/// French with the channels that sell it, the refusal of its command kept beside; nothing is
/// written and the request still waits.
#[tokio::test]
async fn a_recipe_sold_since_the_asking_refuses_the_acceptance_said_in_french() {
    let set = UndoOnSqlite::new().await;
    // A recipe in pieces, which a channel sells, made for the test and sold after it was asked.
    let creation = json!({
        "name": "Tarte fine exemple",
        "yield": { "value": "8", "unit": "piece" },
        "yieldNoun": "parts",
    });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let tartlets = created.expect("the recipe").id;
    let request = asked(&set, deletion_of("recipe", &tartlets))
        .await
        .expect("asked");
    let sale = json!({
        "product": { "kind": "recipe", "id": tartlets },
        "price": "4,50",
        "vatRate": "",
        "packaging": [],
    });
    sell_product_inner(
        &set.venue.ports().await,
        channel_id::COMMANDE,
        arguments(sale),
    )
    .await
    .expect("the recipe sold");
    let inspector = json_of(
        read(&set, &request)
            .await
            .not_accepted
            .expect("not accepted"),
    );
    let entries = set.database.recorded().await.len();

    let refusal = json_of(accepted(&set, &request).await.expect_err("refused"));

    assert_eq!(refusal["kind"], "operation_refused");
    assert_eq!(refusal["data"]["refused"]["kind"], "recipe_sold");
    // The inspector says the same sentence before the person answers.
    assert_eq!(inspector["refused"]["kind"], "recipe_sold");
    assert_eq!(inspector["said"], refusal["data"]["said"]);
    let channels = refusal["data"]["refused"]["data"]["channelsShown"]
        .as_str()
        .expect("the channels");
    assert_eq!(
        refusal["data"]["said"],
        format!(
            "Cette recette ne peut pas \u{EA}tre supprim\u{E9}e tant qu'elle est vendue sur {channels}. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."
        )
    );
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "1 demande \u{E0} valider"
    );
}

/// CPT-16.4: an operation that refuses on what its arguments name, a sale no longer there, is
/// refused as the operation's (`operation_refused`), its `invalid_input` kept beside, and not as
/// an answer that was not sent; the inspector says it before the person answers.
#[tokio::test]
async fn a_sale_no_longer_there_refuses_the_acceptance_as_its_operation() {
    let set = UndoOnSqlite::new().await;
    // A recipe made for the test and sold, whose sale is asked off, then gone from the database
    // with no entry, as no write of the journal says it.
    let creation = json!({
        "name": "Tarte fine exemple",
        "yield": { "value": "8", "unit": "piece" },
        "yieldNoun": "parts",
    });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let tartlets = created.expect("the recipe").id;
    let sale = json!({
        "product": { "kind": "recipe", "id": tartlets },
        "price": "4,50",
        "vatRate": "",
        "packaging": [],
    });
    let sold = sell_product_inner(
        &set.venue.ports().await,
        channel_id::COMMANDE,
        arguments(sale),
    )
    .await
    .expect("the recipe sold");
    let request = asked(&set, deletion_of("sale", &sold.id))
        .await
        .expect("asked");
    sqlx::query("DELETE FROM sale WHERE id = ?")
        .bind(&sold.id)
        .execute(set.database.pool())
        .await
        .expect("the sale gone");
    let inspector = json_of(
        read(&set, &request)
            .await
            .not_accepted
            .expect("not accepted"),
    );
    let entries = set.database.recorded().await.len();

    let refusal = json_of(accepted(&set, &request).await.expect_err("refused"));

    assert_eq!(refusal["kind"], "operation_refused");
    assert_eq!(refusal["data"]["refused"]["kind"], "invalid_input");
    assert_eq!(refusal["data"]["refused"]["data"]["field"], "id");
    assert_eq!(inspector["refused"], refusal["data"]["refused"]);
    // The inspector says what the acceptance would do, the row what it did.
    assert_eq!(
        inspector["said"],
        "Son op\u{E9}ration serait refus\u{E9}e maintenant. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."
    );
    assert_eq!(
        refusal["data"]["said"],
        "Son op\u{E9}ration est refus\u{E9}e maintenant. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."
    );
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "1 demande \u{E0} valider"
    );
}

/// A later change of the object of a request refuses its acceptance, said by the journal, writes
/// nothing, and leaves the request waiting, which can still be refused.
#[tokio::test]
async fn a_change_since_the_asking_refuses_the_acceptance_and_the_request_can_still_be_refused() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let flour =
        json!({ "articleId": article_id::FARINE, "quantity": { "value": "20", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&copy), arguments(flour))
        .await
        .expect("a component added to the copy");
    let entries = set.database.recorded().await.len();

    let refusal = json_of(accepted(&set, &request).await.expect_err("refused"));

    assert_eq!(refusal["kind"], "changed_since");
    let said = refusal["data"]["said"].as_str().expect("a sentence");
    assert!(
        said.ends_with(
            "a chang\u{E9} depuis, \u{E0} 12:00. La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."
        ),
        "{said}"
    );
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 1);
    refused(&set, &request).await.expect("still refused");
}

/// A refusal writes nothing but the decision: the copy, its components and its steps are kept.
#[tokio::test]
async fn a_refusal_writes_nothing_but_its_decision() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let before = set.database.recorded().await.len();

    refused(&set, &request).await.expect("refused");

    let recorded = set.database.recorded().await;
    let written: Vec<(&str, &str)> = recorded[before..]
        .iter()
        .map(|recorded| (recorded.entry.object_kind(), recorded.entry.object_id()))
        .collect();
    assert_eq!(written, [("request", request.as_str())]);
    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 1);
}

/// CPT-16.11 AC6: the write of an acceptance undone through `undo_write` brings the copy back,
/// leaves the entries of the request in that write as they are, and the request stays accepted,
/// never waiting again.
#[tokio::test]
async fn ac6_the_undo_of_an_acceptance_undoes_the_operation_and_leaves_the_request_accepted() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    accepted(&set, &request).await.expect("accepted");
    let acceptance = set.latest_write().await;
    let before = set.database.recorded().await;

    set.undone(acceptance).await.expect("the acceptance undone");

    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 1);
    let recorded = set.database.recorded().await;
    assert_eq!(recorded[..before.len()], before[..]);
    let written: Vec<&str> = recorded[before.len()..]
        .iter()
        .map(|recorded| recorded.entry.object_kind())
        .collect();
    assert!(!written.is_empty());
    assert!(!written.contains(&"request"), "{written:?}");
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "Aucune demande \u{E0} valider"
    );
    let accepted_still = listed(&set, json!({ "states": ["accepted"] })).await;
    assert_eq!(accepted_still.requests[0].id, request);
    let again = json_of(accepted(&set, &request).await.expect_err("refused"));
    assert_eq!(again["kind"], "no_longer_waiting");
}

/// A recipe written whole, accepted, is created with its new articles in the write of the
/// acceptance, as a draft kept is created, the write told by the recipe and who asked it.
#[tokio::test]
async fn a_recipe_written_whole_accepted_is_created_with_its_new_articles() {
    let set = UndoOnSqlite::new().await;
    let request = asked(&set, almond_tart()).await.expect("asked");

    accepted(&set, &request).await.expect("accepted");

    let recipes = "SELECT count(*) FROM recipe WHERE name = ?";
    let articles = "SELECT count(*) FROM article WHERE name = ?";
    assert_eq!(number(&set, recipes, "Tarte amandine exemple").await, 1);
    assert_eq!(number(&set, articles, "Poudre d'amande exemple").await, 1);
    let told = json_of(&set.changes().await[0]);
    assert_eq!(
        (&told["said"], &told["action"]),
        (&json!("recipe"), &json!("created"))
    );
    let detail = told["detailShown"].as_str().unwrap_or_default();
    assert!(
        detail.starts_with("Demand\u{E9} par Assistant exemple"),
        "{detail}"
    );
}

/// A page asked after a mark says as many changes added as it shows: an asking, which is no line
/// of the day, is not counted.
#[tokio::test]
async fn a_next_page_counts_the_changes_it_shows_not_the_askings_it_leaves_out() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let ports = set.purchasing.ports().await;
    for made in 0..50 {
        let article = json!({ "name": format!("Article exemple {made}"), "type": "ingredient", "unit": "gram" });
        create_article_inner(&ports, arguments(article))
            .await
            .expect("the article");
    }
    let journal = set.journal.ports().await.expect("the journal");
    let first = list_shown_changes_inner(&journal, arguments(json!({})))
        .await
        .expect("the first page");
    let next = first.next.expect("a mark");

    let second = list_shown_changes_inner(&journal, arguments(json!({ "after": next })))
        .await
        .expect("the second page");

    let shown: usize = second.days.iter().map(|day| day.changes.len()).sum();
    assert!(shown > 0);
    let plural = if shown == 1 {
        "modification"
    } else {
        "modifications"
    };
    assert_eq!(
        second.added_shown,
        Some(format!("{shown} {plural} de plus."))
    );
    assert!(
        second
            .days
            .iter()
            .flat_map(|day| &day.changes)
            .all(|change| json_of(change)["said"] != "request")
    );
}

/// The write of an asking undone answers `not_undoable` with the sentence the core writes, and
/// leaves the request waiting; the sheet of the undo reads the same refusal.
#[tokio::test]
async fn the_undo_of_an_asking_is_refused_and_the_request_still_waits() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let asking = set.latest_write().await;
    let before = set.database.recorded().await;

    let undone = json_of(set.undone(asking).await.expect_err("refused"));
    let read = json_of(set.read_to_undo(asking).await.expect("the sheet"));

    let said = "Une demande ne s'annule pas : elle s'accepte ou se refuse.";
    assert_eq!(undone["kind"], "write_not_undone");
    assert_eq!(
        (&undone["data"]["reason"], &undone["data"]["said"]),
        (&json!("not_undoable"), &json!(said))
    );
    assert_eq!(
        read["notUndone"],
        json!({ "reason": "not_undoable", "said": said })
    );
    assert_eq!(set.database.recorded().await, before);
    let waiting = listed(&set, json!({})).await;
    assert_eq!(waiting.requests[0].id, request);
}

/// The write of a refusal undone answers `not_undoable` with the sentence the core writes, and the
/// request stays refused.
#[tokio::test]
async fn the_undo_of_a_refusal_is_refused_and_the_request_stays_refused() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    refused(&set, &request).await.expect("refused");
    let refusal = set.latest_write().await;
    let before = set.database.recorded().await;

    let undone = json_of(set.undone(refusal).await.expect_err("refused"));

    assert_eq!(undone["kind"], "write_not_undone");
    assert_eq!(undone["data"]["reason"], "not_undoable");
    assert_eq!(
        undone["data"]["said"],
        "Un refus ne s'annule pas : la demande reste refus\u{E9}e."
    );
    assert_eq!(set.database.recorded().await, before);
    let still = listed(&set, json!({ "states": ["refused"] })).await;
    assert_eq!(still.requests[0].id, request);
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "Aucune demande \u{E0} valider"
    );
}

/// The asking of a request decided since, refused or accepted, undone answers `not_undoable` with
/// the sentence of an asking, never that its decision changed it since, which does not undo either;
/// the sheet of the undo says the same.
#[tokio::test]
async fn the_undo_of_the_asking_of_a_request_decided_since_is_refused_as_an_asking() {
    let said = "Une demande ne s'annule pas : elle s'accepte ou se refuse.";
    for accept in [false, true] {
        let set = UndoOnSqlite::new().await;
        let copy = with_a_copy(&set).await;
        let request = asked(&set, deletion_of("recipe", &copy))
            .await
            .expect("asked");
        let asking = set.latest_write().await;
        if accept {
            accepted(&set, &request).await.expect("accepted");
        } else {
            refused(&set, &request).await.expect("refused");
        }
        let before = set.database.recorded().await;

        let undone = json_of(set.undone(asking).await.expect_err("refused"));
        let read = json_of(set.read_to_undo(asking).await.expect("the sheet"));

        assert_eq!(
            (
                &undone["kind"],
                &undone["data"]["reason"],
                &undone["data"]["said"]
            ),
            (
                &json!("write_not_undone"),
                &json!("not_undoable"),
                &json!(said)
            ),
            "accepted: {accept}"
        );
        assert_eq!(
            read["notUndone"],
            json!({ "reason": "not_undoable", "said": said }),
            "accepted: {accept}"
        );
        assert_eq!(set.database.recorded().await, before);
    }
}

/// The request as its inspector shows it, read by the person at the station, labour included.
async fn read(set: &UndoOnSqlite, id: &str) -> ShownRequestToDecide {
    let journal = set.journal.ports().await.expect("the journal");
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
    read_request_inner(&purchasing, &journal, &costs, CountedParts::ALL, id_of(id))
        .await
        .expect("the request read")
}

/// The section of an inspector that has the title, as JSON.
fn section_of(shown: &ShownRequestToDecide, title: &str) -> Value {
    let shown = json_of(shown);
    shown["sections"]
        .as_array()
        .expect("the sections")
        .iter()
        .find(|section| section["title"] == title)
        .unwrap_or_else(|| panic!("no section {title} in {shown}"))
        .clone()
}

/// The line of a section that has the label, as JSON.
fn line_labelled(section: &Value, label: &str) -> Value {
    section["lines"]
        .as_array()
        .expect("the lines")
        .iter()
        .find(|line| line["label"] == label)
        .unwrap_or_else(|| panic!("no line {label} in {section}"))
        .clone()
}

/// CPT-16.17 AC1: the deletion of the copy of Pâte sucrée says what it takes with it, counted by
/// kind, the channels it is priced on and the recipes it serves in, and how it is undone; reading
/// it writes nothing.
#[tokio::test]
async fn ac1_the_deletion_says_what_goes_with_it() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let entries = set.database.recorded().await.len();

    let shown = read(&set, &request).await;

    assert_eq!(shown.title, "P\u{E2}te sucr\u{E9}e (copie)");
    assert!(
        shown
            .subtitle
            .starts_with("Suppression demand\u{E9}e par Assistant exemple \u{E0} "),
        "{}",
        shown.subtitle
    );
    let goes = section_of(&shown, "Ce qui part avec elle");
    assert_eq!(line_labelled(&goes, "Composants")["value"], "4");
    assert_eq!(line_labelled(&goes, "\u{C9}tapes")["value"], "2");
    assert_eq!(
        line_labelled(&goes, "Prix sur les canaux")["value"],
        "aucun"
    );
    assert_eq!(line_labelled(&goes, "Sert dans")["value"], "aucune recette");
    assert_eq!(
        shown.footnote.as_deref(),
        Some("Valid\u{E9}e, la suppression s'annule ici.")
    );
    assert_eq!(shown.accept_shown.as_deref(), Some("Supprimer"));
    assert!(shown.not_accepted.is_none());
    assert_eq!(set.database.recorded().await.len(), entries);
    assert_eq!(number(&set, RECIPES_OF_THE_ID, &copy).await, 1);
}

/// The time at the station on 1 December 2026, the day the six prices start.
struct OnTheFirst<'a>(&'a dyn comptoir_kernel::StationTime);

impl comptoir_kernel::StationTime for OnTheFirst<'_> {
    fn at_the_station(
        &self,
        instant: chrono::DateTime<chrono::Utc>,
    ) -> comptoir_kernel::TimeAtTheStation {
        self.0.at_the_station(instant)
    }

    fn today(&self) -> comptoir_kernel::CalendarDay {
        comptoir_kernel::CalendarDay::parse("2026-12-01").expect("a day")
    }
}

/// The full cost of every recipe on 1 December 2026, labour included, as the reads of the full
/// cost give them.
async fn costs_on_the_first(set: &UndoOnSqlite) -> Vec<(String, String)> {
    let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
    let venue = set.venue.ports().await;
    let first = OnTheFirst(purchasing.station_time);
    let mut costs = CostsPorts::of(&purchasing, &recipes);
    costs.station_time = &first;
    let ports = FullCostsPorts::of(costs, &venue);
    list_full_costs_inner(&ports, CountedParts::ALL)
        .await
        .expect("the full costs")
        .into_iter()
        .map(|cost| (cost.recipe_id, cost.cost_shown))
        .collect()
}

/// CPT-16.17 AC2: the six prices of Grossiste exemple from 1 December say each its value before
/// and after on that day, and the recipes whose cost changes that day are as many as the reads of
/// the full cost give once the prices are kept.
#[tokio::test]
async fn ac2_the_prices_say_each_before_and_after_and_the_recipes_they_change() {
    let set = UndoOnSqlite::new().await;
    let request = asked(&set, six_prices()).await.expect("asked");
    let before = costs_on_the_first(&set).await;

    let shown = read(&set, &request).await;

    assert_eq!(shown.title, "6 prix de Grossiste exemple");
    assert!(
        shown.subtitle.ends_with(", \u{E0} partir du 1er d\u{E9}c."),
        "{}",
        shown.subtitle
    );
    let prices = section_of(&shown, "Les prix");
    assert_eq!(prices["lines"].as_array().expect("the lines").len(), 6);
    let sugar = line_labelled(&prices, "Sucre semoule");
    assert!(
        sugar["before"]
            .as_str()
            .expect("before")
            .starts_with("1,35"),
        "{sugar}"
    );
    assert_ne!(sugar["before"], sugar["value"]);
    assert_eq!(
        shown.footnote.as_deref(),
        Some("Se valide ou se refuse en entier.")
    );
    assert_eq!(shown.accept_shown.as_deref(), Some("Valider les 6 prix"));
    let changes = section_of(&shown, "Ce que \u{E7}a change");

    accepted(&set, &request).await.expect("accepted");
    let after = costs_on_the_first(&set).await;
    let changed = before
        .iter()
        .filter(|(id, cost)| after.iter().any(|(other, now)| other == id && now != cost))
        .count();
    assert!(changed > 1, "{changed}");
    assert_eq!(changes["meta"], format!("{changed} recettes").as_str());
    assert!(
        changes["lines"][0]["detail"]
            .as_str()
            .expect("a detail")
            .starts_with("la plus touch\u{E9}e"),
        "{changes}"
    );
}

/// A recipe written whole as CPT-16.17 AC3 asks it: `Tarte amandine exemple`, Pâte sucrée, the
/// butter, the sugar, the eggs and two new articles, four steps.
fn almond_tart_of_six() -> Value {
    let line = |content: Value, value: &str, unit: &str| json!({ "content": content, "quantity": { "value": value, "unit": unit } });
    let article = |id: uuid::Uuid| json!({ "kind": "article", "id": id });
    let new = |name: &str| json!({ "kind": "new_ingredient", "name": name, "unit": "gram" });
    json!({
        "asks": "wholeRecipe",
        "recipe": {
            "name": "Tarte amandine exemple",
            "yield": { "value": "8", "unit": "piece" },
            "yieldNoun": "parts",
            "categoryId": category_id::TARTES_ET_FLANS,
            "lines": [
                line(json!({ "kind": "recipe", "id": recipe_id::PATE_SUCREE }), "250", "gram"),
                line(article(article_id::BEURRE), "100", "gram"),
                line(article(article_id::SUCRE), "80", "gram"),
                line(article(article_id::OEUFS), "100", "gram"),
                line(new("Poire au sirop"), "300", "gram"),
                line(new("Amandes effil\u{E9}es"), "30", "gram"),
            ],
            "steps": [
                { "text": "Foncer le cercle.", "workingTime": "10" },
                { "text": "Monter la cr\u{E8}me d'amande.", "workingTime": "10" },
                { "text": "Garnir et disposer les poires.", "workingTime": "5" },
                { "text": "Cuire \u{E0} 170 \u{B0}C.", "appliance": "Four exemple", "applianceTime": "35" },
            ],
        },
    })
}

/// CPT-16.17 AC3: a recipe written whole says its components, the new articles among them, its
/// steps, and the full cost it would have, at least a figure, the articles without a price named;
/// reading it writes nothing.
#[tokio::test]
async fn ac3_a_recipe_written_whole_says_its_components_its_steps_and_its_cost() {
    let set = UndoOnSqlite::new().await;
    let request = asked(&set, almond_tart_of_six()).await.expect("asked");
    let entries = set.database.recorded().await.len();

    let shown = read(&set, &request).await;

    assert_eq!(shown.title, "Tarte amandine exemple");
    assert_eq!(shown.tags, ["Tartes et flans", "8 parts"]);
    let components = section_of(&shown, "Composants");
    assert_eq!(components["meta"], "6, dont 2 nouveaux articles");
    for new in ["Poire au sirop", "Amandes effil\u{E9}es"] {
        let line = line_labelled(&components, new);
        assert_eq!(line["detail"], "Nouvel article, sans offre", "{line}");
        assert_eq!(line["warns"], true);
    }
    assert_eq!(
        line_labelled(&components, "P\u{E2}te sucr\u{E9}e")["value"],
        "250 g"
    );
    let steps = section_of(&shown, "\u{C9}tapes");
    assert_eq!(steps["lines"].as_array().expect("the steps").len(), 4);
    assert!(
        steps["meta"]
            .as_str()
            .expect("a meta")
            .starts_with("4, avec "),
        "{steps}"
    );
    let cost = section_of(&shown, "Co\u{FB}t de revient");
    assert_eq!(cost["meta"], "incomplet");
    assert!(
        cost["figure"]["value"]
            .as_str()
            .expect("a figure")
            .starts_with("au moins "),
        "{cost}"
    );
    assert_eq!(
        cost["note"],
        "Poire au sirop et amandes effil\u{E9}es n'ont pas de prix."
    );
    assert_eq!(shown.accept_shown.as_deref(), Some("Cr\u{E9}er la recette"));
    assert_eq!(set.database.recorded().await.len(), entries);
}

/// CPT-16.17 AC4: a deletion whose object changed since says so and can only be refused.
#[tokio::test]
async fn ac4_a_request_whose_object_changed_since_can_only_be_refused() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let request = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let flour =
        json!({ "articleId": article_id::FARINE, "quantity": { "value": "20", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), id_of(&copy), arguments(flour))
        .await
        .expect("a component added to the copy");

    let shown = read(&set, &request).await;

    assert_eq!(shown.accept_shown, None);
    let not_accepted = json_of(shown.not_accepted.expect("not accepted"));
    assert_eq!(not_accepted["refused"]["kind"], "changed_since");
    let said = not_accepted["said"].as_str().expect("a sentence");
    assert!(
        said.ends_with("La demande ne peut plus qu'\u{EA}tre refus\u{E9}e."),
        "{said}"
    );
}

/// "Beurre doux", an article made for the test without an offer, in a recipe made for the test,
/// `Sablé exemple`, ten pieces: the article.
async fn butter_of_a_photo(set: &UndoOnSqlite) -> Uuid {
    let ports = set.purchasing.ports().await;
    let creation = json!({ "name": "Beurre doux", "type": "ingredient", "unit": "gram" });
    let created = create_article_inner(&ports, arguments(creation)).await;
    let butter = id_of(&created.expect("the article").id);
    let creation = json!({
        "name": "Sabl\u{E9} exemple",
        "yield": { "value": "10", "unit": "piece" },
        "yieldNoun": "pi\u{E8}ces",
    });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let recipe = id_of(&created.expect("the recipe").id);
    let component = json!({ "articleId": butter, "quantity": { "value": "100", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), recipe, arguments(component))
        .await
        .expect("the component");
    butter
}

fn merge_of(merged: Uuid) -> Value {
    json!({ "asks": "merge", "mergedArticleId": merged, "keptArticleId": article_id::BEURRE })
}

/// CPT-16.17 AC4: a merge says the offers it moves and the preferred offer as its preview says
/// them, and the cost per unit of the recipe repointed before and after.
#[tokio::test]
async fn ac4_a_merge_says_what_its_preview_says_and_the_cost_of_the_recipe_repointed() {
    let set = UndoOnSqlite::new().await;
    let butter = butter_of_a_photo(&set).await;
    let request = asked(&set, merge_of(butter)).await.expect("asked");

    let shown = read(&set, &request).await;

    let preview = {
        let (purchasing, recipes) = (set.purchasing.ports().await, set.recipes.ports());
        let venue = set.venue.ports().await;
        let costs = FullCostsPorts::of(CostsPorts::of(&purchasing, &recipes), &venue);
        let asked = ArticleMergeAsked {
            kept_article_id: article_id::BEURRE,
            merged_article_id: butter,
            preferred_offer_id: None,
        };
        preview_article_merge_inner(&purchasing, &costs, asked, CountedParts::ALL)
            .await
            .expect("the preview")
    };
    assert_eq!(shown.title, "Beurre doux");
    assert!(
        shown
            .subtitle
            .starts_with("Fusion demand\u{E9}e par Assistant exemple"),
        "{}",
        shown.subtitle
    );
    let changes = section_of(&shown, "Ce que la fusion change");
    assert_eq!(
        line_labelled(&changes, "Devient")["value"],
        "Beurre doux 82 %"
    );
    let repointed = line_labelled(&changes, "Recettes repoint\u{E9}es");
    assert_eq!(repointed["value"], "1");
    assert_eq!(repointed["detail"], "Sabl\u{E9} exemple");
    for label in ["Offres reprises", "Offre retenue"] {
        let previewed = preview
            .changes
            .iter()
            .find(|change| change.label == label)
            .expect("a change");
        let line = line_labelled(&changes, label);
        assert_eq!(line["value"], json!(previewed.value), "{label}");
        assert_eq!(line["detail"], json!(previewed.detail), "{label}");
    }
    let cost = line_labelled(&section_of(&shown, "Co\u{FB}t"), "Sabl\u{E9} exemple");
    assert!(
        cost["before"]
            .as_str()
            .expect("before")
            .starts_with("au moins "),
        "{cost}"
    );
    // The recipe made for the test has no working time: its cost stays at least a figure.
    assert_eq!(cost["value"], "au moins 0,09\u{A0}€");
    assert_eq!(cost["detail"], "par pi\u{E8}ce");
    assert_eq!(shown.accept_shown.as_deref(), Some("Fusionner"));
    assert_eq!(
        shown.footnote.as_deref(),
        Some("Valid\u{E9}e, la fusion s'annule ici.")
    );
}

/// CPT-16.17 AC5: the line of the deletion of the copy says its batch and the channels it is sold
/// on before the time it was asked, and the line of the merge the recipes it repoints, as
/// `Activite-demandes` writes them; the copy sold since on two channels says them.
#[tokio::test]
async fn ac5_the_lines_say_the_batch_the_channels_and_the_recipes_repointed() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let deletion = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let butter = butter_of_a_photo(&set).await;
    let merge = asked(&set, merge_of(butter)).await.expect("asked");
    // A recipe in pieces, which a channel sells, made for the test and sold after it was asked.
    let creation = json!({
        "name": "Tarte fine exemple",
        "yield": { "value": "8", "unit": "piece" },
        "yieldNoun": "parts",
    });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let tartlets = created.expect("the recipe").id;
    let sold = asked(&set, deletion_of("recipe", &tartlets))
        .await
        .expect("asked");

    let before_the_sales = listed(&set, json!({})).await;
    for channel in [channel_id::SALON_DE_THE, channel_id::COMMANDE] {
        let sale = json!({
            "product": { "kind": "recipe", "id": tartlets },
            "price": "4,50",
            "vatRate": "",
            "packaging": [],
        });
        sell_product_inner(&set.venue.ports().await, channel, arguments(sale))
            .await
            .expect("the copy sold");
    }
    let after_the_sales = listed(&set, json!({})).await;

    let line_of = |listed: &ShownRequests, id: &str| {
        listed
            .requests
            .iter()
            .find(|line| line.id == id)
            .expect("the line")
            .clone()
    };
    let line = line_of(&before_the_sales, &deletion);
    assert_eq!(
        line.detail_shown,
        format!(
            "1,2 kg par fourn\u{E9}e, sur aucun canal. Demand\u{E9} \u{E0} {}.",
            line.time
        )
    );
    let line = line_of(&before_the_sales, &sold);
    assert_eq!(
        line.detail_shown,
        format!(
            "8 parts par fourn\u{E9}e, sur aucun canal. Demand\u{E9} \u{E0} {}.",
            line.time
        )
    );
    let batch = "8 parts";
    let line = line_of(&after_the_sales, &sold);
    assert_eq!(
        line.detail_shown,
        format!(
            "{batch} par fourn\u{E9}e, vendue sur 2 canaux. Demand\u{E9} \u{E0} {}.",
            line.time
        )
    );
    let line = line_of(&before_the_sales, &merge);
    assert_eq!(
        line.detail_shown,
        format!(
            "dans Beurre doux 82 %, 1 recette repoint\u{E9}e. Demand\u{E9} \u{E0} {}.",
            line.time
        )
    );
}

/// CPT-16.17 and CPT-16.21 AC4: a request decided says what was decided, never what it would
/// change against today, and offers neither an acceptance nor a refusal: the six prices accepted,
/// and a deletion refused, whose inspector says who asked it and who refused it, that nothing
/// changed, and opens the recipe (`Activite-demande-refusee`).
#[tokio::test]
async fn a_request_decided_says_what_was_decided_without_its_figures() {
    let set = UndoOnSqlite::new().await;
    let prices = asked(&set, six_prices()).await.expect("asked");
    let copy = with_a_copy(&set).await;
    let deletion = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    accepted(&set, &prices).await.expect("accepted");
    refused(&set, &deletion).await.expect("refused");

    let prices = json_of(read(&set, &prices).await);
    let deletion = json_of(read(&set, &deletion).await);

    let at = |line: &Value| {
        let detail = line["detail"].as_str().expect("a time");
        assert!(detail.starts_with("\u{E0} "), "{detail}");
        detail.to_string()
    };
    let line = |label: &str, detail: Option<String>, value: &str| {
        json!({
            "label": label, "detail": detail, "before": null, "value": value, "icon": null,
            "warns": false,
        })
    };
    let asked_at = at(&prices["sections"][0]["lines"][0]);
    let decided_at = at(&prices["sections"][0]["lines"][1]);
    assert_eq!(prices["state"], "accepted");
    assert_eq!(prices["title"], "6 prix de Grossiste exemple");
    assert_eq!(
        prices["subtitle"],
        format!("Valid\u{E9}s par ce poste {decided_at}, \u{E0} partir du 1er d\u{E9}c.")
    );
    assert_eq!(
        prices["sections"],
        json!([{
            "title": "La demande",
            "meta": null,
            "lines": [
                line("Demand\u{E9}e par", Some(asked_at), "Assistant exemple"),
                line("Valid\u{E9}e par", Some(decided_at), "Ce poste"),
            ],
            "figure": null,
            "note": null,
        }])
    );
    assert_eq!(
        prices["footnote"],
        "Valid\u{E9}e : ce qu'elle a chang\u{E9} est dans le journal."
    );
    assert_eq!(prices["acceptShown"], Value::Null);
    assert_eq!(prices["notAccepted"], Value::Null);
    // Accepted, the prices open nothing.
    assert_eq!(prices["opens"], Value::Null);
    let asked_at = at(&deletion["sections"][0]["lines"][0]);
    let refused_at = at(&deletion["sections"][0]["lines"][1]);
    assert_eq!(deletion["state"], "refused");
    assert_eq!(deletion["title"], "P\u{E2}te sucr\u{E9}e (copie)");
    assert_eq!(
        deletion["subtitle"],
        format!("Suppression refus\u{E9}e par ce poste {refused_at}")
    );
    assert_eq!(
        deletion["sections"],
        json!([{
            "title": "La demande",
            "meta": null,
            "lines": [
                line("Demand\u{E9}e par", Some(asked_at), "Assistant exemple"),
                line("Refus\u{E9}e par", Some(refused_at), "Ce poste"),
                line("Ce qui a chang\u{E9}", None, "rien"),
            ],
            "figure": null,
            "note": null,
        }])
    );
    assert_eq!(deletion["footnote"], Value::Null);
    assert_eq!(deletion["acceptShown"], Value::Null);
    assert_eq!(
        deletion["opens"],
        json!({ "label": "Ouvrir la recette", "kind": "recipe", "id": copy })
    );
    assert!(deletion["icon"].is_string(), "{}", deletion["icon"]);
}

/// CPT-16.17: the recipes a merge repoints are those that name the article merged now, the same
/// for its line and its inspector: a recipe that takes the article after the asking is counted by
/// both.
#[tokio::test]
async fn the_line_and_the_inspector_of_a_merge_count_the_same_recipes() {
    let set = UndoOnSqlite::new().await;
    let butter = butter_of_a_photo(&set).await;
    let request = asked(&set, merge_of(butter)).await.expect("asked");
    let creation = json!({
        "name": "Galette exemple",
        "yield": { "value": "6", "unit": "piece" },
        "yieldNoun": "parts",
    });
    let created = create_recipe_inner(&set.recipes.ports(), arguments(creation)).await;
    let galette = id_of(&created.expect("the recipe").id);
    let component = json!({ "articleId": butter, "quantity": { "value": "50", "unit": "gram" } });
    add_component_inner(&set.recipes.ports(), galette, arguments(component))
        .await
        .expect("the component");

    let line = listed(&set, json!({})).await.requests[0].clone();
    let shown = read(&set, &request).await;

    assert!(
        line.detail_shown
            .starts_with("dans Beurre doux 82 %, 2 recettes repoint\u{E9}es."),
        "{}",
        line.detail_shown
    );
    let changes = section_of(&shown, "Ce que la fusion change");
    assert_eq!(
        line_labelled(&changes, "Recettes repoint\u{E9}es")["value"],
        "2"
    );
}

/// CPT-16.17: a new article written on two lines is one new article, for the inspector and the
/// line alike.
#[tokio::test]
async fn a_new_article_on_two_lines_is_counted_once() {
    let set = UndoOnSqlite::new().await;
    let line = |name: &str, grams: &str| json!({ "content": { "kind": "new_ingredient", "name": name, "unit": "gram" }, "quantity": { "value": grams, "unit": "gram" } });
    let recipe = json!({
        "asks": "wholeRecipe",
        "recipe": {
            "name": "Compote exemple",
            "yield": { "value": "1", "unit": "kilogram" },
            "lines": [line("Poire au sirop", "300"), line("Poire au sirop", "200")],
            "steps": [{ "text": "Cuire.", "workingTime": "10" }],
        },
    });
    let request = asked(&set, recipe).await.expect("asked");

    let shown = read(&set, &request).await;
    let listed = listed(&set, json!({})).await;

    assert_eq!(
        section_of(&shown, "Composants")["meta"],
        "2, dont 1 nouvel article"
    );
    assert!(
        listed.requests[0]
            .detail_shown
            .starts_with("2 composants dont 1 nouvel article, 1 \u{E9}tape."),
        "{}",
        listed.requests[0].detail_shown
    );
}

/// CPT-16.17: the line and the inspector of a recipe written whole count the articles its draft
/// would create, by the draft's own key: two names that differ by an accent are two articles, and
/// a name that an article created since bears is none.
#[tokio::test]
async fn the_line_and_the_inspector_count_the_articles_the_draft_would_create() {
    let set = UndoOnSqlite::new().await;
    let line = |name: &str| json!({ "content": { "kind": "new_ingredient", "name": name, "unit": "gram" }, "quantity": { "value": "100", "unit": "gram" } });
    let recipe = json!({
        "asks": "wholeRecipe",
        "recipe": {
            "name": "Compote exemple",
            "yield": { "value": "1", "unit": "kilogram" },
            "lines": [line("Cr\u{E8}me exemple"), line("Creme exemple"), line("Poire exemple")],
            "steps": [{ "text": "Cuire.", "workingTime": "10" }],
        },
    });
    let request = asked(&set, recipe).await.expect("asked");
    let creation = json!({ "name": "Poire exemple", "type": "ingredient", "unit": "gram" });
    create_article_inner(&set.purchasing.ports().await, arguments(creation))
        .await
        .expect("the article created since");

    let shown = read(&set, &request).await;
    let listed = listed(&set, json!({})).await;

    assert_eq!(
        section_of(&shown, "Composants")["meta"],
        "3, dont 2 nouveaux articles"
    );
    assert!(
        listed.requests[0]
            .detail_shown
            .starts_with("3 composants dont 2 nouveaux articles, 1 \u{E9}tape."),
        "{}",
        listed.requests[0].detail_shown
    );
}

/// CPT-16.17: a request decided says none of the figures of today, even beside a request waiting
/// on the same object, which says them: two deletions of a copy and two merges of an article, one
/// of each refused.
#[tokio::test]
async fn a_line_decided_beside_one_waiting_on_the_same_object_says_no_figure() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let refused_deletion = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let waiting_deletion = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    let butter = butter_of_a_photo(&set).await;
    let refused_merge = asked(&set, merge_of(butter)).await.expect("asked");
    let waiting_merge = asked(&set, merge_of(butter)).await.expect("asked");
    refused(&set, &refused_deletion).await.expect("refused");
    refused(&set, &refused_merge).await.expect("refused");

    let listed = listed(&set, json!({ "states": ["waiting", "refused"] })).await;

    let detail = |id: &str| {
        listed
            .requests
            .iter()
            .find(|line| line.id == id)
            .expect("the line")
            .detail_shown
            .clone()
    };
    assert!(detail(&waiting_deletion).starts_with("1,2 kg par fourn\u{E9}e"));
    assert!(
        !detail(&refused_deletion).contains("par fourn\u{E9}e"),
        "{}",
        detail(&refused_deletion)
    );
    assert!(detail(&waiting_merge).starts_with("dans Beurre doux 82 %, 1 recette repoint\u{E9}e."));
    assert!(
        detail(&refused_merge).starts_with("dans Beurre doux 82 %. "),
        "{}",
        detail(&refused_merge)
    );
}

/// The step of a recipe, its first by its position: its identifier.
async fn first_step_of(set: &UndoOnSqlite, recipe: &str) -> String {
    sqlx::query_scalar("SELECT id FROM recipe_step WHERE recipe_id = ? ORDER BY position LIMIT 1")
        .bind(recipe)
        .fetch_one(set.database.pool())
        .await
        .expect("a step")
}

/// CPT-16.21: a request refused opens what a person opens its object in: a step its recipe, an
/// offer its article, a fixed charge the screen Établissement, which names none; once the owner is
/// gone, nothing.
#[tokio::test]
async fn a_request_refused_opens_the_page_its_object_is_on() {
    let set = UndoOnSqlite::new().await;
    let copy = with_a_copy(&set).await;
    let step = first_step_of(&set, &copy).await;
    let offer = offer_id::BEURRE_GROSSISTE.to_string();
    let charge = fixed_charge_id::BANQUE.to_string();
    let mut refused_ones = Vec::new();
    for (kind, id) in [
        ("recipe-step", &step),
        ("offer", &offer),
        ("fixed-charge", &charge),
    ] {
        let request = asked(&set, deletion_of(kind, id)).await.expect("asked");
        refused(&set, &request).await.expect("refused");
        refused_ones.push(request);
    }

    let opened: Vec<Value> = {
        let mut opened = Vec::new();
        for request in &refused_ones {
            opened.push(json_of(read(&set, request).await)["opens"].clone());
        }
        opened
    };

    assert_eq!(
        opened,
        [
            json!({ "label": "Ouvrir la recette", "kind": "recipe", "id": copy }),
            json!({
                "label": "Ouvrir l'article",
                "kind": "article",
                "id": article_id::BEURRE.to_string(),
            }),
            json!({ "label": "Ouvrir l'\u{E9}tablissement", "kind": "venue", "id": null }),
        ]
    );
    // The recipe of the step deleted since, the refusal of its step opens nothing.
    let deletion = asked(&set, deletion_of("recipe", &copy))
        .await
        .expect("asked");
    accepted(&set, &deletion).await.expect("accepted");
    assert_eq!(
        json_of(read(&set, &refused_ones[0]).await)["opens"],
        Value::Null
    );
}

/// CPT-16.21: a recipe written whole keeps its icon once decided, and a merge accepted shows no
/// icon of the article kept under the name of the one merged, gone.
#[tokio::test]
async fn a_request_decided_keeps_the_icon_of_its_object_while_it_is_there() {
    let set = UndoOnSqlite::new().await;
    let recipe = asked(&set, almond_tart_of_six()).await.expect("asked");
    let butter = butter_of_a_photo(&set).await;
    let merge = asked(&set, merge_of(butter)).await.expect("asked");
    let waiting = json_of(read(&set, &recipe).await)["icon"].clone();
    refused(&set, &recipe).await.expect("refused");
    accepted(&set, &merge).await.expect("accepted");

    assert_eq!(json_of(read(&set, &recipe).await)["icon"], waiting);
    assert!(waiting.is_string(), "{waiting}");
    let merged = json_of(read(&set, &merge).await);
    assert_eq!(merged["title"], "Beurre doux");
    assert_eq!(merged["icon"], Value::Null);
}

const SCENARIOS_OF_THE_ID: &str = "SELECT count(*) FROM forecast_scenario WHERE id = ?";
const SCENARIO_CHANGES_OF_THE_ID: &str =
    "SELECT count(*) FROM forecast_scenario_change WHERE id = ?";

/// CPT-27.34 AC3: the deletion of "Ambitieux" and the removal of the second change of "Prudent",
/// asked by the assistant, wait on top of Activité, each named by its scenario, and change nothing;
/// the deletion refused leaves "Ambitieux" as it was and opens Scénarios, the removal accepted
/// takes the change away and leaves "Prudent" with its other change.
#[tokio::test]
async fn cpt_27_34_ac3_a_scenario_deleted_or_a_change_removed_waits_until_it_is_decided() {
    let set = UndoOnSqlite::new().await;
    let ambitieux = forecast_id::scenario(2).to_string();
    let change = forecast_id::scenario_change(2).to_string();
    let other = forecast_id::scenario_change(1).to_string();

    let deletion = asked(&set, deletion_of("forecast-scenario", &ambitieux))
        .await
        .expect("asked");
    let removal = asked(&set, deletion_of("forecast-scenario-change", &change))
        .await
        .expect("asked");
    let unknown = asked(
        &set,
        deletion_of("forecast-scenario-change", &Uuid::nil().to_string()),
    )
    .await;

    let shown = json_of(listed(&set, json!({})).await);
    let said: Vec<(String, String, String)> = (shown["requests"].as_array().expect("the requests"))
        .iter()
        .map(|line| {
            let text = |field: &str| line[field].as_str().expect("a text").to_string();
            (text("verbShown"), text("objectShown"), text("detailShown"))
        })
        .collect();
    assert_eq!(said.len(), 2, "{shown}");
    assert_eq!(
        (said[0].0.as_str(), said[0].1.as_str()),
        ("demande de supprimer le sc\u{E9}nario", "Ambitieux")
    );
    assert_eq!(
        (said[1].0.as_str(), said[1].1.as_str()),
        ("demande de retirer un changement de", "Prudent")
    );
    // A change removed takes nothing with it: its scenario stays.
    assert!(said[1].2.starts_with("Demand\u{E9}"), "{}", said[1].2);
    assert!(
        matches!(unknown, Err(ErrorDto::InvalidInput { ref data, .. }) if data.field == "id"),
        "{unknown:?}"
    );
    assert_eq!(number(&set, SCENARIOS_OF_THE_ID, &ambitieux).await, 1);
    assert_eq!(number(&set, SCENARIO_CHANGES_OF_THE_ID, &change).await, 1);

    assert_eq!(json_of(read(&set, &removal).await)["title"], "Prudent");

    refused(&set, &deletion).await.expect("refused");
    accepted(&set, &removal).await.expect("accepted");

    // A request refused opens the screen of what it would have deleted.
    let inspected = json_of(read(&set, &deletion).await);
    assert_eq!(
        (
            inspected["opens"]["kind"].clone(),
            inspected["opens"]["label"].clone()
        ),
        (
            json!("forecastScenarios"),
            json!("Ouvrir les sc\u{E9}narios")
        ),
        "{inspected}"
    );

    assert_eq!(number(&set, SCENARIOS_OF_THE_ID, &ambitieux).await, 1);
    assert_eq!(number(&set, SCENARIO_CHANGES_OF_THE_ID, &change).await, 0);
    assert_eq!(number(&set, SCENARIO_CHANGES_OF_THE_ID, &other).await, 1);
}

/// "Œufs exemple", made for the test, dosed in grams, with an offer of Grossiste exemple, a
/// carton of 3 kg: its identifier.
async fn eggs_in_grams(set: &UndoOnSqlite) -> Uuid {
    let ports = set.purchasing.ports().await;
    let creation = json!({ "name": "\u{152}ufs exemple", "type": "ingredient", "unit": "gram" });
    let created = create_article_inner(&ports, arguments(creation)).await;
    let eggs = id_of(&created.expect("the article").id);
    let carton = json!({
        "supplierId": supplier_id::GROSSISTE,
        "packSize": { "value": "3", "unit": "kilogram" },
        "packName": "carton",
    });
    add_offer_inner(&ports, eggs, arguments(carton))
        .await
        .expect("the offer");
    eggs
}

/// The change of the dose of the eggs in pieces, a piece of 60 g, as the tool asks it.
fn eggs_in_pieces(eggs: Uuid) -> Value {
    json!({
        "asks": "dose",
        "articleId": eggs,
        "dose": { "unit": "piece", "pieceWeight": { "value": "60", "unit": "gram" } },
    })
}

const UNIT_OF_THE_ARTICLE: &str = "SELECT unit FROM article WHERE id = ?";

async fn unit_of(set: &UndoOnSqlite, article: Uuid) -> String {
    sqlx::query_scalar(UNIT_OF_THE_ARTICLE)
        .bind(article.to_string())
        .fetch_one(set.database.pool())
        .await
        .expect("the unit of the article")
}

/// CPT-6 (decided by Bram on 2026-12-23): the change of the dose of an article asked by the
/// assistant is a request to validate: asked, nothing changes and its line says it; its inspector
/// shows what the sheet would; accepted, the article is dosed in pieces in the write of the
/// acceptance, which one undo undoes whole, the request staying accepted.
#[tokio::test]
async fn cpt_6_a_dose_asked_waits_says_what_the_sheet_says_and_accepted_doses_the_article_in_one_undoable_write()
 {
    let set = UndoOnSqlite::new().await;
    let eggs = eggs_in_grams(&set).await;
    let request = asked(&set, eggs_in_pieces(eggs)).await.expect("asked");

    let line = listed(&set, json!({})).await.requests[0].clone();
    let shown = read(&set, &request).await;
    let unit_while_waiting = unit_of(&set, eggs).await;
    accepted(&set, &request).await.expect("accepted");
    let unit_accepted = unit_of(&set, eggs).await;
    let acceptance = set.latest_write().await;
    set.undone(acceptance).await.expect("the acceptance undone");

    assert_eq!(unit_while_waiting, "gram");
    assert_eq!(
        (
            json_of(line.asks),
            line.verb_shown.as_str(),
            line.object_shown.as_str()
        ),
        (json!("dose"), "propose de doser", "\u{152}ufs exemple")
    );
    assert!(
        line.detail_shown
            .starts_with("en pi\u{E8}ces. Demand\u{E9} "),
        "{}",
        line.detail_shown
    );
    assert_eq!(json_of(&shown)["asks"], "dose");
    assert_eq!(shown.title, "\u{152}ufs exemple");
    assert!(
        shown
            .subtitle
            .starts_with("Dosage en pi\u{E8}ces demand\u{E9} par Assistant exemple"),
        "{}",
        shown.subtitle
    );
    let weight = line_labelled(&section_of(&shown, "Poids"), "Poids d'une pi\u{E8}ce");
    assert_eq!(weight["value"], "60 g");
    let offer = line_labelled(&section_of(&shown, "Offres"), "Grossiste exemple");
    assert_eq!(offer["value"], "se convertit");
    assert_eq!(offer["detail"], "Carton de 3 kg, soit 50 pi\u{E8}ces");
    assert_eq!(shown.accept_shown.as_deref(), Some("Doser en pi\u{E8}ces"));
    assert_eq!(
        shown.footnote.as_deref(),
        Some("Valid\u{E9}e, le changement de dosage s'annule ici.")
    );
    assert_eq!(unit_accepted, "piece");
    assert_eq!(unit_of(&set, eggs).await, "gram");
    let accepted_still = listed(&set, json!({ "states": ["accepted"] })).await;
    assert_eq!(accepted_still.requests[0].id, request);
}

/// CPT-6 (2026-12-23): a dose refused leaves the article as it was, and a dose the rules refuse,
/// the unit it has already, is refused at the asking and nothing is asked.
#[tokio::test]
async fn cpt_6_a_dose_refused_changes_nothing_and_one_the_rules_refuse_is_not_asked() {
    let set = UndoOnSqlite::new().await;
    let eggs = eggs_in_grams(&set).await;
    let request = asked(&set, eggs_in_pieces(eggs)).await.expect("asked");
    let same_unit = json!({ "asks": "dose", "articleId": eggs, "dose": { "unit": "gram" } });

    refused(&set, &request).await.expect("refused");
    let not_asked = asked(&set, same_unit).await;

    assert_eq!(unit_of(&set, eggs).await, "gram");
    let refusal = json_of(not_asked.expect_err("the same unit"));
    assert_eq!(refusal["kind"], "invalid_input");
    assert_eq!(refusal["data"]["field"], "unit");
    assert_eq!(
        listed(&set, json!({})).await.count_shown,
        "Aucune demande \u{E0} valider"
    );
}
