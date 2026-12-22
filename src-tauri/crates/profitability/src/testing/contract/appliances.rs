//! The contract of the appliances of the venue: their repository and their read, and their writes
//! with their entries through the use cases (CPT-11.2). Examples of a fictional tea room.

use comptoir_journal::testing::TheseIds;
use comptoir_journal::{
    Actor, ChangeAction, Entries, FieldChange, ObjectChange, Outcome, WriteFailure, WriteUnit,
};

use comptoir_kernel::{Ratio, Refusal};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{AppliancesHarness, recorder};
use crate::testing::{InMemoryRecipesUsingAppliances, an_appliance, an_appliance_id};
use crate::{
    APPLIANCE_NAME_ALREADY_USED_MESSAGE, APPLIANCE_OBJECT_KIND, Appliance, ApplianceAddition,
    ApplianceField, ApplianceFieldsGiven, ApplianceOutcome, AppliancePorts, ApplianceReading,
    ApplianceRenaming, ApplianceRepository, ApplianceWithIdsPorts, ChangeApplianceRequest,
    CreateApplianceRequest, DeleteApplianceOutcome, DeleteAppliancePorts, DeleteApplianceRequest,
    POWER_NOT_ABOVE_ZERO_MESSAGE, RecipeUsingAnAppliance, RenameApplianceRequest,
    UTILISATION_MESSAGE, change_appliance, create_appliance, delete_appliance, read_appliances,
    rename_appliance,
};

type Written<T> = Result<T, Refusal<ApplianceOutcome>>;
type Entry = (String, String, ChangeAction, Vec<FieldChange>);

fn whole(number: i64) -> Ratio {
    Ratio::of(number, 1)
}

/// A number as the change journal keeps a ratio, its exact fraction written in full.
fn ratio(numerator: &str, denominator: &str) -> Value {
    json!({ "numerator": numerator, "denominator": denominator })
}

/// The person at the station, who types the appliances.
fn the_person() -> Actor {
    Actor::Person
}

async fn harness<H: AppliancesHarness>() -> H {
    H::new(recorder()).await
}

/// Every appliance kept, in the order of their identifiers: the read promises none.
async fn appliances<H: AppliancesHarness>(harness: &H) -> Vec<Appliance> {
    let listed = harness.unit().list_appliances().await;
    let mut appliances = listed.unwrap_or_else(|e| panic!("the appliances: {e}"));
    appliances.sort_by_key(|appliance| appliance.id().to_string());
    appliances
}

/// What a unit of a case of the repository records, since a unit keeps no write without one.
fn an_example_write() -> ObjectChange {
    ObjectChange {
        object_kind: APPLIANCE_OBJECT_KIND.to_string(),
        object_id: an_appliance_id(1).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed("example", json!(0), json!(1))],
    }
}

/// Runs a work of the store in a unit that commits it with the example entry.
async fn in_a_unit<H: AppliancesHarness, R>(
    harness: &H,
    work: impl AsyncFnOnce(&mut H::Stores) -> Result<R, H::Error>,
) -> R {
    let actor = the_person();
    let unit = harness.unit().run(
        &actor,
        async |stores: &mut H::Stores, entries: &mut Entries| {
            let value = work(stores).await?;
            entries.record(an_example_write());
            Ok(Outcome::Commit(value))
        },
    );
    unit.await.unwrap_or_else(|e| panic!("the unit: {e}"))
}

/// Each entry kept: its kind, its object, its action and its fields, in the order of their
/// recording, each made by the person.
async fn journaled<H: AppliancesHarness>(harness: &H) -> Vec<Entry> {
    let recorded = harness.recorded().await;
    recorded
        .into_iter()
        .map(|r| {
            assert_eq!(r.entry.actor(), &the_person());
            (
                r.entry.object_kind().to_string(),
                r.entry.object_id().to_string(),
                r.entry.action(),
                r.entry.fields().to_vec(),
            )
        })
        .collect()
}

fn appliance_entry(number: u16, action: ChangeAction, fields: Vec<FieldChange>) -> Entry {
    let id = an_appliance_id(number).to_string();
    (APPLIANCE_OBJECT_KIND.to_string(), id, action, fields)
}

async fn created<H: AppliancesHarness>(
    harness: &H,
    number: u16,
    name: &str,
    (power, utilisation): (Ratio, Option<Ratio>),
) -> Written<Appliance> {
    let ids = TheseIds::new([Uuid::from(an_appliance_id(number))]);
    let ports = ApplianceWithIdsPorts {
        writes: harness.unit(),
        ids: &ids,
    };
    let request = CreateApplianceRequest {
        name: name.to_string(),
        power,
        utilisation,
        actor: the_person(),
    };
    create_appliance(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the appliance created: {e}"))
}

async fn renamed<H: AppliancesHarness>(harness: &H, number: u16, name: &str) -> Written<Appliance> {
    let ports = AppliancePorts {
        writes: harness.unit(),
    };
    let request = RenameApplianceRequest {
        id: an_appliance_id(number),
        name: name.to_string(),
        actor: the_person(),
    };
    rename_appliance(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the appliance renamed: {e}"))
}

async fn changed<H: AppliancesHarness>(
    harness: &H,
    number: u16,
    (power, utilisation): (Option<Ratio>, Option<Ratio>),
) -> Written<Appliance> {
    let given = ApplianceFieldsGiven {
        power,
        utilisation,
        icon: None,
    };
    given_to(harness, number, given).await
}

async fn given_to<H: AppliancesHarness>(
    harness: &H,
    number: u16,
    given: ApplianceFieldsGiven,
) -> Written<Appliance> {
    let ports = AppliancePorts {
        writes: harness.unit(),
    };
    let request = ChangeApplianceRequest {
        id: an_appliance_id(number),
        given,
        actor: the_person(),
    };
    change_appliance(ports, request)
        .await
        .unwrap_or_else(|e| panic!("the appliance changed: {e}"))
}

fn accepted<T>(written: Written<T>) -> T {
    written.unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

// The repository of the appliances.

/// No appliance is kept before one is added, read outside a unit as for a change.
pub async fn reads_no_appliance_before_one_is_added<H: AppliancesHarness>() {
    let harness = harness::<H>().await;

    assert_eq!(appliances(&harness).await, []);
    let for_a_change = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.find_appliance_for_change(an_appliance_id(1)).await
    })
    .await;
    assert_eq!(for_a_change, None);
}

/// Keeps appliances, a power and a utilisation with a fraction exact, and reads them back as they
/// were added, outside a unit as for a change, one by its identifier or every one at once.
pub async fn keeps_appliances_as_they_were_added<H: AppliancesHarness>() {
    let harness = harness::<H>().await;
    let oven = an_appliance().named("Four ventilé exemple").build();
    let hob = an_appliance()
        .with_id(an_appliance_id(2))
        .named("Plaque à induction exemple")
        .of_power(Ratio::of(7, 2))
        .used_at(Ratio::of(125, 2))
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_appliance(&oven).await?,
            stores.add_appliance(&hob).await?,
        ))
    })
    .await;

    let added = ApplianceAddition::Added;
    assert_eq!(additions, (added, added));
    assert_eq!(appliances(&harness).await, [oven.clone(), hob.clone()]);
    let (for_a_change, every_one) = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.find_appliance_for_change(an_appliance_id(1)).await?,
            stores.every_appliance_for_change().await?,
        ))
    })
    .await;
    assert_eq!(for_a_change, Some(oven.clone()));
    let mut every_one = every_one;
    every_one.sort_by_key(|appliance| appliance.id().to_string());
    assert_eq!(every_one, [oven, hob]);
}

/// An appliance removed is no longer kept, the others staying as they were; an appliance none has
/// says so (CPT-16.8). One a step uses fails as an error where the steps are kept beside it, proved
/// on a database.
pub async fn removes_an_appliance_and_says_when_none_has_its_identifier<H: AppliancesHarness>() {
    let harness = harness::<H>().await;
    let oven = an_appliance().named("Four ventilé exemple").build();
    let hob = an_appliance()
        .with_id(an_appliance_id(2))
        .named("Plaque à induction exemple")
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_appliance(&oven).await?;
        stores.add_appliance(&hob).await?;
        Ok((
            stores.remove_appliance(an_appliance_id(1)).await?,
            stores.remove_appliance(an_appliance_id(1)).await?,
            stores.remove_appliance(an_appliance_id(9)).await?,
        ))
    })
    .await;

    assert_eq!(answers, (true, false, false));
    assert_eq!(appliances(&harness).await, [hob]);
}

/// A name belongs to one appliance whatever its accents and the case of its letters: a second
/// appliance that has it is refused as a value, the first kept.
pub async fn refuses_an_appliance_whose_name_another_has_whatever_its_accents_and_case<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    let oven = an_appliance().named("Four ventilé exemple").build();
    let same_name = an_appliance()
        .with_id(an_appliance_id(2))
        .named("four VENTILE exemple")
        .build();

    let additions = in_a_unit(&harness, async |stores: &mut H::Stores| {
        Ok((
            stores.add_appliance(&oven).await?,
            stores.add_appliance(&same_name).await?,
        ))
    })
    .await;

    let refused = ApplianceAddition::NameAlreadyUsed;
    assert_eq!(additions, (ApplianceAddition::Added, refused));
    assert_eq!(appliances(&harness).await, [oven]);
}

/// An appliance renamed keeps its power and its utilisation; a name another appliance has,
/// whatever its accents and case, is refused as a value; its own name in another case is not
/// another's; an appliance none has says so.
pub async fn renames_an_appliance_unless_another_has_the_name_and_says_when_none_has_its_identifier<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    let oven = an_appliance()
        .named("Four ventilé exemple")
        .used_at(whole(60))
        .build();
    let hob = an_appliance()
        .with_id(an_appliance_id(2))
        .named("Plaque exemple")
        .build();
    let in_capitals = oven.renamed("FOUR VENTILÉ EXEMPLE").expect("a name").0;
    let as_the_hob = oven.renamed("plaque EXEMPLE").expect("a name").0;
    let unknown = an_appliance()
        .with_id(an_appliance_id(9))
        .named("Batteur exemple")
        .build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_appliance(&oven).await?;
        stores.add_appliance(&hob).await?;
        Ok([
            stores.rename_appliance(&as_the_hob).await?,
            stores.rename_appliance(&unknown).await?,
            stores.rename_appliance(&in_capitals).await?,
        ])
    })
    .await;

    assert_eq!(
        answers,
        [
            ApplianceRenaming::NameAlreadyUsed,
            ApplianceRenaming::UnknownAppliance,
            ApplianceRenaming::Renamed,
        ]
    );
    assert_eq!(appliances(&harness).await, [in_capitals, hob]);
}

/// The power, the utilisation and the icon of an appliance replaced say so, its name kept as it
/// was; an appliance none has says it was not, and nothing changes.
pub async fn replaces_the_power_the_utilisation_and_the_icon_of_an_appliance_and_says_when_none_has_its_identifier<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    let oven = an_appliance().named("Four ventilé exemple").build();
    let changed = an_appliance()
        .named("Un autre nom exemple")
        .of_power(Ratio::of(11, 2))
        .used_at(whole(60))
        .with_icon("bouilloire")
        .build();
    let unknown = an_appliance().with_id(an_appliance_id(9)).build();

    let answers = in_a_unit(&harness, async |stores: &mut H::Stores| {
        stores.add_appliance(&oven).await?;
        Ok([
            stores.replace_appliance(&unknown).await?,
            stores.replace_appliance(&changed).await?,
        ])
    })
    .await;

    assert_eq!(answers, [false, true]);
    let expected = an_appliance()
        .named("Four ventilé exemple")
        .of_power(Ratio::of(11, 2))
        .used_at(whole(60))
        .with_icon("bouilloire")
        .build();
    assert_eq!(appliances(&harness).await, [expected]);
}

/// A unit that fails after it kept an appliance and recorded its entry keeps neither.
pub async fn keeps_neither_an_appliance_nor_an_entry_when_the_work_fails_after_both<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    let oven = an_appliance().build();

    let actor = the_person();
    let failed = harness
        .unit()
        .run(
            &actor,
            async |stores: &mut H::Stores, entries: &mut Entries| {
                stores.add_appliance(&oven).await?;
                entries.record(an_example_write());
                Err::<Outcome<()>, _>(harness.a_failure())
            },
        )
        .await;

    assert!(matches!(failed, Err(WriteFailure::Failed(_))));
    assert_eq!(appliances(&harness).await, []);
    assert!(harness.recorded().await.is_empty());
}

// The appliances written through their use cases.

/// AC1: an appliance created without a utilisation is read again at 100 %, in the order of the
/// names, the journal holding its creation with every field.
pub async fn creates_an_appliance_at_full_utilisation_journaled_with_every_field<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;

    let oven = accepted(created(&harness, 1, "Four ventilé", (whole(6), None)).await);
    let hob = (Ratio::of(7, 2), Some(Ratio::of(125, 2)));
    accepted(created(&harness, 2, "Batteur exemple", hob).await);

    let expected = an_appliance().named("Four ventilé").build();
    assert_eq!(oven, expected);
    assert_eq!(oven.utilisation(), &whole(100));
    let read = read_appliances(harness.unit()).await;
    let names: Vec<String> = read
        .unwrap_or_else(|e| panic!("the appliances: {e}"))
        .iter()
        .map(|appliance| appliance.name().value().to_string())
        .collect();
    assert_eq!(names, ["Batteur exemple", "Four ventilé"]);
    assert_eq!(
        journaled(&harness).await,
        [
            appliance_entry(
                1,
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Four ventilé")),
                    FieldChange::created("power", ratio("6", "1")),
                    FieldChange::created("utilisation", ratio("100", "1")),
                    FieldChange::created("icon", json!("four")),
                ]
            ),
            appliance_entry(
                2,
                ChangeAction::Created,
                vec![
                    FieldChange::created("name", json!("Batteur exemple")),
                    FieldChange::created("power", ratio("7", "2")),
                    FieldChange::created("utilisation", ratio("125", "2")),
                    FieldChange::created("icon", json!("batteur")),
                ]
            ),
        ]
    );
}

/// AC2: an appliance renamed and changed is read again with the change, the journal holding each
/// field that differs before and after; what it had keeps and records nothing.
pub async fn renames_and_changes_an_appliance_journaled_before_and_after_and_records_nothing_for_what_it_had<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(created(&harness, 1, "Four ventilé", (whole(6), None)).await);

    accepted(changed(&harness, 1, (None, Some(whole(60)))).await);
    accepted(changed(&harness, 1, (Some(Ratio::of(13, 2)), None)).await);
    accepted(changed(&harness, 1, (Some(Ratio::of(26, 4)), Some(whole(60)))).await);
    accepted(renamed(&harness, 1, "Four mixte").await);
    let after = accepted(renamed(&harness, 1, "Four mixte").await);

    let expected = an_appliance()
        .named("Four mixte")
        .of_power(Ratio::of(13, 2))
        .used_at(whole(60))
        .build();
    assert_eq!(after, expected);
    assert_eq!(appliances(&harness).await, [expected]);
    let entries = journaled(&harness).await;
    assert_eq!(
        entries[1..],
        [
            appliance_entry(
                1,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "utilisation",
                    ratio("100", "1"),
                    ratio("60", "1")
                )]
            ),
            appliance_entry(
                1,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "power",
                    ratio("6", "1"),
                    ratio("13", "2")
                )]
            ),
            appliance_entry(
                1,
                ChangeAction::Changed,
                vec![FieldChange::changed(
                    "name",
                    json!("Four ventilé"),
                    json!("Four mixte")
                )]
            ),
        ]
    );
}

/// An appliance whose name suggests no icon takes the flame; its icon changed alone is read again,
/// the journal holding it before and after, its name kept and the same icon given recording
/// nothing; a key none of the catalogue is refused on its field, and nothing is written.
pub async fn changes_the_icon_of_an_appliance_journaled_and_refuses_a_key_none_of_the_catalogue<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    let first = accepted(created(&harness, 1, "Exemple 42", (whole(2), None)).await);
    let icon = |key: &str| ApplianceFieldsGiven {
        icon: Some(key.to_string()),
        ..ApplianceFieldsGiven::default()
    };

    let after = accepted(given_to(&harness, 1, icon("bouilloire")).await);
    accepted(given_to(&harness, 1, icon("bouilloire")).await);
    let refused = given_to(&harness, 1, icon("Bouilloire")).await;

    assert_eq!(first.icon().as_str(), "flame");
    let expected = an_appliance()
        .named("Exemple 42")
        .of_power(whole(2))
        .with_icon("bouilloire")
        .build();
    assert_eq!(after, expected);
    assert_eq!(appliances(&harness).await, [expected]);
    let refusal = refused.expect_err("a key none of the catalogue");
    assert_eq!(refusal.outcome.field(), Some(ApplianceField::Icon));
    assert_eq!(
        journaled(&harness).await[1..],
        [appliance_entry(
            1,
            ChangeAction::Changed,
            vec![FieldChange::changed(
                "icon",
                json!("flame"),
                json!("bouilloire")
            )]
        )]
    );
}

/// AC3: a power of zero or below, a utilisation of zero or above 100 %, and a name another
/// appliance has whatever its accents and case are each refused on its field, naming the rule,
/// created, renamed or changed, and nothing is written.
pub async fn refuses_a_power_not_above_zero_a_utilisation_out_of_bounds_and_a_name_taken_on_their_fields<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(created(&harness, 1, "Four ventilé", (whole(6), None)).await);
    accepted(created(&harness, 2, "Plaque exemple", (whole(3), None)).await);
    let kept = appliances(&harness).await;
    let recorded = harness.recorded().await.len();
    let over_full = Ratio::of(10001, 100);

    let refusals: Vec<Written<Appliance>> = vec![
        created(&harness, 3, "Batteur exemple", (whole(0), None)).await,
        created(&harness, 3, "Batteur exemple", (whole(-1), None)).await,
        changed(&harness, 1, (Some(whole(0)), None)).await,
        created(&harness, 3, "Batteur exemple", (whole(1), Some(whole(0)))).await,
        created(&harness, 3, "Batteur exemple", (whole(1), Some(over_full))).await,
        changed(&harness, 1, (None, Some(whole(101)))).await,
        changed(&harness, 1, (None, Some(Ratio::of(-1, 2)))).await,
        created(&harness, 3, "four VENTILE", (whole(6), None)).await,
        renamed(&harness, 2, "FOUR ventile").await,
    ];

    let said: Vec<(Option<ApplianceField>, String)> = refusals
        .into_iter()
        .map(|written| {
            let refusal = written.expect_err("a refused write");
            (refusal.outcome.field(), refusal.message)
        })
        .collect();
    let on = |field, message: &str| (Some(field), message.to_string());
    let name_taken = on(ApplianceField::Name, APPLIANCE_NAME_ALREADY_USED_MESSAGE);
    let power = on(ApplianceField::Power, POWER_NOT_ABOVE_ZERO_MESSAGE);
    let utilisation = on(ApplianceField::Utilisation, UTILISATION_MESSAGE);
    assert_eq!(
        said,
        [
            power.clone(),
            power.clone(),
            power,
            utilisation.clone(),
            utilisation.clone(),
            utilisation.clone(),
            utilisation,
            name_taken.clone(),
            name_taken,
        ]
    );
    assert_eq!(appliances(&harness).await, kept);
    assert_eq!(harness.recorded().await.len(), recorded);
}

/// An appliance no step uses is deleted with its entry, which holds every field; one steps use is
/// refused as `appliance_in_use`, naming their recipes in the order of their names, and one none
/// has as unknown, nothing written for either (CPT-16.20).
pub async fn deletes_an_appliance_no_step_uses_journaled_and_refuses_one_steps_use_naming_their_recipes<
    H: AppliancesHarness,
>() {
    let harness = harness::<H>().await;
    accepted(created(&harness, 1, "Four ventilé", (whole(6), Some(whole(60)))).await);
    accepted(created(&harness, 2, "Cellule exemple", (Ratio::of(6, 5), None)).await);
    let recipe = |number: u128, name: &str| RecipeUsingAnAppliance {
        id: Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e00 + number).into(),
        name: name.to_string(),
    };
    let (tart, flan) = (
        recipe(1, "Tartelette citron exemple"),
        recipe(2, "Flan exemple"),
    );
    let recipes = InMemoryRecipesUsingAppliances::<H::Error>::default()
        .using(an_appliance_id(1), tart.clone())
        .using(an_appliance_id(1), flan.clone());
    let kept = appliances(&harness).await;
    let from = harness.recorded().await.len();
    let delete = async |number: u16| {
        let ports = DeleteAppliancePorts {
            writes: harness.unit(),
            recipes: &recipes,
        };
        let request = DeleteApplianceRequest {
            id: an_appliance_id(number),
            actor: the_person(),
        };
        let deleted = delete_appliance(ports, request).await;
        deleted.unwrap_or_else(|e| panic!("the deletion: {e}"))
    };

    let refused = delete(1).await.expect_err("steps use the oven");
    let unknown = delete(9).await.expect_err("none has it");

    assert_eq!(
        refused.outcome,
        DeleteApplianceOutcome::ApplianceInUse {
            recipes: vec![flan, tart]
        }
    );
    assert_eq!(
        refused.message,
        "the appliance \"Four ventilé\" cannot be deleted: it is used by the recipe \"Flan \
         exemple\", the recipe \"Tartelette citron exemple\""
    );
    assert_eq!(unknown.outcome, DeleteApplianceOutcome::UnknownAppliance);
    assert_eq!(appliances(&harness).await, kept);
    assert_eq!(harness.recorded().await.len(), from);

    delete(2)
        .await
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(appliances(&harness).await, kept[..1]);
    assert_eq!(
        journaled(&harness).await[from..],
        [appliance_entry(
            2,
            ChangeAction::Deleted,
            vec![
                FieldChange::deleted("name", json!("Cellule exemple")),
                FieldChange::deleted("power", ratio("6", "5")),
                FieldChange::deleted("utilisation", ratio("100", "1")),
                FieldChange::deleted("icon", json!("cellule-refroidissement")),
            ]
        )]
    );
}

/// The tests of every case of this suite for a harness: `appliances_contract!(Harness, #[test]
/// with at_once)` or `appliances_contract!(Harness, #[tokio::test] async)`.
#[macro_export]
macro_rules! appliances_contract {
    ($($form:tt)*) => {
        $crate::__profitability_contract_tests!(appliances; [$($form)*];
            reads_no_appliance_before_one_is_added,
            keeps_appliances_as_they_were_added,
            removes_an_appliance_and_says_when_none_has_its_identifier,
            refuses_an_appliance_whose_name_another_has_whatever_its_accents_and_case,
            renames_an_appliance_unless_another_has_the_name_and_says_when_none_has_its_identifier,
            replaces_the_power_the_utilisation_and_the_icon_of_an_appliance_and_says_when_none_has_its_identifier,
            keeps_neither_an_appliance_nor_an_entry_when_the_work_fails_after_both,
            creates_an_appliance_at_full_utilisation_journaled_with_every_field,
            renames_and_changes_an_appliance_journaled_before_and_after_and_records_nothing_for_what_it_had,
            changes_the_icon_of_an_appliance_journaled_and_refuses_a_key_none_of_the_catalogue,

            refuses_a_power_not_above_zero_a_utilisation_out_of_bounds_and_a_name_taken_on_their_fields,
            deletes_an_appliance_no_step_uses_journaled_and_refuses_one_steps_use_naming_their_recipes,
        );
    };
}
