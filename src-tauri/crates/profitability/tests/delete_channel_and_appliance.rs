//! Deleting a channel and an appliance (CPT-16.20 AC1 to AC3), and the undo of each from the
//! change journal, on the venue's stores in memory holding the example data, written through the
//! in-memory write unit whose journal the stores read inside a unit, with a clock a test moves.
//! The recipes whose steps use an appliance are given as Recipes would give them. Every name and
//! figure is an example of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{appliance_id, channel_id, recipe_id};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, FieldChange, RecordedEntry, UndoOutcome, WriteId,
};
use comptoir_kernel::Ratio;
use comptoir_kernel::Refusal;
use comptoir_profitability::testing::{
    InMemoryAppliances, InMemoryChannels, InMemoryFixedCharges, InMemoryKwhPrices,
    InMemoryProductsToSell, InMemoryRecipesUsingAppliances, InMemoryVenue, InMemoryVenueSettings,
    InMemoryWorkSettings, a_venue,
};
use comptoir_profitability::{
    Appliance, ApplianceId, ApplianceReading, ApplianceWithIdsPorts, Channel, ChannelId,
    ChannelReading, ChannelWithIdsPorts, CreateApplianceRequest, CreateChannelRequest,
    DeleteApplianceOutcome, DeleteAppliancePorts, DeleteApplianceRequest, DeleteChannelOutcome,
    DeleteChannelPorts, DeleteChannelRequest, DeletedProfitabilityObject, Product, ProductToSell,
    RecipeId, RecipeUsingAnAppliance, UndoProfitabilityDeletionPorts,
    UndoProfitabilityDeletionRequest, UndoProfitabilityWritePorts, UndoProfitabilityWriteRequest,
    create_appliance, create_channel, delete_appliance, delete_channel,
    undo_profitability_deletion, undo_profitability_write,
};
use serde_json::{Value, json};

use support::channel_cost_cases::{
    channels_of_the_set, products_of_the_set_to_sell, sales_of_the_set,
};
use support::example_set::{appliances_of_the_set, settings_of_the_set};

/// The example data's today, at 10:00 at the venue.
const NOW: &str = "2026-11-30T09:00:00Z";
/// Later that morning, the time of a second write.
const LATER: &str = "2026-11-30T09:20:00Z";

type TheVenue = InMemoryWriteUnit<InMemoryVenueSettings>;

/// The venue's stores holding the example data, its channels with their sales and its appliances.
fn the_example_data() -> InMemoryVenueSettings {
    let settings = settings_of_the_set();
    InMemoryVenueSettings {
        venue: InMemoryVenue::holding(a_venue().build()),
        charges: InMemoryFixedCharges::holding(&settings.fixed_charges),
        work: InMemoryWorkSettings::holding(
            settings.target_hourly_rate.values(),
            settings.production_hours.values(),
        ),
        appliances: InMemoryAppliances::holding(&appliances_of_the_set()),
        kwh_prices: InMemoryKwhPrices::holding(settings.kwh_price.values()),
        channels: InMemoryChannels::holding(&channels_of_the_set()).selling(&sales_of_the_set()),
        ..InMemoryVenueSettings::default()
    }
}

fn tart() -> RecipeUsingAnAppliance {
    RecipeUsingAnAppliance {
        id: RecipeId::from(recipe_id::TARTELETTE),
        name: "Tartelette citron meringu\u{E9}e".to_string(),
    }
}

fn flan() -> RecipeUsingAnAppliance {
    RecipeUsingAnAppliance {
        id: RecipeId::from(recipe_id::FLAN),
        name: "Flan vanille".to_string(),
    }
}

fn four_ventile() -> ApplianceId {
    ApplianceId::from(appliance_id::FOUR_VENTILE)
}

fn cellule() -> ApplianceId {
    ApplianceId::from(appliance_id::CELLULE_DE_REFROIDISSEMENT)
}

fn commande() -> ChannelId {
    ChannelId::from(channel_id::COMMANDE)
}

fn evenement() -> ChannelId {
    ChannelId::from(channel_id::EVENEMENT)
}

/// The stores holding the example data, the unit whose journal they read, the products to sell,
/// the recipes whose steps use the oven, and the clock.
struct Given {
    unit: TheVenue,
    products: InMemoryProductsToSell,
    recipes: InMemoryRecipesUsingAppliances,
    clock: Arc<FixedClock>,
    ids: Arc<IdsInOrder>,
}

impl Given {
    fn new() -> Self {
        let journal = InMemoryJournal::default();
        let clock = Arc::new(FixedClock::at(time(NOW)));
        let ids = Arc::new(IdsInOrder::default());
        let recorder = ChangeRecorder::new(clock.clone(), ids.clone(), example_station());
        let stores = the_example_data().reading(journal.clone());
        Self {
            unit: InMemoryWriteUnit::on(journal, stores, recorder),
            products: products_of_the_set_to_sell(),
            recipes: InMemoryRecipesUsingAppliances::default()
                .using(four_ventile(), tart())
                .using(four_ventile(), flan()),
            clock,
            ids,
        }
    }

    fn at(&self, instant: &str) {
        self.clock.set(time(instant));
    }

    fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }

    fn latest(&self) -> RecordedEntry {
        self.recorded().pop().expect("an entry")
    }

    fn latest_write(&self) -> WriteId {
        self.latest()
            .entry
            .write()
            .expect("the write of the latest entry")
    }

    fn channels(&self) -> Vec<Channel> {
        at_once(self.unit.list_channels()).expect("the channels")
    }

    fn channel_names(&self) -> Vec<String> {
        let channels = self.channels();
        channels
            .iter()
            .map(|channel| channel.name().value().to_string())
            .collect()
    }

    /// Every appliance, by their identifiers: the read promises no order.
    fn appliances(&self) -> Vec<Appliance> {
        let mut appliances = at_once(self.unit.list_appliances()).expect("the appliances");
        appliances.sort_by_key(|appliance| appliance.id().to_string());
        appliances
    }

    fn create_channel(&self, name: &str) -> Channel {
        let ports = ChannelWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateChannelRequest {
            name: name.to_string(),
            actor: Actor::Person,
        };
        let created = at_once(create_channel(ports, request)).expect("no failure");
        created.unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn create_appliance(&self, name: &str) -> Appliance {
        let ports = ApplianceWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateApplianceRequest {
            name: name.to_string(),
            power: Ratio::from(2),
            utilisation: None,
            actor: Actor::Person,
        };
        let created = at_once(create_appliance(ports, request)).expect("no failure");
        created.unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn delete_channel(&self, id: ChannelId) -> Result<(), Refusal<DeleteChannelOutcome>> {
        let ports = DeleteChannelPorts {
            writes: &self.unit,
            products: &self.products,
        };
        let request = DeleteChannelRequest {
            id,
            actor: Actor::Person,
        };
        at_once(delete_channel(ports, request)).expect("no failure")
    }

    fn delete_appliance(&self, id: ApplianceId) -> Result<(), Refusal<DeleteApplianceOutcome>> {
        let ports = DeleteAppliancePorts {
            writes: &self.unit,
            recipes: &self.recipes,
        };
        let request = DeleteApplianceRequest {
            id,
            actor: Actor::Person,
        };
        at_once(delete_appliance(ports, request)).expect("no failure")
    }

    fn undo_the_deletion(&self, object: DeletedProfitabilityObject) -> Result<(), UndoOutcome> {
        let ports = UndoProfitabilityDeletionPorts {
            writes: &self.unit,
            products: &self.products,
        };
        let request = UndoProfitabilityDeletionRequest {
            object,
            actor: Actor::Person,
        };
        at_once(undo_profitability_deletion(ports, request))
            .expect("no failure")
            .map_err(|refusal| refusal.outcome)
    }

    /// Undoes a write, the undo of an undo among them, which the undo accepts.
    fn undone(&self, write: WriteId) {
        let ports = UndoProfitabilityWritePorts {
            writes: &self.unit,
            products: &self.products,
        };
        let request = UndoProfitabilityWriteRequest {
            write,
            actor: Actor::Person,
        };
        let undone: Result<_, WriteFailure> = at_once(undo_profitability_write(ports, request));
        if let Err(refusal) = undone.expect("no failure") {
            panic!("the undo was refused: {}", refusal.message);
        }
    }
}

type WriteFailure = comptoir_journal::WriteFailure<InMemoryFailure>;

/// The kind, the identifier, the action and the fields of an entry.
fn described(recorded: &RecordedEntry) -> (String, String, ChangeAction, Vec<FieldChange>) {
    let entry = &recorded.entry;
    (
        entry.object_kind().to_string(),
        entry.object_id().to_string(),
        entry.action(),
        entry.fields().to_vec(),
    )
}

/// AC1: "Traiteur", created for the test and selling nothing, is deleted: it is gone, its entry
/// holds every field and its position, and the undo of that deletion brings it back under its
/// identifier, after the four channels of the set, its creation journaled as the undo of the
/// deletion's write.
#[test]
fn ac1_a_channel_that_sells_nothing_is_deleted_with_every_field_and_its_undo_brings_it_back() {
    let given = Given::new();
    let names = given.channel_names();
    let traiteur = given.create_channel("Traiteur");
    given.at(LATER);

    given
        .delete_channel(traiteur.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(given.channel_names(), names);
    let deletion = given.latest();
    let fields = vec![
        FieldChange::deleted("name", json!("Traiteur")),
        FieldChange::deleted("defaultVatRate", Value::Null),
        FieldChange::deleted("flatAmountPerPiece", Value::Null),
        FieldChange::deleted("targetMarginRate", Value::Null),
        FieldChange::deleted("position", json!(5)),
    ];
    assert_eq!(
        described(&deletion),
        (
            "channel".to_string(),
            traiteur.id().to_string(),
            ChangeAction::Deleted,
            fields
        )
    );

    let undone = given.undo_the_deletion(DeletedProfitabilityObject::Channel(traiteur.id()));

    assert_eq!(undone, Ok(()));
    let channels = given.channels();
    assert_eq!(channels.last(), Some(&traiteur));
    let restore = given.latest();
    assert_eq!(restore.entry.action(), ChangeAction::Created);
    assert_eq!(restore.entry.undoes(), deletion.entry.write());
}

/// AC2: Événement, which sells nothing in the example data, is deleted; Commande, which sells the
/// tart, is refused as `channel_sells`, naming its products in the order of their names, and
/// nothing is written: its rows and the journal stay as they were.
#[test]
fn ac2_evenement_is_deleted_and_commande_is_refused_as_channel_sells_naming_its_products() {
    let given = Given::new();

    given
        .delete_channel(evenement())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let channels = given.channels();
    let journal = given.recorded();

    let refusal = given
        .delete_channel(commande())
        .expect_err("Commande sells");

    assert_eq!(
        given.channel_names(),
        ["Salon de th\u{E9}", "Commande", "March\u{E9}"]
    );
    let DeleteChannelOutcome::ChannelSells { products } = &refusal.outcome else {
        panic!("not channel_sells: {:?}", refusal.outcome);
    };
    let named: Vec<&str> = products.iter().map(ProductToSell::name).collect();
    assert_eq!(
        named,
        [
            "Entremets framboise pistache",
            "Flan vanille",
            "Limonade 33 cl",
            "Paris-brest individuel",
            "Tartelette citron meringu\u{E9}e",
        ]
    );
    assert!(matches!(products[2].product(), Product::Article(_)));
    assert_eq!(
        refusal.message,
        "the channel \"Commande\" cannot be deleted: it sells the recipe \"Entremets framboise \
         pistache\", the recipe \"Flan vanille\", the article \"Limonade 33 cl\" and 2 more"
    );
    assert_eq!(given.channels(), channels);
    assert_eq!(given.recorded(), journal);
}

/// AC3: Four ventilé, which steps of the tart and of the flan use, is refused as
/// `appliance_in_use`, naming the recipes, nothing written; the cooling cell, which no step uses,
/// is deleted with every field, and its undo brings it back under its identifier.
#[test]
fn ac3_an_appliance_a_step_uses_is_refused_naming_the_recipes_and_one_no_step_uses_is_deleted() {
    let given = Given::new();
    let appliances = given.appliances();
    let journal = given.recorded();

    let refusal = given
        .delete_appliance(four_ventile())
        .expect_err("steps use the oven");

    assert_eq!(
        refusal.outcome,
        DeleteApplianceOutcome::ApplianceInUse {
            recipes: vec![flan(), tart()]
        }
    );
    assert_eq!(
        refusal.message,
        "the appliance \"Four ventil\u{E9}\" cannot be deleted: it is used by the recipe \"Flan \
         vanille\", the recipe \"Tartelette citron meringu\u{E9}e\""
    );
    assert_eq!(given.appliances(), appliances);
    assert_eq!(given.recorded(), journal);

    let cell = appliances
        .iter()
        .find(|appliance| appliance.id() == cellule())
        .expect("the cooling cell")
        .clone();
    given
        .delete_appliance(cellule())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert!(given.appliances().iter().all(|kept| kept.id() != cellule()));
    let deletion = given.latest();
    let (kind, id, action, fields) = described(&deletion);
    assert_eq!(
        (kind.as_str(), id, action),
        ("appliance", cellule().to_string(), ChangeAction::Deleted)
    );
    let named: Vec<&str> = fields.iter().map(FieldChange::name).collect();
    assert_eq!(named, ["name", "power", "utilisation", "icon"]);
    assert_eq!(
        fields[0],
        FieldChange::deleted("name", json!("Cellule de refroidissement"))
    );

    let undone = given.undo_the_deletion(DeletedProfitabilityObject::Appliance(cellule()));

    assert_eq!(undone, Ok(()));
    assert!(given.appliances().contains(&cell));
}

/// A channel or an appliance none has is refused as unknown, and nothing is written.
#[test]
fn a_channel_or_an_appliance_none_has_is_refused_as_unknown_and_nothing_is_written() {
    let given = Given::new();
    let journal = given.recorded();
    let none = ChannelId::from(uuid::Uuid::from_u128(9));

    let channel = given.delete_channel(none).expect_err("unknown");
    let appliance = given
        .delete_appliance(ApplianceId::from(uuid::Uuid::from_u128(9)))
        .expect_err("unknown");

    assert_eq!(channel.outcome, DeleteChannelOutcome::UnknownChannel);
    assert_eq!(appliance.outcome, DeleteApplianceOutcome::UnknownAppliance);
    assert_eq!(given.recorded(), journal);
}

/// Événement deleted, then a channel created after it: its undo brings it back at its position,
/// before the one created since.
#[test]
fn a_channel_deleted_comes_back_at_its_position_before_a_channel_created_since() {
    let given = Given::new();
    let names = given.channel_names();
    given
        .delete_channel(evenement())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given.at(LATER);
    given.create_channel("Livraison");

    let undone = given.undo_the_deletion(DeletedProfitabilityObject::Channel(evenement()));

    assert_eq!(undone, Ok(()));
    let with: Vec<String> = names
        .iter()
        .cloned()
        .chain(["Livraison".to_string()])
        .collect();
    assert_eq!(given.channel_names(), with);
}

/// A channel or an appliance whose name another took since its deletion is refused as
/// `name_taken`, nothing written; once that other one is gone, the undo brings it back.
#[test]
fn the_undo_of_a_deletion_whose_name_was_taken_since_is_refused_as_name_taken() {
    let given = Given::new();
    given
        .delete_channel(evenement())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
        .delete_appliance(cellule())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given.at(LATER);
    let channel = given.create_channel("EVENEMENT");
    let appliance = given.create_appliance("cellule de refroidissement");
    let journal = given.recorded();

    let channel_back = given.undo_the_deletion(DeletedProfitabilityObject::Channel(evenement()));
    let appliance_back = given.undo_the_deletion(DeletedProfitabilityObject::Appliance(cellule()));

    assert_eq!(channel_back, Err(UndoOutcome::NameTaken));
    assert_eq!(appliance_back, Err(UndoOutcome::NameTaken));
    assert_eq!(given.recorded(), journal);
    given
        .delete_channel(channel.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
        .delete_appliance(appliance.id())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Channel(evenement())),
        Ok(())
    );
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Appliance(cellule())),
        Ok(())
    );
}

/// The undo of the deletion of a channel and of an appliance is itself undone: they are deleted
/// again, each with its entry, and the undo of that brings them back once more.
#[test]
fn the_undo_of_a_deletion_is_undone_then_undone_again() {
    let given = Given::new();
    let names = given.channel_names();
    let appliances = given.appliances();
    given
        .delete_channel(evenement())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
        .delete_appliance(cellule())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given.at(LATER);
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Channel(evenement())),
        Ok(())
    );
    let channel_back = given.latest_write();
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Appliance(cellule())),
        Ok(())
    );
    let appliance_back = given.latest_write();

    given.undone(channel_back);
    given.undone(appliance_back);

    assert!(
        !given
            .channel_names()
            .contains(&"\u{C9}v\u{E9}nement".to_string())
    );
    assert!(given.appliances().iter().all(|kept| kept.id() != cellule()));
    let deleted_again = given.recorded();
    let deleted_again: Vec<_> = deleted_again.iter().rev().take(2).map(described).collect();
    assert_eq!(deleted_again[0].2, ChangeAction::Deleted);
    assert_eq!(deleted_again[1].2, ChangeAction::Deleted);
    assert_eq!(
        deleted_again[1].3.last(),
        Some(&FieldChange::deleted("position", json!(4)))
    );

    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Channel(evenement())),
        Ok(())
    );
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Appliance(cellule())),
        Ok(())
    );
    assert_eq!(given.channel_names(), names);
    assert_eq!(given.appliances(), appliances);
}
