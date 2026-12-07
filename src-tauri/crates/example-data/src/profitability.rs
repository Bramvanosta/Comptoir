//! The profitability of the pastry shop of the mockups (the Prune A mockups of M2, Établissement,
//! Appareils and Canaux): the settings of the venue, its appliances, its channels and the products
//! sold on them. Every figure is an example, those of the mockups wherever the set gives them;
//! reference-cases.md, beside this crate's sources, writes out the full cost and the margin they
//! make.

use comptoir_kernel::{Amount, Ratio};
use uuid::Uuid;

use crate::day;
use crate::identifiers::{
    appliance_id, article_id, channel_id, fixed_charge_amount_id, fixed_charge_id, kwh_price_id,
    packaging_id, production_hours_id, recipe_id, sale_id, target_hourly_rate_id,
};
use crate::shapes::{
    ExampleAppliance, ExampleChannel, ExampleChargePeriod, ExampleFixedCharge,
    ExampleFixedChargeAmount, ExampleKwhPrice, ExamplePackaging, ExampleProduct,
    ExampleProductionHours, ExampleSale, ExampleTargetHourlyRate,
};

/// The day the venue's settings count from: the opening of its season.
const OPENING: &str = "2026-09-01";

const TENTHS: u32 = 10;

/// A number written with its tenths: `tenths(55)` is 5,5.
fn tenths(value: u32) -> Ratio {
    Ratio::of(value, TENTHS)
}

/// An amount of a fixed charge: the day it applies from, the amount in cents and its period.
type AmountFrom = (&'static str, u32, ExampleChargePeriod);

/// The seven fixed charges, 1 035 € a month on the set's today: each its name, then its amounts.
const CHARGES: [(Uuid, &str, &[AmountFrom]); 7] = [
    (
        fixed_charge_id::LOYER,
        "Loyer du laboratoire",
        &[(OPENING, 68_000, ExampleChargePeriod::Month)],
    ),
    (
        fixed_charge_id::ASSURANCE,
        "Assurance",
        &[(OPENING, 57_600, ExampleChargePeriod::Year)],
    ),
    (
        fixed_charge_id::EXPERT_COMPTABLE,
        "Expert-comptable",
        &[(OPENING, 114_000, ExampleChargePeriod::Year)],
    ),
    (
        fixed_charge_id::ELECTRICITE,
        "Électricité",
        &[(OPENING, 5_500, ExampleChargePeriod::Month)],
    ),
    (
        fixed_charge_id::EAU,
        "Eau",
        &[(OPENING, 2_200, ExampleChargePeriod::Month)],
    ),
    (
        fixed_charge_id::ABONNEMENTS,
        "Abonnements",
        &[(OPENING, 3_500, ExampleChargePeriod::Month)],
    ),
    (
        fixed_charge_id::BANQUE,
        "Banque et terminal",
        &[
            (OPENING, 9_000, ExampleChargePeriod::Month),
            ("2026-11-01", 10_000, ExampleChargePeriod::Month),
        ],
    ),
];

pub(crate) fn fixed_charges() -> Vec<ExampleFixedCharge> {
    let mut count = 0;
    CHARGES
        .iter()
        .map(|&(id, name, amounts)| ExampleFixedCharge {
            id,
            name,
            amounts: amounts
                .iter()
                .map(|&(date, cents, period)| {
                    count += 1;
                    ExampleFixedChargeAmount {
                        id: fixed_charge_amount_id(count),
                        date: day(date),
                        amount: Amount::of_cents(cents),
                        period,
                    }
                })
                .collect(),
        })
        .collect()
}

/// 18,00 € from the opening, 20,00 € from 1 November.
pub(crate) fn target_hourly_rates() -> Vec<ExampleTargetHourlyRate> {
    [(OPENING, 1_800), ("2026-11-01", 2_000)]
        .into_iter()
        .zip(1..)
        .map(|((date, cents), count)| ExampleTargetHourlyRate {
            id: target_hourly_rate_id(count),
            date: day(date),
            amount: Amount::of_cents(cents),
        })
        .collect()
}

const HOURS_PER_WEEK: u32 = 30;
const WEEKS_PER_YEAR: u32 = 46;

/// 30 h a week over 46 weeks, 115 h a month, from the opening.
pub(crate) fn production_hours() -> Vec<ExampleProductionHours> {
    vec![ExampleProductionHours {
        id: production_hours_id(1),
        date: day(OPENING),
        hours_per_week: Ratio::from(HOURS_PER_WEEK),
        weeks_per_year: WEEKS_PER_YEAR,
    }]
}

const WHOLE_POWER: u32 = 100;

/// The five appliances, their power in tenths of a kW and their utilisation in percent: the kettle
/// of the drinks last (CPT-14.14).
pub(crate) fn appliances() -> Vec<ExampleAppliance> {
    [
        (appliance_id::FOUR_VENTILE, "Four ventilé", 60, 60),
        (
            appliance_id::PLAQUE_A_INDUCTION,
            "Plaque à induction",
            35,
            WHOLE_POWER,
        ),
        (
            appliance_id::BATTEUR_MELANGEUR,
            "Batteur mélangeur",
            8,
            WHOLE_POWER,
        ),
        (
            appliance_id::CELLULE_DE_REFROIDISSEMENT,
            "Cellule de refroidissement",
            12,
            WHOLE_POWER,
        ),
        (appliance_id::BOUILLOIRE, "Bouilloire", 20, WHOLE_POWER),
    ]
    .into_iter()
    .map(|(id, name, power, utilisation)| ExampleAppliance {
        id,
        name,
        power: tenths(power),
        utilisation: Ratio::from(utilisation),
    })
    .collect()
}

/// 0,25 € the kWh from 1 August.
pub(crate) fn kwh_prices() -> Vec<ExampleKwhPrice> {
    vec![ExampleKwhPrice {
        id: kwh_price_id(1),
        date: day("2026-08-01"),
        amount: Amount::of_cents(25),
    }]
}

/// The four channels: the default VAT rate in tenths of a percent, the flat amount per piece in
/// cents, the target margin rate in percent.
pub(crate) fn channels() -> Vec<ExampleChannel> {
    [
        (channel_id::SALON_DE_THE, "Salon de thé", 100, None, 40),
        (channel_id::COMMANDE, "Commande", 55, None, 35),
        (channel_id::MARCHE, "Marché", 55, Some(15), 35),
        (channel_id::EVENEMENT, "Événement", 100, None, 40),
    ]
    .into_iter()
    .map(|(id, name, vat, flat, target)| ExampleChannel {
        id,
        name,
        default_vat_rate: Some(tenths(vat)),
        flat_amount_per_piece: flat.map(Amount::of_cents),
        target_margin_rate: Some(Ratio::from(target)),
    })
    .collect()
}

/// A box or a bag a piece takes.
const ONE: u32 = 1;

/// A product sold at the default VAT rate of its channel.
const RATE_OF_THE_CHANNEL: Option<u32> = None;

/// A drink served to take away at the market: 10 %, as at the tea room.
const DRINK_RATE: Option<u32> = Some(100);

/// A sale of the set: the channel, the product, the price including tax in cents, its own VAT rate
/// in tenths of a percent, none for the channel's, and the packaging a piece takes there.
type SaleOfTheSet = (Uuid, ExampleProduct, u32, Option<u32>, &'static [Uuid]);

/// The products on each channel, none on Événement yet: the channel, the product, the price
/// including tax in cents, its own VAT rate in tenths of a percent, none for the channel's, and
/// the packaging a piece takes there, one of each article named. The drinks (CPT-14.14) come last.
const SALES: [SaleOfTheSet; 20] = [
    (
        channel_id::SALON_DE_THE,
        ExampleProduct::Recipe(recipe_id::TARTELETTE),
        690,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    // Under the target of 40 %.
    (
        channel_id::SALON_DE_THE,
        ExampleProduct::Recipe(recipe_id::PARIS_BREST),
        460,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::COMMANDE,
        ExampleProduct::Recipe(recipe_id::TARTELETTE),
        550,
        RATE_OF_THE_CHANNEL,
        &[article_id::BOITE_A_TARTELETTE],
    ),
    (
        channel_id::COMMANDE,
        ExampleProduct::Recipe(recipe_id::PARIS_BREST),
        480,
        RATE_OF_THE_CHANNEL,
        &[article_id::BOITE_A_TARTELETTE],
    ),
    // Its cost incomplete.
    (
        channel_id::COMMANDE,
        ExampleProduct::Recipe(recipe_id::ENTREMETS),
        4_800,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::COMMANDE,
        ExampleProduct::Recipe(recipe_id::FLAN),
        380,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::COMMANDE,
        ExampleProduct::Article(article_id::LIMONADE),
        350,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::TARTELETTE),
        500,
        RATE_OF_THE_CHANNEL,
        &[article_id::BOITE_A_TARTELETTE],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::FLAN),
        380,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::COOKIE),
        220,
        RATE_OF_THE_CHANNEL,
        &[article_id::SACHET_KRAFT],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::FINANCIER),
        160,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Article(article_id::LIMONADE),
        300,
        RATE_OF_THE_CHANNEL,
        &[],
    ),
    (
        channel_id::SALON_DE_THE,
        ExampleProduct::Recipe(recipe_id::THE_VERT_SENCHA),
        450,
        DRINK_RATE,
        &[],
    ),
    (
        channel_id::SALON_DE_THE,
        ExampleProduct::Recipe(recipe_id::CAFE_CREME),
        350,
        DRINK_RATE,
        &[],
    ),
    (
        channel_id::SALON_DE_THE,
        ExampleProduct::Recipe(recipe_id::CHOCOLAT_CHAUD),
        420,
        DRINK_RATE,
        &[],
    ),
    (
        channel_id::SALON_DE_THE,
        ExampleProduct::Recipe(recipe_id::MATCHA_LATTE),
        500,
        DRINK_RATE,
        &[],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::THE_VERT_SENCHA),
        350,
        DRINK_RATE,
        &[article_id::GOBELET],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::CAFE_CREME),
        300,
        DRINK_RATE,
        &[article_id::GOBELET],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::CHOCOLAT_CHAUD),
        380,
        DRINK_RATE,
        &[article_id::GOBELET],
    ),
    (
        channel_id::MARCHE,
        ExampleProduct::Recipe(recipe_id::MATCHA_LATTE),
        450,
        DRINK_RATE,
        &[article_id::GOBELET],
    ),
];

pub(crate) fn sales() -> Vec<ExampleSale> {
    let mut packed = 0;
    (1..)
        .zip(SALES)
        .map(
            |(count, (channel_id, product, cents, vat, packaging))| ExampleSale {
                id: sale_id(count),
                channel_id,
                product,
                price: Amount::of_cents(cents),
                vat_rate: vat.map(tenths),
                packaging: packaging
                    .iter()
                    .map(|&article_id| {
                        packed += 1;
                        ExamplePackaging {
                            id: packaging_id(packed),
                            article_id,
                            quantity_per_piece: Ratio::from(ONE),
                        }
                    })
                    .collect(),
            },
        )
        .collect()
}
