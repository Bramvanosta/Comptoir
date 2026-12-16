//! The undo of a write of Profitability from the change journal (CPT-16.8, on the rule of
//! CPT-16.1), and of the removal of a dated value and of a packaging, on the venue's stores in
//! memory holding the example data, loaded through the builders, written through the in-memory
//! write unit whose journal the stores read inside a unit, with a clock a test moves. Every name
//! and figure is an example of a fictional tea room.

#[allow(dead_code, reason = "each test file uses a part of the support")]
mod support;

use std::sync::Arc;

use comptoir_example_data::{
    appliance_id, article_id, channel_id, fixed_charge_amount_id, fixed_charge_id, kwh_price_id,
    production_hours_id, recipe_id, target_hourly_rate_id,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{
    FixedClock, IdsInOrder, InMemoryFailure, InMemoryJournal, InMemoryWriteUnit, at_once,
};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, Entries, FieldChange, LaterChange, ObjectChange, Outcome,
    RecordedEntry, UndoOutcome, WriteFailure, WriteId, WriteUnit,
};
use comptoir_kernel::testing::FixedStationTime;
use comptoir_kernel::{Amount, CalendarDay, Ratio, Refusal, shown_percent};
use comptoir_profitability::testing::{
    InMemoryAppliances, InMemoryChannels, InMemoryCostsToRead, InMemoryFixedCharges,
    InMemoryKwhPrices, InMemoryProductsToSell, InMemoryVenue, InMemoryVenueSettings,
    InMemoryWorkSettings, a_venue,
};
use comptoir_profitability::{
    AddFixedChargeAmountRequest, AddPackagingPorts, AddPackagingRequest, ApplianceId,
    ApplianceReading, ApplianceWithIdsPorts, ArticleId, ChangeChannelRequest,
    ChangeSellingPriceRequest, ChannelChange, ChannelId, ChannelPorts, ChannelReading,
    ChannelWithIdsPorts, ChargePeriod, ChoosePackagingRequest, CorrectProductionHoursRequest,
    CorrectTargetHourlyRateRequest, CostReadFailure, CountedParts, CreateApplianceRequest,
    CreateChannelRequest, CreateFixedChargeRequest, Dated, DeletedProfitabilityObject, FixedCharge,
    FixedChargeAmountId, FixedChargeId, FixedChargeOutcome, FixedChargePorts, FixedChargeReading,
    FixedChargeWithIdsPorts, KwhPrice, KwhPriceId, KwhPriceReading, Margin, Product,
    ProductionHours, ProductionHoursId, RecipeId, RemoveFixedChargeAmountRequest,
    RemoveKwhPriceRequest, RemovePackagingRequest, RemoveTargetHourlyRateRequest, Sale, SalePorts,
    SaleReading, SellProductPorts, SellProductRequest, SetTargetHourlyRateRequest,
    TargetHourlyRate, TargetHourlyRateId, TypedFixedChargeAmount, UndoProfitabilityDeletionPorts,
    UndoProfitabilityDeletionRequest, UndoProfitabilityWriteOutcome, UndoProfitabilityWritePorts,
    UndoProfitabilityWriteRequest, WorkSettingPorts, WorkSettingReading, WorkSettingWithIdsPorts,
    add_fixed_charge_amount, add_packaging, change_channel, change_selling_price, choose_packaging,
    correct_production_hours, correct_target_hourly_rate, create_appliance, create_channel,
    create_fixed_charge, read_full_cost, read_margins_of_product, remove_fixed_charge_amount,
    remove_kwh_price, remove_packaging, remove_target_hourly_rate, sell_product,
    set_target_hourly_rate, undo_profitability_deletion, undo_profitability_write,
};
use serde_json::json;

use support::channel_cost_cases::{
    channels_of_the_set, products_of_the_set_to_sell, sales_of_the_set,
};
use support::example_set::{
    appliances_of_the_set, example_set_to_cost, recipes_of_the_set_linked, settings_of_the_set,
};
use support::full_cost_cases::shown;

/// The example data's today, at 10:00 at the venue.
const NOW: &str = "2026-11-30T09:00:00Z";
/// Later that morning, the time of a second write.
const LATER: &str = "2026-11-30T09:20:00Z";
/// Later still, the time of a third write.
const LATEST: &str = "2026-11-30T09:40:00Z";

type TheVenue = InMemoryWriteUnit<InMemoryVenueSettings>;
type Undone =
    Result<Result<(), Refusal<UndoProfitabilityWriteOutcome>>, WriteFailure<InMemoryFailure>>;

/// The assistant that writes, with the name it declared.
fn assistant() -> Actor {
    Actor::Assistant {
        name: "Assistant exemple".to_string(),
    }
}

fn day(text: &str) -> CalendarDay {
    CalendarDay::parse(text).unwrap_or_else(|refusal| panic!("{text}: {}", refusal.message))
}

/// The venue's stores holding the example data: the venue, its fixed charges, the settings of its
/// work, its appliances, the price of its kWh, and its channels with their sales.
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

/// The stores holding the example data, the unit whose journal they read, the products to sell
/// and the costs of the set, and the clock.
struct Given {
    unit: TheVenue,
    products: InMemoryProductsToSell,
    costs: InMemoryCostsToRead,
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
            costs: InMemoryCostsToRead::holding(
                recipes_of_the_set_linked(),
                example_set_to_cost(None).articles,
            ),
            clock,
            ids,
        }
    }

    /// The clock at another instant, for the writes after.
    fn at(&self, instant: &str) {
        self.clock.set(time(instant));
    }

    fn recorded(&self) -> Vec<RecordedEntry> {
        self.unit.recorded()
    }

    fn latest(&self) -> RecordedEntry {
        self.recorded().pop().expect("an entry")
    }

    /// The write of the latest entry of the journal.
    fn latest_write(&self) -> WriteId {
        self.latest()
            .entry
            .write()
            .expect("the write of the latest entry")
    }

    /// The entries of a write, in the order of their recording.
    fn entries_of(&self, write: WriteId) -> Vec<RecordedEntry> {
        let recorded = self.recorded();
        recorded
            .into_iter()
            .filter(|recorded| recorded.entry.write() == Some(write))
            .collect()
    }

    /// Undoes the write by the person at the station.
    fn undo(&self, write: WriteId) -> Undone {
        let ports = UndoProfitabilityWritePorts {
            writes: &self.unit,
            products: &self.products,
        };
        let request = UndoProfitabilityWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_profitability_write(ports, request))
    }

    /// Undoes the write, which the undo accepts, and gives the write of the undo.
    fn undone(&self, write: WriteId) -> WriteId {
        match self.undo(write).expect("no failure") {
            Ok(()) => self.latest_write(),
            Err(refusal) => panic!("the undo was refused: {}", refusal.message),
        }
    }

    /// Why the undo of the write is refused.
    fn refused(&self, write: WriteId) -> UndoProfitabilityWriteOutcome {
        self.undo(write)
            .expect("no failure")
            .expect_err("the undo is refused")
            .outcome
    }

    /// Undoes the deletion of an object by the person at the station.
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

    /// Runs a write of the assistant whose work records the changes given and keeps nothing else,
    /// as a write the stores do not hold would: what a write of another context, or a write whose
    /// values the stores hold already, leaves in the journal.
    fn journaled(&self, changes: Vec<ObjectChange>) -> WriteId {
        let work = async |_: &mut InMemoryVenueSettings, entries: &mut Entries| {
            for change in changes.clone() {
                entries.record(change);
            }
            Ok::<_, InMemoryFailure>(Outcome::Commit(()))
        };
        at_once(self.unit.run(&assistant(), work)).expect("the write");
        self.latest_write()
    }

    // The writes of the assistant, each giving its write.

    fn set_rate(&self, date: &str, cents: i32) -> WriteId {
        let ports = WorkSettingWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = SetTargetHourlyRateRequest {
            date: day(date),
            amount: Amount::of_cents(cents),
            actor: assistant(),
        };
        accepted(at_once(set_target_hourly_rate(ports, request)));
        self.latest_write()
    }

    fn correct_rate(&self, id: TargetHourlyRateId, cents: i32) -> WriteId {
        let ports = WorkSettingPorts { writes: &self.unit };
        let request = CorrectTargetHourlyRateRequest {
            id,
            amount: Amount::of_cents(cents),
            actor: assistant(),
        };
        accepted(at_once(correct_target_hourly_rate(ports, request)));
        self.latest_write()
    }

    fn remove_rate(&self, id: TargetHourlyRateId) -> WriteId {
        let ports = WorkSettingPorts { writes: &self.unit };
        let request = RemoveTargetHourlyRateRequest {
            id,
            actor: assistant(),
        };
        accepted(at_once(remove_target_hourly_rate(ports, request)));
        self.latest_write()
    }

    fn correct_hours(&self, id: ProductionHoursId, hours: i64, weeks: u32) -> WriteId {
        let ports = WorkSettingPorts { writes: &self.unit };
        let request = CorrectProductionHoursRequest {
            id,
            hours_per_week: Ratio::from(hours),
            weeks_per_year: weeks,
            actor: assistant(),
        };
        accepted(at_once(correct_production_hours(ports, request)));
        self.latest_write()
    }

    fn remove_kwh_price(&self, id: KwhPriceId) -> WriteId {
        let ports = WorkSettingPorts { writes: &self.unit };
        let request = RemoveKwhPriceRequest {
            id,
            actor: assistant(),
        };
        accepted(at_once(remove_kwh_price(ports, request)));
        self.latest_write()
    }

    fn price_on(&self, channel: ChannelId, product: Product, cents: i32) -> WriteId {
        let ports = SalePorts { writes: &self.unit };
        let request = ChangeSellingPriceRequest {
            channel_id: channel,
            product,
            price: Amount::of_cents(cents),
            actor: assistant(),
        };
        accepted(at_once(change_selling_price(ports, request)));
        self.latest_write()
    }

    fn sell(&self, channel: ChannelId, product: Product, cents: i32) -> WriteId {
        let ports = SellProductPorts {
            writes: &self.unit,
            products: &self.products,
            ids: self.ids.as_ref(),
        };
        let request = SellProductRequest {
            channel_id: channel,
            product,
            price: Amount::of_cents(cents),
            actor: assistant(),
        };
        accepted(at_once(sell_product(ports, request)));
        self.latest_write()
    }

    fn pack(&self, channel: ChannelId, product: Product, article: ArticleId) -> WriteId {
        let ports = AddPackagingPorts {
            writes: &self.unit,
            articles: &self.products,
            ids: self.ids.as_ref(),
        };
        let request = AddPackagingRequest {
            channel_id: channel,
            product,
            article_id: article,
            quantity_per_piece: Ratio::from(1),
            actor: assistant(),
        };
        accepted(at_once(add_packaging(ports, request)));
        self.latest_write()
    }

    fn unpack(&self, channel: ChannelId, product: Product, article: ArticleId) -> WriteId {
        let ports = SalePorts { writes: &self.unit };
        let request = RemovePackagingRequest {
            channel_id: channel,
            product,
            article_id: article,
            actor: assistant(),
        };
        accepted(at_once(remove_packaging(ports, request)));
        self.latest_write()
    }

    fn choose(&self, channel: ChannelId, product: Product, article: Option<ArticleId>) -> WriteId {
        let ports = AddPackagingPorts {
            writes: &self.unit,
            articles: &self.products,
            ids: self.ids.as_ref(),
        };
        let request = ChoosePackagingRequest {
            channel_id: channel,
            product,
            article_id: article,
            actor: assistant(),
        };
        accepted(at_once(choose_packaging(ports, request)));
        self.latest_write()
    }

    fn create_charge(&self, name: &str) -> (FixedChargeId, WriteId) {
        let ports = FixedChargeWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateFixedChargeRequest {
            name: name.to_string(),
            first_amount: TypedFixedChargeAmount {
                date: day("2026-11-01"),
                amount: Amount::of_cents(4_000),
                period: ChargePeriod::Month,
            },
            actor: assistant(),
        };
        let charge = accepted(at_once(create_fixed_charge(ports, request)));
        (charge.id(), self.latest_write())
    }

    fn add_amount(&self, charge: FixedChargeId, date: &str, cents: i32) -> WriteId {
        let ports = FixedChargeWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = AddFixedChargeAmountRequest {
            charge_id: charge,
            amount: TypedFixedChargeAmount {
                date: day(date),
                amount: Amount::of_cents(cents),
                period: ChargePeriod::Month,
            },
            actor: assistant(),
        };
        accepted(at_once(add_fixed_charge_amount(ports, request)));
        self.latest_write()
    }

    fn remove_amount(&self, charge: FixedChargeId, amount: FixedChargeAmountId) -> WriteId {
        let ports = FixedChargePorts { writes: &self.unit };
        let request = RemoveFixedChargeAmountRequest {
            charge_id: charge,
            amount_id: amount,
            actor: assistant(),
        };
        accepted(at_once(remove_fixed_charge_amount(ports, request)));
        self.latest_write()
    }

    fn create_channel(&self, name: &str) -> (ChannelId, WriteId) {
        let ports = ChannelWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateChannelRequest {
            name: name.to_string(),
            actor: assistant(),
        };
        let channel = accepted(at_once(create_channel(ports, request)));
        (channel.id(), self.latest_write())
    }

    fn change_channel(&self, id: ChannelId, change: ChannelChange) -> WriteId {
        let ports = ChannelPorts { writes: &self.unit };
        let request = ChangeChannelRequest {
            id,
            change,
            actor: assistant(),
        };
        accepted(at_once(change_channel(ports, request)));
        self.latest_write()
    }

    fn create_appliance(&self, name: &str) -> (ApplianceId, WriteId) {
        let ports = ApplianceWithIdsPorts {
            writes: &self.unit,
            ids: self.ids.as_ref(),
        };
        let request = CreateApplianceRequest {
            name: name.to_string(),
            power: Ratio::from(2),
            utilisation: None,
            actor: assistant(),
        };
        let appliance = accepted(at_once(create_appliance(ports, request)));
        (appliance.id(), self.latest_write())
    }

    // What the venue keeps, read outside any unit.

    fn rates(&self) -> Vec<Dated<TargetHourlyRate>> {
        let history = at_once(self.unit.target_hourly_rate_history()).expect("the rates");
        history.values().to_vec()
    }

    fn hours(&self) -> Vec<Dated<ProductionHours>> {
        let history = at_once(self.unit.production_hours_history()).expect("the hours");
        history.values().to_vec()
    }

    fn kwh_prices(&self) -> Vec<Dated<KwhPrice>> {
        let history = at_once(self.unit.kwh_price_history()).expect("the prices");
        history.values().to_vec()
    }

    fn charges(&self) -> Vec<FixedCharge> {
        at_once(self.unit.list_fixed_charges()).expect("the charges")
    }

    fn charge(&self, id: FixedChargeId) -> Option<FixedCharge> {
        self.charges().into_iter().find(|charge| charge.id() == id)
    }

    fn channel_names(&self) -> Vec<String> {
        let channels = at_once(self.unit.list_channels()).expect("the channels");
        channels
            .iter()
            .map(|channel| channel.name().value().to_string())
            .collect()
    }

    fn sale_of(&self, channel: ChannelId, product: Product) -> Option<Sale> {
        let sales = at_once(self.unit.sales_on_channel(channel)).expect("the sales");
        sales.into_iter().find(|sale| sale.product() == product)
    }

    fn the_sale(&self, channel: ChannelId, product: Product) -> Sale {
        self.sale_of(channel, product).expect("the sale")
    }

    /// The full cost of the tart today with labour, per piece, as a screen shows it.
    fn tart_full_cost(&self) -> String {
        let today = FixedStationTime::at(time(NOW), 1);
        let ports = self.costs.full_cost_ports(&self.unit, &today);
        let cost = match at_once(read_full_cost(ports, tart_recipe())) {
            Ok(read) => read.unwrap_or_else(|refusal| panic!("{}", refusal.message)),
            Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
            Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
        };
        shown(cost.total(CountedParts::ALL).per_unit.amount())
    }

    /// The margin of the tart with labour on a channel, and its rate, as a screen shows them.
    fn tart_margin_on(&self, channel: ChannelId) -> (String, String) {
        let today = FixedStationTime::at(time(NOW), 1);
        let ports = self.costs.margin_ports(&self.unit, &self.products, &today);
        let margins: Vec<Margin> = match at_once(read_margins_of_product(ports, tart())) {
            Ok(read) => read.unwrap_or_else(|refusal| panic!("{}", refusal.message)),
            Err(CostReadFailure::Reading(error)) => panic!("the read: {error}"),
            Err(CostReadFailure::Fault(fault)) => panic!("{fault}"),
        };
        let margin = margins
            .iter()
            .find(|margin| margin.channel_id() == channel)
            .expect("the tart on the channel");
        let total = margin.total(CountedParts::ALL).expect("a VAT rate");
        (shown(&total.margin), shown_percent(&total.rate))
    }
}

/// What a use case accepted, or a panic naming its refusal.
#[track_caller]
fn accepted<T, O>(written: Result<Result<T, Refusal<O>>, WriteFailure<InMemoryFailure>>) -> T {
    match written.expect("no failure") {
        Ok(value) => value,
        Err(refusal) => panic!("refused: {}", refusal.message),
    }
}

fn tart_recipe() -> RecipeId {
    RecipeId::from(recipe_id::TARTELETTE)
}

fn tart() -> Product {
    Product::Recipe(tart_recipe())
}

fn commande() -> ChannelId {
    ChannelId::from(channel_id::COMMANDE)
}

fn boite() -> ArticleId {
    ArticleId::from(article_id::BOITE_A_TARTELETTE)
}

fn the_kwh_price() -> KwhPriceId {
    KwhPriceId::from(kwh_price_id(1))
}

/// The rate of 1 November, 20,00 €.
fn the_rate_of_november() -> TargetHourlyRateId {
    TargetHourlyRateId::from(target_hourly_rate_id(2))
}

/// Each dated value by its identifier, its date and its value, in the order of the history.
fn dated<V: comptoir_profitability::WorkSettingValue>(
    values: &[Dated<V>],
) -> Vec<(String, CalendarDay, V)> {
    values
        .iter()
        .map(|value| (value.id().to_string(), *value.date(), value.value().clone()))
        .collect()
}

fn changed_since(outcome: UndoProfitabilityWriteOutcome) -> LaterChange {
    match outcome {
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::ChangedSince(later)) => later,
        other => panic!("not changed since: {other:?}"),
    }
}

/// AC1: a target hourly rate of 21,00 € set from today, undone: the tart's full cost reads
/// 3,74 € a piece again, the history as the example data has it.
#[test]
fn ac1_a_target_hourly_rate_set_from_today_undone_gives_the_tart_its_full_cost_again() {
    let given = Given::new();
    let before = dated(&given.rates());
    let write = given.set_rate("2026-11-30", 2_100);
    assert_ne!(given.tart_full_cost(), "3,74 €");

    let undo = given.undone(write);

    assert_eq!(given.tart_full_cost(), "3,74 €");
    assert_eq!(dated(&given.rates()), before);
    let entries = given.entries_of(undo);
    assert_eq!(entries.len(), 1);
    let entry = &entries[0].entry;
    assert_eq!(
        (entry.object_kind(), entry.action(), entry.undoes()),
        ("target-hourly-rate", ChangeAction::Deleted, Some(write))
    );
    assert_eq!(entry.actor(), &Actor::Person);
}

/// AC2: the tart's price on Commande set to 6,60 €, undone: its price there reads 5,50 € as the
/// example data sets it, and its margin "1,19 €" and "22,8 %".
#[test]
fn ac2_a_price_changed_on_commande_undone_reads_the_price_and_the_margin_of_the_example_data() {
    let given = Given::new();
    let write = given.price_on(commande(), tart(), 660);
    assert_ne!(given.tart_margin_on(commande()).0, "1,19 €");

    given.undone(write);

    assert_eq!(
        given.the_sale(commande(), tart()).price(),
        &Amount::of_cents(550)
    );
    assert_eq!(
        given.tart_margin_on(commande()),
        ("1,19 €".to_string(), "22,8".to_string())
    );
}

/// AC3: the price of the kWh of the example data removed, the removal undone from Activité: it is
/// back with its identifier on its date, and the tart's full cost reads 3,74 € a piece.
#[test]
fn ac3_the_price_of_the_kwh_removed_comes_back_with_its_identifier_by_the_undo_of_its_write() {
    let given = Given::new();
    let before = dated(&given.kwh_prices());
    let write = given.remove_kwh_price(the_kwh_price());
    assert!(given.kwh_prices().is_empty());

    given.undone(write);

    assert_eq!(dated(&given.kwh_prices()), before);
    assert_eq!(before[0].0, the_kwh_price().to_string());
    assert_eq!(given.tart_full_cost(), "3,74 €");
}

/// AC3, from its banner: the removal undone as a deletion brings it back the same way.
#[test]
fn ac3_the_price_of_the_kwh_removed_comes_back_with_its_identifier_by_the_undo_of_its_deletion() {
    let given = Given::new();
    let before = dated(&given.kwh_prices());
    given.remove_kwh_price(the_kwh_price());

    given
        .undo_the_deletion(DeletedProfitabilityObject::KwhPrice(the_kwh_price()))
        .expect("the removal undone");

    assert_eq!(dated(&given.kwh_prices()), before);
    assert_eq!(given.tart_full_cost(), "3,74 €");
}

/// AC4: the box removed from the tart on Commande, then a box added again: the undo of the removal
/// is refused as `place_taken`, by its write and by its deletion, and nothing is written.
#[test]
fn ac4_a_packaging_removed_then_its_article_added_again_refuses_its_undo_as_place_taken() {
    let given = Given::new();
    let removed = given.the_sale(commande(), tart()).packaging()[0].id;
    let removal = given.unpack(commande(), tart(), boite());
    given.at(LATER);
    given.pack(commande(), tart(), boite());
    let sale = given.the_sale(commande(), tart());
    let journal = given.recorded().len();

    assert_eq!(
        given.refused(removal),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::PlaceTaken)
    );
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::Packaging(removed)),
        Err(UndoOutcome::PlaceTaken)
    );

    assert_eq!(given.recorded().len(), journal);
    assert_eq!(given.the_sale(commande(), tart()), sale);
}

/// The removal of a packaging, its article free since, comes back under its identifier.
#[test]
fn a_packaging_removed_comes_back_with_its_identifier() {
    let given = Given::new();
    let sale = given.the_sale(commande(), tart());
    let removal = given.unpack(commande(), tart(), boite());

    given.undone(removal);

    assert_eq!(given.the_sale(commande(), tart()), sale);
}

/// The rule of a later write: a rate set then corrected is refused, naming the correction; the
/// correction undone, it no longer counts, and the rate set undoes.
#[test]
fn a_later_correction_refuses_the_undo_until_it_is_undone_itself() {
    let given = Given::new();
    let before = dated(&given.rates());
    let set = given.set_rate("2026-11-30", 2_100);
    let id = given.rates()[0].id();
    given.at(LATER);
    let correction = given.correct_rate(id, 2_200);

    let later = changed_since(given.refused(set));
    assert_eq!(later.write, correction);
    assert_eq!(later.object_id, id.to_string());

    given.at(LATEST);
    given.undone(correction);
    given.undone(set);

    assert_eq!(dated(&given.rates()), before);
}

/// A dated value corrected is corrected back on its own date, under its identifier, the other
/// field kept: the production hours of the opening.
#[test]
fn production_hours_corrected_are_corrected_back_on_their_own_date() {
    let given = Given::new();
    let before = dated(&given.hours());
    let id = ProductionHoursId::from(production_hours_id(1));
    let write = given.correct_hours(id, 35, 46);

    given.undone(write);

    assert_eq!(dated(&given.hours()), before);
}

/// A dated value removed comes back on its date with its identifier, refused as `place_taken`
/// when a value of that date is set since, its date never moved.
#[test]
fn a_rate_removed_comes_back_on_its_date_unless_that_date_has_a_rate_since() {
    let given = Given::new();
    let before = dated(&given.rates());
    let removal = given.remove_rate(the_rate_of_november());
    given.at(LATER);
    let set = given.set_rate("2026-11-01", 1_900);

    assert_eq!(
        given.refused(removal),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::PlaceTaken)
    );
    assert_eq!(
        given.undo_the_deletion(DeletedProfitabilityObject::TargetHourlyRate(
            the_rate_of_november()
        )),
        Err(UndoOutcome::PlaceTaken)
    );

    given.at(LATEST);
    given.undone(set);
    given.undone(removal);
    assert_eq!(dated(&given.rates()), before);
}

/// A charge created with its first amount undoes whole, its deletion the lead of the undo; an
/// amount added since to it refuses the undo, naming that write, and keeps both.
#[test]
fn a_charge_created_undoes_whole_unless_an_amount_was_added_to_it_since() {
    let given = Given::new();
    let (charge, created) = given.create_charge("Ménage");
    given.at(LATER);
    let added = given.add_amount(charge, "2026-12-01", 4_500);

    let later = changed_since(given.refused(created));
    assert_eq!(later.write, added);
    assert_eq!(given.charge(charge).expect("kept").amounts().len(), 2);

    given.at(LATEST);
    given.undone(added);
    let undo = given.undone(created);

    assert_eq!(given.charge(charge), None);
    let entries = given.entries_of(undo);
    assert_eq!(entries.len(), 2);
    let lead = entries
        .iter()
        .find(|recorded| recorded.entry.id() == undo.uuid())
        .expect("the lead");
    assert_eq!(
        (lead.entry.object_kind(), lead.entry.action()),
        ("fixed-charge", ChangeAction::Deleted)
    );
}

/// The undo of an amount added is refused when its charge would be left without an amount: the
/// rule of the charge, not a raw removal.
#[test]
fn an_amount_added_whose_charge_would_be_left_without_one_is_refused_by_the_rule_of_the_charge() {
    let given = Given::new();
    let loyer = FixedChargeId::from(fixed_charge_id::LOYER);
    let first = given.charge(loyer).expect("the rent").amounts().to_vec();
    let added = given.add_amount(loyer, "2026-12-01", 130_000);
    given.at(LATER);
    for amount in &first {
        given.remove_amount(loyer, amount.id());
    }

    assert_eq!(
        given.refused(added),
        UndoProfitabilityWriteOutcome::FixedChargeNotWritten(FixedChargeOutcome::WithoutAmount)
    );
    assert_eq!(given.charge(loyer).expect("the rent").amounts().len(), 1);
}

/// An amount removed comes back with its identifier on its date.
#[test]
fn an_amount_removed_comes_back_with_its_identifier_on_its_date() {
    let given = Given::new();
    let banque = FixedChargeId::from(fixed_charge_id::BANQUE);
    let before = given.charge(banque).expect("the bank");
    let amount = FixedChargeAmountId::from(fixed_charge_amount_id(8));
    assert!(before.amounts().iter().any(|kept| kept.id() == amount));
    let removal = given.remove_amount(banque, amount);

    given.undone(removal);

    assert_eq!(given.charge(banque), Some(before));
}

/// A channel created undoes while nothing is sold on it; a product sold on it since refuses the
/// undo, naming that write, and keeps the channel and its sale. The undo of that undo brings it
/// back under its identifier at its place, a channel created after it staying after it, unless
/// another channel has its name since (`name_taken`).
#[test]
fn a_channel_created_undoes_unless_a_product_was_sold_on_it_since() {
    let given = Given::new();
    let names = given.channel_names();
    let (channel, created) = given.create_channel("Traiteur");
    given.at(LATER);
    let sold = given.sell(channel, tart(), 700);

    let later = changed_since(given.refused(created));
    assert_eq!(later.write, sold);
    assert!(given.sale_of(channel, tart()).is_some());

    given.at(LATEST);
    given.undone(sold);
    given.create_channel("Livraison");
    let undo = given.undone(created);
    let without: Vec<String> = names
        .iter()
        .cloned()
        .chain(["Livraison".to_string()])
        .collect();
    assert_eq!(given.channel_names(), without);

    let (_, same_name) = given.create_channel("TRAITEUR");
    assert_eq!(
        given.refused(undo),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::NameTaken)
    );
    given.undone(same_name);
    given.undone(undo);
    let with: Vec<String> = names
        .iter()
        .cloned()
        .chain(["Traiteur".to_string(), "Livraison".to_string()])
        .collect();
    assert_eq!(given.channel_names(), with);
    let channels = at_once(given.unit.list_channels()).expect("the channels");
    assert!(channels.iter().any(|kept| kept.id() == channel));
}

/// A channel changed takes its settings back as they were, a setting not typed before emptied,
/// and its name back unless another channel has it since (`name_taken`), nothing written then.
#[test]
fn a_channel_changed_takes_its_settings_back_and_its_name_unless_taken() {
    let given = Given::new();
    let names = given.channel_names();
    let change = ChannelChange {
        name: Some("Commande en ligne".to_string()),
        flat_amount_per_piece: Some(Some(Amount::of_cents(20))),
        ..ChannelChange::default()
    };
    let changed = given.change_channel(commande(), change);
    given.at(LATER);
    let (_, created) = given.create_channel("Commande");
    let journal = given.recorded().len();

    assert_eq!(
        given.refused(changed),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::NameTaken)
    );
    assert_eq!(given.recorded().len(), journal);

    given.at(LATEST);
    given.undone(created);
    given.undone(changed);
    assert_eq!(given.channel_names(), names);
    let channels = at_once(given.unit.list_channels()).expect("the channels");
    let commande = channels
        .iter()
        .find(|channel| channel.id() == commande())
        .expect("Commande");
    assert_eq!(commande.flat_amount_per_piece(), None);
}

/// A sale made undoes, taking the product off the channel; a packaging added since to it refuses
/// the undo, naming that write.
#[test]
fn a_sale_made_undoes_unless_a_packaging_was_added_to_it_since() {
    let given = Given::new();
    let evenement = ChannelId::from(channel_id::EVENEMENT);
    let sold = given.sell(evenement, tart(), 750);
    given.at(LATER);
    let packed = given.pack(evenement, tart(), boite());

    let later = changed_since(given.refused(sold));
    assert_eq!(later.write, packed);

    given.at(LATEST);
    given.undone(packed);
    let undo = given.undone(sold);
    assert_eq!(given.sale_of(evenement, tart()), None);

    // The undo of the undo brings the sale back, as the undo of a deletion does.
    given.undone(undo);
    assert_eq!(
        given.the_sale(evenement, tart()).price(),
        &Amount::of_cents(750)
    );
}

/// A packaging chosen in the pop-up of a row, which removed the others, undoes: the article chosen
/// removed and the others back under their identifiers.
#[test]
fn a_packaging_chosen_undoes_the_article_chosen_and_brings_the_others_back() {
    let given = Given::new();
    let sale = given.the_sale(commande(), tart());
    let sachet = ArticleId::from(article_id::SACHET_KRAFT);
    let chosen = given.choose(commande(), tart(), Some(sachet));
    assert_eq!(given.the_sale(commande(), tart()).packaging().len(), 1);

    given.undone(chosen);

    assert_eq!(given.the_sale(commande(), tart()), sale);
}

/// A packaging chosen over two, which removed both: the undo of one removal from its banner undoes
/// the whole write, both back and the one chosen removed, journaled as the undo of that write, so
/// that it never reads undone in part; the undo of that undo chooses it again.
#[test]
fn the_undo_of_one_removal_of_a_packaging_chosen_undoes_the_whole_write() {
    let given = Given::new();
    let sachet = ArticleId::from(article_id::SACHET_KRAFT);
    let gobelet = ArticleId::from(article_id::GOBELET);
    given.pack(commande(), tart(), sachet);
    let packed_in_two = given.the_sale(commande(), tart());
    assert_eq!(packed_in_two.packaging().len(), 2);
    let the_box = packed_in_two.packaging()[0].id;
    given.at(LATER);
    let chosen = given.choose(commande(), tart(), Some(gobelet));
    let chosen_alone = given.the_sale(commande(), tart());

    given
        .undo_the_deletion(DeletedProfitabilityObject::Packaging(the_box))
        .expect("the write undone");

    assert_eq!(given.the_sale(commande(), tart()), packed_in_two);
    let undo = given.latest_write();
    assert!(
        given
            .entries_of(undo)
            .iter()
            .all(|recorded| recorded.entry.undoes() == Some(chosen))
    );
    assert_eq!(given.entries_of(undo).len(), 3);
    assert_eq!(
        given.refused(chosen),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::NothingToUndo)
    );

    given.at(LATEST);
    given.undone(undo);
    let again = given.the_sale(commande(), tart());
    assert_eq!(again.packaging().len(), 1);
    assert_eq!(again.packaging()[0].article_id, gobelet);
    assert_eq!(again, chosen_alone);
}

/// An appliance created undoes; a step of a recipe that uses it since, written by Recipes, refuses
/// the undo, naming that write.
#[test]
fn an_appliance_created_undoes_unless_a_step_uses_it_since() {
    let given = Given::new();
    let (appliance, created) = given.create_appliance("Déshydrateur");
    given.at(LATER);
    let linked = given.journaled(vec![ObjectChange {
        object_kind: "recipe-step".to_string(),
        object_id: uuid::Uuid::from_u128(0x5e).to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "applianceId",
            json!(null),
            json!(appliance.to_string()),
        )],
    }]);

    let later = changed_since(given.refused(created));
    assert_eq!(later.write, linked);

    let (other, created_too) = given.create_appliance("Sorbetière");
    let undo = given.undone(created_too);
    let appliances = at_once(given.unit.list_appliances()).expect("the appliances");
    assert!(appliances.iter().all(|kept| kept.id() != other));
    assert!(appliances.iter().any(|kept| kept.id() == appliance));
    assert!(
        appliances
            .iter()
            .any(|kept| kept.id() == ApplianceId::from(appliance_id::FOUR_VENTILE))
    );

    // The undo of that undo brings it back under its identifier, unless its name is taken since.
    let (_, same_name) = given.create_appliance("SORBETIERE");
    assert_eq!(
        given.refused(undo),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::NameTaken)
    );
    given.undone(same_name);
    given.undone(undo);
    let appliances = at_once(given.unit.list_appliances()).expect("the appliances");
    let back = appliances
        .iter()
        .find(|kept| kept.id() == other)
        .expect("the appliance back");
    assert_eq!(back.name().value(), "Sorbetière");
    assert_eq!(back.power(), &Ratio::from(2));
}

/// An undo whose write is gone or as it was already writes nothing and says so, never that it
/// undid: a correction the stores hold the value before of.
#[test]
fn an_undo_that_would_write_nothing_is_refused_as_nothing_to_undo() {
    let given = Given::new();
    let write = given.journaled(vec![ObjectChange {
        object_kind: "target-hourly-rate".to_string(),
        object_id: the_rate_of_november().to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "amount",
            json!({ "numerator": "20", "denominator": "1" }),
            json!({ "numerator": "21", "denominator": "1" }),
        )],
    }]);
    let journal = given.recorded().len();

    assert_eq!(
        given.refused(write),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::NothingToUndo)
    );
    assert_eq!(given.recorded().len(), journal);
}

/// A write that holds an object of another context is undone across the contexts.
#[test]
fn a_write_holding_an_object_of_another_context_is_refused_across_contexts() {
    let given = Given::new();
    let write = given.journaled(vec![
        ObjectChange {
            object_kind: "appliance".to_string(),
            object_id: uuid::Uuid::from_u128(0xa1).to_string(),
            action: ChangeAction::Created,
            fields: vec![FieldChange::created("name", json!("Exemple"))],
        },
        ObjectChange {
            object_kind: "recipe-step".to_string(),
            object_id: uuid::Uuid::from_u128(0x5e).to_string(),
            action: ChangeAction::Changed,
            fields: vec![FieldChange::changed(
                "applianceId",
                json!(null),
                json!(uuid::Uuid::from_u128(0xa1).to_string()),
            )],
        },
    ]);

    assert_eq!(
        given.refused(write),
        UndoProfitabilityWriteOutcome::Undo(UndoOutcome::AcrossContexts)
    );
}

/// The first name given to the venue does not undo: a venue keeps a name once given.
#[test]
fn the_first_name_of_the_venue_does_not_undo() {
    let given = Given::new();
    let venue = a_venue().build();
    let write = given.journaled(vec![ObjectChange {
        object_kind: "venue".to_string(),
        object_id: venue.id().to_string(),
        action: ChangeAction::Changed,
        fields: vec![FieldChange::changed(
            "name",
            json!(null),
            json!("Salon exemple"),
        )],
    }]);

    assert!(matches!(
        given.refused(write),
        UndoProfitabilityWriteOutcome::VenueNotChanged(_)
    ));
}
