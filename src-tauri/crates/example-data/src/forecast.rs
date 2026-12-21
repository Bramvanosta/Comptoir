//! The forecast of the pastry shop over three years from January 2027 (M4), mirroring the forecast
//! the mockups draw (`docs/design/prune-a/build/screens-m4.mjs`) where the set allows: its
//! calendar, its charges, its staff, its investments, its loans, its aid and its notes, with one
//! sale of each way on the set's own products, recipes, channels and prices. Every figure and every
//! note is an example; the fourth part of reference-cases.md, beside this crate's sources, works it
//! out line by line.

use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use crate::identifiers::{article_id, channel_id, forecast_id, recipe_id};
use crate::shapes::{
    ExampleAid, ExampleBasketLine, ExampleCalendarMonth, ExampleChangeOfAScenario,
    ExampleChargeChange, ExampleChargeKind, ExampleContributionBase, ExampleEstimate,
    ExampleFinancing, ExampleForecast, ExampleForecastCharge, ExampleForecastSale,
    ExampleForecastSettings, ExampleHelper, ExampleInvestment, ExampleLoan, ExampleMarketPieces,
    ExampleMonth, ExampleProduct, ExampleSaleWay, ExampleScenario, ExampleScenarioChange,
    ExampleSeason, ExampleSharedSales, ExampleSource, ExampleStaff,
};

const MONTHS_IN_A_YEAR: usize = 12;
const HUNDREDTHS: u32 = 100;

/// The first month of the forecast.
const FIRST_MONTH: ExampleMonth = ExampleMonth {
    year: 2027,
    month: 1,
};

fn euros(value: u32) -> Amount {
    Amount::of_euros(Ratio::from(value))
}

/// A number written with its hundredths: `hundredths(175)` is 1,75.
fn hundredths(value: u32) -> Ratio {
    Ratio::of(value, HUNDREDTHS)
}

/// The same value each month of the first year.
fn each_month(value: u32) -> Vec<Ratio> {
    vec![Ratio::from(value); MONTHS_IN_A_YEAR]
}

/// A value for each month of the first year, as written.
fn months(values: [u32; MONTHS_IN_A_YEAR]) -> Vec<Ratio> {
    values.into_iter().map(Ratio::from).collect()
}

/// Every month but January, which is closed.
fn from_february(value: u32) -> Vec<Ratio> {
    let mut values = each_month(value);
    values[0] = Ratio::zero();
    values
}

fn settings() -> ExampleForecastSettings {
    ExampleForecastSettings {
        first_month: FIRST_MONTH,
        contribution_rate: Ratio::from(13),
        contribution_base: ExampleContributionBase::Turnover,
        net_pay_aimed_for: euros(1_800),
        hours: each_month(115),
        changes_of_the_years: vec![Ratio::from(8), Ratio::from(5)],
    }
}

/// 251 days open over eleven months: January closed, winter from February to April and from
/// October to December, summer from May to September.
fn calendar() -> Vec<ExampleCalendarMonth> {
    use ExampleSeason::{Summer, Winter};
    let days = [0, 20, 22, 21, 24, 25, 26, 26, 24, 22, 20, 21];
    let seasons = [
        None,
        Some(Winter),
        Some(Winter),
        Some(Winter),
        Some(Summer),
        Some(Summer),
        Some(Summer),
        Some(Summer),
        Some(Summer),
        Some(Winter),
        Some(Winter),
        Some(Winter),
    ];
    days.into_iter()
        .zip(seasons)
        .map(|(days, season)| ExampleCalendarMonth {
            days_open: Ratio::from(days),
            season,
        })
        .collect()
}

const SALON: Uuid = forecast_id::sale(1);
const MARCHE: Uuid = forecast_id::sale(2);
const BRUNCH: Uuid = forecast_id::sale(3);
const GOUTERS: Uuid = forecast_id::sale(4);

fn salon() -> ExampleForecastSale {
    ExampleForecastSale {
        id: SALON,
        name: "Salon de thé",
        channel_id: channel_id::SALON_DE_THE,
        way: ExampleSaleWay::VisitorsAndBasket {
            visitors_in_winter: Ratio::from(12),
            visitors_in_summer: Ratio::from(18),
            basket: vec![
                ExampleBasketLine {
                    id: forecast_id::basket_line(1),
                    product: ExampleProduct::Recipe(recipe_id::THE_VERT_SENCHA),
                    quantity: Ratio::one(),
                },
                ExampleBasketLine {
                    id: forecast_id::basket_line(2),
                    product: ExampleProduct::Recipe(recipe_id::TARTELETTE),
                    quantity: Ratio::of(1, 2),
                },
            ],
        },
        source: ExampleSource::Survey,
        note: Some(
            "Hypothèse prudente, d'après un sondage exemple auprès de 80 passants du quartier. L'été compte la terrasse ; à revoir après trois mois d'ouverture",
        ),
        last_year: None,
    }
}

fn marche() -> ExampleForecastSale {
    let pieces = [
        (ExampleProduct::Recipe(recipe_id::TARTELETTE), 24),
        (ExampleProduct::Recipe(recipe_id::FINANCIER), 40),
        (ExampleProduct::Recipe(recipe_id::THE_VERT_SENCHA), 30),
        (ExampleProduct::Article(article_id::LIMONADE), 20),
    ];
    ExampleForecastSale {
        id: MARCHE,
        name: "Marché du samedi",
        channel_id: channel_id::MARCHE,
        way: ExampleSaleWay::ByMarket {
            pieces: (1..)
                .zip(pieces)
                .map(|(count, (product, pieces))| ExampleMarketPieces {
                    id: forecast_id::market_pieces(count),
                    product,
                    pieces: Ratio::from(pieces),
                })
                .collect(),
            placement: euros(30),
            markets: from_february(4),
        },
        source: ExampleSource::Estimated,
        note: Some("D'après deux marchés d'essai"),
        last_year: None,
    }
}

fn brunch() -> ExampleForecastSale {
    ExampleForecastSale {
        id: BRUNCH,
        name: "Brunch du dimanche",
        channel_id: channel_id::SALON_DE_THE,
        way: ExampleSaleWay::Gathering {
            price_per_person: euros(25),
            people_in_winter: Ratio::from(14),
            people_in_summer: Ratio::from(26),
            formula: recipe_id::FORMULE_BRUNCH,
            dates: from_february(1),
            hours_per_date: Ratio::from(6),
            helper: Some(Box::new(ExampleHelper {
                name: "Extra du brunch",
                description: "une personne en salle, 5 h",
                cost_per_date: euros(70),
            })),
        },
        source: ExampleSource::Estimated,
        note: None,
        last_year: None,
    }
}

fn gouters() -> ExampleForecastSale {
    ExampleForecastSale {
        id: GOUTERS,
        name: "Goûters d'entreprise",
        channel_id: channel_id::SALON_DE_THE,
        way: ExampleSaleWay::AmountOverTheYear {
            amount: euros(4_000),
            shares: months([0, 4, 4, 6, 8, 10, 14, 14, 12, 8, 8, 12]),
            hours_per_100_euros: Ratio::one(),
            last_year_shares: Some(months([0, 4, 4, 5, 8, 10, 15, 13, 12, 9, 8, 12])),
        },
        source: ExampleSource::Measured,
        note: Some("Comme l'an passé, à confirmer"),
        last_year: Some(euros(3_800)),
    }
}

fn estimate(low: u32, kept: u32, high: u32) -> ExampleEstimate {
    ExampleEstimate {
        low: euros(low),
        kept: euros(kept),
        high: euros(high),
    }
}

/// An amount kept as it is, its low and high estimates the same.
fn exactly(amount: u32) -> ExampleEstimate {
    estimate(amount, amount, amount)
}

/// A charge of the forecast before its identifier, which its place in the list gives.
type ChargeOf = (
    &'static str,
    ExampleChargeKind,
    ExampleSource,
    Option<&'static str>,
);

fn each_month_from(low: u32, kept: u32, high: u32) -> ExampleChargeKind {
    ExampleChargeKind::EachMonth {
        estimate: estimate(low, kept, high),
        changes: Vec::new(),
    }
}

/// The charges by kind: five of each month, 1 080 € kept, the rent at 450 € from January 2029;
/// two of each year; two in a share of sales; three of the start.
fn charges() -> Vec<ExampleForecastCharge> {
    use ExampleSource::{Contract, Estimated, Quote, ToEstimate};
    let list: [ChargeOf; 12] = [
        (
            "Loyer",
            ExampleChargeKind::EachMonth {
                estimate: exactly(400),
                changes: vec![ExampleChargeChange {
                    id: forecast_id::charge_change(1),
                    from: ExampleMonth {
                        year: 2029,
                        month: 1,
                    },
                    amount: euros(450),
                }],
            },
            Contract,
            Some("Bail exemple"),
        ),
        (
            "Électricité et eau",
            each_month_from(120, 180, 240),
            ToEstimate,
            Some("D'après un local voisin"),
        ),
        (
            "Assurances",
            each_month_from(150, 170, 190),
            Quote,
            Some("Deux devis exemple"),
        ),
        (
            "Comptable, caisse, banque",
            each_month_from(160, 190, 220),
            Quote,
            None,
        ),
        (
            "Autres charges",
            each_month_from(100, 140, 180),
            ToEstimate,
            None,
        ),
        (
            "CFE",
            ExampleChargeKind::EachYear {
                estimate: exactly(600),
                month: 12,
                is_a_tax: true,
            },
            Estimated,
            None,
        ),
        (
            "Contrôle des extincteurs",
            ExampleChargeKind::EachYear {
                estimate: exactly(60),
                month: 3,
                is_a_tax: false,
            },
            Quote,
            None,
        ),
        (
            "Carte bancaire",
            ExampleChargeKind::ShareOfSales {
                rate: hundredths(175),
                sales: ExampleSharedSales::Named(vec![SALON, BRUNCH, GOUTERS]),
            },
            Contract,
            Some("Contrat exemple"),
        ),
        (
            "Hygiène et entretien",
            ExampleChargeKind::ShareOfSales {
                rate: Ratio::one(),
                sales: ExampleSharedSales::Every,
            },
            Estimated,
            Some("Estimation"),
        ),
        (
            "Dépôt de garantie",
            ExampleChargeKind::Start {
                amount: euros(800),
                is_a_charge: false,
            },
            Contract,
            Some("Rendu en fin de bail"),
        ),
        (
            "Stock de départ",
            ExampleChargeKind::Start {
                amount: euros(600),
                is_a_charge: false,
            },
            Estimated,
            None,
        ),
        (
            "Frais de création",
            ExampleChargeKind::Start {
                amount: euros(250),
                is_a_charge: true,
            },
            Quote,
            None,
        ),
    ];
    (1..)
        .zip(list)
        .map(
            |(count, (name, kind, source, note))| ExampleForecastCharge {
                id: forecast_id::charge(count),
                name,
                kind,
                source,
                note,
            },
        )
        .collect()
}

/// A summer help, 65 h in July and in August.
fn staff() -> Vec<ExampleStaff> {
    vec![ExampleStaff {
        id: forecast_id::staff(1),
        name: "Renfort d'été",
        description: "un saisonnier, 15 h par semaine",
        hourly_cost: Amount::of_cents(1_750),
        hours: months([0, 0, 0, 0, 0, 0, 65, 65, 0, 0, 0, 0]),
        source: ExampleSource::Estimated,
        note: Some("Coût horaire exemple, cotisations comprises"),
    }]
}

/// An investment before its identifier: its category, its name, its low, kept and high amounts,
/// its source and the years it is depreciated over.
type InvestmentOf = (
    &'static str,
    &'static str,
    (u32, u32, u32),
    ExampleSource,
    u32,
);

/// The nine investments of the mockup, 12 500 € kept between 7 250 € and 20 800 €.
fn investments() -> Vec<ExampleInvestment> {
    use ExampleSource::{Estimated, Quote, ToEstimate};
    let list: [InvestmentOf; 9] = [
        (
            "Aménagement",
            "Peinture et électricité",
            (1_500, 1_800, 4_000),
            Quote,
            10,
        ),
        (
            "Aménagement",
            "Comptoir et rangements",
            (800, 1_400, 2_500),
            Quote,
            10,
        ),
        (
            "Matériel",
            "Machine à café, d'occasion",
            (1_500, 2_400, 4_500),
            Quote,
            5,
        ),
        (
            "Matériel",
            "Vitrine réfrigérée, d'occasion",
            (1_000, 1_800, 3_000),
            Quote,
            5,
        ),
        ("Matériel", "Lave-vaisselle", (900, 1_900, 2_200), Quote, 5),
        ("Matériel", "Vitrine sèche", (150, 400, 600), ToEstimate, 5),
        (
            "Vaisselle",
            "Vaisselle et service",
            (700, 1_600, 1_800),
            Quote,
            3,
        ),
        (
            "Informatique",
            "Caisse et imprimante",
            (300, 700, 1_000),
            Quote,
            3,
        ),
        (
            "Informatique",
            "Ordinateur portable",
            (400, 500, 1_200),
            Estimated,
            3,
        ),
    ];
    (1..)
        .zip(list)
        .map(
            |(count, (category, name, (low, kept, high), source, years))| ExampleInvestment {
                id: forecast_id::investment(count),
                name,
                category,
                estimate: estimate(low, kept, high),
                source,
                note: (name == "Machine à café, d'occasion")
                    .then_some("Moulin intégré, devis exemple du 12 nov."),
                depreciation_years: Some(years),
            },
        )
        .collect()
}

fn financing() -> ExampleFinancing {
    ExampleFinancing {
        own_contribution: euros(8_000),
        loans: vec![
            ExampleLoan {
                id: forecast_id::loan(1),
                name: "Emprunt bancaire",
                amount: euros(10_000),
                yearly_rate: Ratio::from(4),
                months: 60,
                deferral_months: 0,
                source: ExampleSource::Quote,
                note: Some("Proposition exemple"),
            },
            ExampleLoan {
                id: forecast_id::loan(2),
                name: "Prêt d'honneur",
                amount: euros(4_000),
                yearly_rate: Ratio::zero(),
                months: 48,
                deferral_months: 6,
                source: ExampleSource::Estimated,
                note: Some("Sans intérêt, à ton nom, réseau d'accompagnement exemple"),
            },
        ],
        aids: vec![ExampleAid {
            id: forecast_id::aid(1),
            name: "Aide à la création",
            amount: euros(1_500),
            month: ExampleMonth {
                year: 2027,
                month: 4,
            },
            source: ExampleSource::Estimated,
            note: Some("Aide régionale exemple"),
        }],
    }
}

/// "Prudent", every sale at 80 % then the goûters at 3 000 €, and "Ambitieux", every sale at
/// 115 %.
fn scenarios() -> Vec<ExampleScenario> {
    vec![
        ExampleScenario {
            id: forecast_id::scenario(1),
            name: "Prudent",
            changes: vec![
                ExampleChangeOfAScenario {
                    id: forecast_id::scenario_change(1),
                    change: ExampleScenarioChange::EverySale {
                        percentage: Ratio::from(80),
                    },
                },
                ExampleChangeOfAScenario {
                    id: forecast_id::scenario_change(2),
                    change: ExampleScenarioChange::AmountOfASale {
                        sale_id: GOUTERS,
                        amount: euros(3_000),
                    },
                },
            ],
        },
        ExampleScenario {
            id: forecast_id::scenario(2),
            name: "Ambitieux",
            changes: vec![ExampleChangeOfAScenario {
                id: forecast_id::scenario_change(3),
                change: ExampleScenarioChange::EverySale {
                    percentage: Ratio::from(115),
                },
            }],
        },
    ]
}

pub(crate) fn forecast() -> ExampleForecast {
    ExampleForecast {
        id: forecast_id::FORECAST,
        settings: settings(),
        calendar: calendar(),
        sales: vec![salon(), marche(), brunch(), gouters()],
        charges: charges(),
        staff: staff(),
        investments: investments(),
        financing: financing(),
        scenarios: scenarios(),
    }
}
