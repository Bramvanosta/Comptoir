//! The sales of the forecast through their use cases (CPT-27.2 AC1, AC3 and AC4): listed, a market
//! switched, the unit of a sale read, last year's spread taken, refused, deleted and undone, on the
//! store in memory holding the forecast of the example data and its sales, the products of the set
//! in memory. Every figure is an example of a fictional tea room.

mod support;

use std::sync::Arc;

use comptoir_example_data::rounded;
use comptoir_forecast::testing::{InMemoryForecast, a_forecast};
use comptoir_forecast::testing::{InMemoryProducts, InMemoryVenue};
use comptoir_forecast::{
    AddSalePorts, AddSaleRequest, AssumptionSource, BasketLine, ChangeSalePorts, ChangeSaleRequest,
    MarketForecast, MarketPieces, Sale, SaleChange, SaleChanging, SaleId, SaleOutcome, SaleRequest,
    SaleUnit, SaleUnitPorts, SaleWay, SaleWritePorts, SwitchMarketPorts, SwitchMarketRequest,
    UndoForecastWriteOutcome, UndoForecastWritePorts, UndoForecastWriteRequest, WayKind, add_sale,
    change_sale, delete_sale, list_sales, read_sale_unit, switch_market, take_last_year_spread,
    undo_forecast_write,
};
use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{FixedClock, IdsInOrder, InMemoryWriteUnit, at_once};
use comptoir_journal::{Actor, ChangeRecorder, UndoOutcome, WriteId};
use comptoir_kernel::{Amount, Ratio, Refusal};
use support::{
    brunch, channel, gouters, marche, months, product, salon, the_forecast_id,
    the_products_of_the_set, the_sales_of_the_set,
};
use uuid::Uuid;

const NOW: &str = "2026-12-21T09:00:00Z";

type TheForecast = InMemoryWriteUnit<InMemoryForecast>;

/// The store holding the forecast and the sales of the set, the unit whose journal it reads, and
/// the products of the set.
struct Given {
    unit: TheForecast,
    products: InMemoryProducts,
    venue: InMemoryVenue,
}

impl Given {
    fn the_set() -> Self {
        let recorder = ChangeRecorder::new(
            Arc::new(FixedClock::at(time(NOW))),
            Arc::new(IdsInOrder::default()),
            example_station(),
        );
        let forecast = a_forecast().with_id(the_forecast_id()).build();
        let store = InMemoryForecast::holding(forecast).with_sales(the_sales_of_the_set());
        Self {
            unit: store.unit(recorder),
            products: the_products_of_the_set(),
            venue: InMemoryVenue::default(),
        }
    }

    fn sales(&self) -> Vec<Sale> {
        at_once(list_sales(&self.unit)).unwrap_or_else(|e| panic!("the sales: {e}"))
    }

    fn sale(&self, id: SaleId) -> Sale {
        self.sales()
            .into_iter()
            .find(|sale| sale.id() == id)
            .unwrap_or_else(|| panic!("the forecast has the sale {id}"))
    }

    fn unit_of(&self, id: SaleId) -> SaleUnit {
        let ports = SaleUnitPorts {
            sales: &self.unit,
            products: &self.products,
            venue: &self.venue,
        };
        at_once(read_sale_unit(ports, id))
            .unwrap_or_else(|e| panic!("the unit: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn add(&self, request: AddSaleRequest) -> Result<Sale, Refusal<SaleOutcome>> {
        let ports = AddSalePorts {
            writes: &self.unit,
            products: &self.products,
        };
        at_once(add_sale(ports, request)).unwrap_or_else(|e| panic!("the addition: {e}"))
    }

    fn change(&self, id: SaleId, change: SaleChange) -> Result<SaleChanging, Refusal<SaleOutcome>> {
        let ports = ChangeSalePorts {
            writes: &self.unit,
            sales: &self.unit,
            products: &self.products,
        };
        let request = ChangeSaleRequest {
            id,
            change,
            actor: Actor::Person,
        };
        at_once(change_sale(ports, request)).unwrap_or_else(|e| panic!("the change: {e}"))
    }

    fn switch(&self, id: SaleId, to: MarketForecast) -> SaleChanging {
        let ports = SwitchMarketPorts {
            writes: &self.unit,
            sales: &self.unit,
            products: &self.products,
            venue: &self.venue,
        };
        let request = SwitchMarketRequest {
            id,
            to,
            actor: Actor::Person,
        };
        at_once(switch_market(ports, request))
            .unwrap_or_else(|e| panic!("the switch: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn take_last_year_spread(&self, id: SaleId) -> Result<SaleChanging, Refusal<SaleOutcome>> {
        let ports = SaleWritePorts { writes: &self.unit };
        let request = SaleRequest {
            id,
            actor: Actor::Person,
        };
        at_once(take_last_year_spread(ports, request)).unwrap_or_else(|e| panic!("the spread: {e}"))
    }

    fn delete(&self, id: SaleId) -> Sale {
        let ports = SaleWritePorts { writes: &self.unit };
        let request = SaleRequest {
            id,
            actor: Actor::Person,
        };
        at_once(delete_sale(ports, request))
            .unwrap_or_else(|e| panic!("the deletion: {e}"))
            .unwrap_or_else(|refusal| panic!("{}", refusal.message))
    }

    fn undo(&self, write: WriteId) -> Result<(), Refusal<UndoForecastWriteOutcome>> {
        let ports = UndoForecastWritePorts { writes: &self.unit };
        let request = UndoForecastWriteRequest {
            write,
            actor: Actor::Person,
        };
        at_once(undo_forecast_write(ports, request)).unwrap_or_else(|e| panic!("the undo: {e}"))
    }

    fn latest_write(&self) -> WriteId {
        let recorded = self.unit.recorded();
        let latest = recorded.last().expect("an entry");
        latest.entry.write().expect("the write of the latest entry")
    }

    fn entries(&self) -> usize {
        self.unit.recorded().len()
    }
}

fn euros(value: i64) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

fn new_id(count: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e00 + count)
}

/// A sale added to the set by a person: "Ateliers exemple", visitors on Salon de thé with a basket
/// of one tea.
fn a_sale_to_add() -> AddSaleRequest {
    AddSaleRequest {
        id: new_id(1).into(),
        name: "Ateliers exemple".to_string(),
        channel_id: channel("Salon de thé"),
        way: SaleWay::VisitorsAndBasket {
            visitors_in_winter: Ratio::from(4),
            visitors_in_summer: Ratio::from(6),
            basket: vec![BasketLine {
                id: new_id(2).into(),
                product: product("Thé vert sencha"),
                quantity: Ratio::one(),
            }],
        },
        source: AssumptionSource::ToEstimate,
        note: None,
        last_year: None,
        actor: Actor::Person,
    }
}

// AC1: the sales listed.

/// AC1: the sales of the set come in the order they were added, each with its way, its channel,
/// its source and its note.
#[test]
fn lists_the_sales_of_the_set_in_the_order_they_were_added() {
    let given = Given::the_set();

    let listed: Vec<_> = given
        .sales()
        .iter()
        .map(|sale| {
            (
                sale.name().value().to_string(),
                sale.way().kind(),
                sale.channel_id(),
                sale.source(),
                sale.note().map(|note| note.value().to_string()),
            )
        })
        .collect();

    let (salon_de_the, au_marche) = (channel("Salon de thé"), channel("Marché"));
    assert_eq!(
        listed,
        [
            (
                "Salon de thé".to_string(),
                WayKind::VisitorsAndBasket,
                salon_de_the,
                AssumptionSource::Survey,
                Some("Hypothèse prudente, d'après un sondage exemple auprès de 80 passants du quartier. L'été compte la terrasse ; à revoir après trois mois d'ouverture".to_string()),
            ),
            (
                "Marché du samedi".to_string(),
                WayKind::ByMarket,
                au_marche,
                AssumptionSource::Estimated,
                Some("D'après deux marchés d'essai".to_string()),
            ),
            (
                "Brunch du dimanche".to_string(),
                WayKind::Gathering,
                salon_de_the,
                AssumptionSource::Estimated,
                None,
            ),
            (
                "Goûters d'entreprise".to_string(),
                WayKind::AmountOverTheYear,
                salon_de_the,
                AssumptionSource::Measured,
                Some("Comme l'an passé, à confirmer".to_string()),
            ),
        ]
    );
}

/// AC1: a sale added comes after those of the set, journaled as the lead of its write.
#[test]
fn adds_a_sale_after_the_others() {
    let given = Given::the_set();

    let added = given
        .add(a_sale_to_add())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let names: Vec<String> = given
        .sales()
        .iter()
        .map(|sale| sale.name().value().to_string())
        .collect();
    assert_eq!(names.last().map(String::as_str), Some("Ateliers exemple"));
    assert_eq!(added.forecast_id(), the_forecast_id());
    assert_eq!(given.entries(), 1);
}

// AC3: a market switched, the unit of a gathering and of an amount, last year's spread.

/// AC3: the market switched to one amount keeps 349,00 € and the cost rate of its pieces, 24,8 %,
/// to the whole percent as its field shows it, 25 % (CPT-27.27); switched back, its pieces are as
/// they were.
#[test]
fn switches_the_market_to_one_amount_and_back_to_its_pieces() {
    let given = Given::the_set();
    let before = given.sale(marche());
    let of_the_pieces = given.unit_of(marche()).cost_rate;

    let to_one_amount = given.switch(marche(), MarketForecast::OneAmount);
    let unit = given.unit_of(marche());

    assert_eq!(unit.value.euros(), &Ratio::from(349));
    assert_eq!(of_the_pieces, Some(Ratio::of(864_402, 34_900)));
    let rate = unit.cost_rate.clone().unwrap_or_else(Ratio::zero);
    assert_eq!(rate, Ratio::from(25));
    let SaleWay::ByMarket {
        one_amount: Some(one),
        ..
    } = given.sale(marche()).way().clone()
    else {
        panic!("the market is one amount");
    };
    assert_eq!((one.amount, one.cost_rate), (euros(349), rate));
    assert_eq!(
        to_one_amount.changed_fields,
        [comptoir_forecast::SaleField::OneAmount]
    );

    given.switch(marche(), MarketForecast::ProductByProduct);

    assert_eq!(given.sale(marche()), before);
    assert_eq!(given.unit_of(marche()).value.euros(), &Ratio::from(349));
}

/// AC3: a market as one amount at another amount keeps its rate; switched again to one amount, it
/// changes nothing.
#[test]
fn keeps_the_rate_of_a_market_as_one_amount_whatever_its_amount() {
    let given = Given::the_set();
    given.switch(marche(), MarketForecast::OneAmount);
    let SaleWay::ByMarket {
        pieces,
        placement,
        markets,
        one_amount: Some(one),
    } = given.sale(marche()).way().clone()
    else {
        panic!("the market is one amount");
    };
    let at_400 = SaleWay::ByMarket {
        pieces,
        placement,
        markets,
        one_amount: Some(comptoir_forecast::MarketAmount {
            amount: euros(400),
            cost_rate: one.cost_rate.clone(),
        }),
    };
    given
        .change(
            marche(),
            SaleChange {
                way: Some(at_400),
                ..SaleChange::default()
            },
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let entries = given.entries();

    let again = given.switch(marche(), MarketForecast::OneAmount);

    assert!(again.changed_fields.is_empty());
    assert_eq!(given.entries(), entries);
    let unit = given.unit_of(marche());
    assert_eq!(unit.value.euros(), &Ratio::from(400));
    assert_eq!(unit.cost_rate, Some(one.cost_rate));
}

/// AC3: a person at the brunch costs a piece of "Formule brunch", 1,7828 €, and the brunch takes
/// 6 h a date.
#[test]
fn reads_the_cost_of_a_person_at_the_brunch_from_its_formula() {
    let given = Given::the_set();

    let unit = given.unit_of(brunch());

    assert_eq!(rounded(unit.cost.euros(), 4), Ratio::of(17_828, 10_000));
    let SaleWay::Gathering { hours_per_date, .. } = given.sale(brunch()).way().clone() else {
        panic!("the brunch is a gathering");
    };
    assert_eq!(hours_per_date, Ratio::from(6));
}

/// AC3: the goûters cost 12,94 % of what they bring; taking last year's spread replaces their
/// shares with 0, 4, 4, 5, 8, 10, 15, 13, 12, 9, 8 and 12 %, and its undo puts them back.
#[test]
fn takes_last_year_s_spread_for_the_gouters_at_their_cost_rate() {
    let given = Given::the_set();
    let before = given.sale(gouters());

    let rate = given
        .unit_of(gouters())
        .cost_rate
        .unwrap_or_else(Ratio::zero);
    assert_eq!(rounded(&rate, 2), Ratio::of(1294, 100));
    given
        .take_last_year_spread(gouters())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let SaleWay::AmountOverTheYear { shares, .. } = given.sale(gouters()).way().clone() else {
        panic!("the goûters are an amount over the year");
    };
    let last_year = [0, 4, 4, 5, 8, 10, 15, 13, 12, 9, 8, 12].map(Ratio::from);
    assert_eq!(shares, months(&last_year));

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.sale(gouters()), before);
}

/// AC3: last year's spread is refused to a sale of another way.
#[test]
fn refuses_last_year_s_spread_to_a_sale_that_has_none() {
    let given = Given::the_set();

    let refusal = given
        .take_last_year_spread(salon())
        .expect_err("the salon has no spread");

    assert_eq!(refusal.outcome, SaleOutcome::NoLastYearSpread);
    assert_eq!(given.entries(), 0);
}

// AC4: refused, deleted and undone.

/// AC4: a product of another channel in a basket, shares that do not make 100 %, a quantity or a
/// price below zero, and a name another sale has, whatever its case, are refused, nothing written.
#[test]
fn refuses_a_product_of_another_channel_shares_not_whole_an_amount_below_zero_and_a_name_taken() {
    let given = Given::the_set();
    let lemonade_in_the_basket = AddSaleRequest {
        way: SaleWay::VisitorsAndBasket {
            visitors_in_winter: Ratio::from(4),
            visitors_in_summer: Ratio::from(6),
            basket: vec![BasketLine {
                id: new_id(2).into(),
                product: product("Limonade 33 cl"),
                quantity: Ratio::one(),
            }],
        },
        ..a_sale_to_add()
    };
    let shares_of_99 = AddSaleRequest {
        way: SaleWay::AmountOverTheYear {
            amount: euros(1_000),
            shares: [0, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9].map(Ratio::from),
            hours_per_100_euros: Ratio::one(),
            last_year_shares: None,
        },
        ..a_sale_to_add()
    };
    let quantity_below_zero = AddSaleRequest {
        way: SaleWay::ByMarket {
            pieces: vec![MarketPieces {
                id: new_id(3).into(),
                product: product("Financier noisette"),
                pieces: Ratio::from(-1),
            }],
            placement: euros(30),
            one_amount: None,
            markets: [4; 12].map(Ratio::from),
        },
        channel_id: channel("Marché"),
        ..a_sale_to_add()
    };
    let price_below_zero = AddSaleRequest {
        way: SaleWay::Gathering {
            price_per_person: euros(-25),
            people_in_winter: Ratio::from(10),
            people_in_summer: Ratio::from(10),
            formula: match product("Formule brunch") {
                comptoir_forecast::Product::Recipe(recipe) => recipe,
                comptoir_forecast::Product::Article(_) => panic!("a recipe"),
            },
            dates: [1; 12].map(Ratio::from),
            hours_per_date: Ratio::from(6),
            helper: None,
        },
        ..a_sale_to_add()
    };
    let name_taken = AddSaleRequest {
        name: "salon DE THÉ".to_string(),
        ..a_sale_to_add()
    };

    let outcomes: Vec<SaleOutcome> = [
        lemonade_in_the_basket,
        shares_of_99,
        quantity_below_zero,
        price_below_zero,
        name_taken,
    ]
    .into_iter()
    .map(|request| given.add(request).expect_err("refused").outcome)
    .collect();

    use comptoir_forecast::SaleField;
    assert_eq!(
        outcomes,
        [
            SaleOutcome::ProductNotOnTheChannel,
            SaleOutcome::SharesNotWhole(SaleField::Shares),
            SaleOutcome::InvalidAmount(SaleField::Pieces),
            SaleOutcome::InvalidAmount(SaleField::PricePerPerson),
            SaleOutcome::NameTaken,
        ]
    );
    assert_eq!(given.sales(), the_sales_of_the_set());
    assert_eq!(given.entries(), 0);
}

/// AC4: a change to a name another sale has, or of a basket to a product of another channel, is
/// refused, nothing written.
#[test]
fn refuses_a_change_to_a_name_taken_or_to_a_product_of_another_channel() {
    let given = Given::the_set();

    let renamed = given.change(
        brunch(),
        SaleChange {
            name: Some("Goûters d'entreprise".to_string()),
            ..SaleChange::default()
        },
    );
    assert_eq!(
        renamed.map_err(|refusal| refusal.outcome),
        Err(SaleOutcome::NameTaken)
    );
    let lemonade = SaleChange {
        way: Some(SaleWay::VisitorsAndBasket {
            visitors_in_winter: Ratio::from(12),
            visitors_in_summer: Ratio::from(18),
            basket: vec![BasketLine {
                id: new_id(4).into(),
                product: product("Limonade 33 cl"),
                quantity: Ratio::one(),
            }],
        }),
        ..SaleChange::default()
    };
    let entries = given.entries();
    assert_eq!(
        given
            .change(salon(), lemonade)
            .map_err(|refusal| refusal.outcome),
        Err(SaleOutcome::ProductNotOnTheChannel)
    );
    assert_eq!(given.entries(), entries);
}

/// AC4: each sale deleted comes back when the write is undone, with its basket, its pieces or its
/// shares under its identifiers, after the sales kept.
#[test]
fn brings_back_a_sale_deleted_with_its_basket_its_pieces_or_its_shares() {
    for id in [salon(), marche(), brunch(), gouters()] {
        let given = Given::the_set();
        let before = given.sale(id);

        let deleted = given.delete(id);
        assert_eq!(deleted, before);
        assert!(given.sales().iter().all(|sale| sale.id() != id));

        given
            .undo(given.latest_write())
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));

        let sales = given.sales();
        assert_eq!(sales.last(), Some(&before));
        assert_eq!(sales.len(), 4);
    }
}

/// AC4: a sale deleted does not come back once another sale has its name.
#[test]
fn refuses_to_bring_back_a_sale_whose_name_another_has_since() {
    let given = Given::the_set();
    given.delete(salon());
    let deletion = given.latest_write();
    given
        .add(AddSaleRequest {
            name: "Salon de thé".to_string(),
            ..a_sale_to_add()
        })
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let refusal = given.undo(deletion).expect_err("the name is taken");

    assert_eq!(
        refusal.outcome,
        UndoForecastWriteOutcome::Undo(UndoOutcome::NameTaken)
    );
}

/// AC4: a sale added is deleted by the undo of its write, and a change undone gives back every
/// field it changed, the way included.
#[test]
fn undoes_a_sale_added_and_a_sale_changed_to_another_way() {
    let given = Given::the_set();
    given
        .add(a_sale_to_add())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.sales(), the_sales_of_the_set());

    let before = given.sale(salon());
    given
        .change(
            salon(),
            SaleChange {
                name: Some("Salon et terrasse".to_string()),
                way: Some(SaleWay::AmountOverTheYear {
                    amount: euros(20_000),
                    shares: [0, 10, 10, 10, 10, 10, 10, 10, 10, 10, 5, 5].map(Ratio::from),
                    hours_per_100_euros: Ratio::from(2),
                    last_year_shares: None,
                }),
                note: Some(None),
                ..SaleChange::default()
            },
        )
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    assert_eq!(given.sale(salon()).way().kind(), WayKind::AmountOverTheYear);

    given
        .undo(given.latest_write())
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    assert_eq!(given.sale(salon()), before);
}

/// A sale added since the forecast was started is a later change of that start, which does not
/// undo until the sale is.
#[test]
fn refuses_the_undo_of_the_start_once_a_sale_was_added() {
    let recorder = ChangeRecorder::new(
        Arc::new(FixedClock::at(time(NOW))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let unit = InMemoryForecast::default().unit(recorder);
    let station_time = comptoir_kernel::testing::FixedStationTime::at(time(NOW), 1);
    let ids = IdsInOrder::default();
    let venue = comptoir_forecast::testing::InMemoryVenue::default();
    let started = comptoir_forecast::start_forecast(
        comptoir_forecast::StartForecastPorts {
            writes: &unit,
            station_time: &station_time,
            ids: &ids,
            venue: &venue,
        },
        comptoir_forecast::StartForecastRequest {
            id: the_forecast_id(),
            first_month: None,
            actor: Actor::Person,
        },
    );
    at_once(started)
        .unwrap_or_else(|e| panic!("the start: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));
    let start = unit.recorded()[0].entry.write().expect("the write");
    let products = the_products_of_the_set();
    let added = add_sale(
        AddSalePorts {
            writes: &unit,
            products: &products,
        },
        a_sale_to_add(),
    );
    at_once(added)
        .unwrap_or_else(|e| panic!("the addition: {e}"))
        .unwrap_or_else(|refusal| panic!("{}", refusal.message));

    let undone = at_once(undo_forecast_write(
        UndoForecastWritePorts { writes: &unit },
        UndoForecastWriteRequest {
            write: start,
            actor: Actor::Person,
        },
    ))
    .unwrap_or_else(|e| panic!("the undo: {e}"));

    assert!(matches!(
        undone.map_err(|refusal| refusal.outcome),
        Err(UndoForecastWriteOutcome::Undo(UndoOutcome::ChangedSince(_)))
    ));
}
