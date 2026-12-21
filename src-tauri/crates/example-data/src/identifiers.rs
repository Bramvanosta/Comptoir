//! The identifiers of the example data: fixed UUIDs, so that the journeys and the loading command
//! name an object of the set the same way on every run. The first digit says what the object is (1
//! a supplier, 2 an article, 3 an offer, 4 a purchase price, 5 a category, 6 a recipe, 7 a
//! component, 8 a step, 9 an object of Profitability, whose second digit says which: 1 a fixed
//! charge, 2 an amount of a fixed charge, 3 a target hourly rate, 4 production hours, 5 an
//! appliance, 6 a price of the kWh, 7 a channel, 8 a sale, 9 a packaging, then, past the decimal
//! digits, a an invoice, b a line of an invoice and c a label confirmed, which the line that
//! confirmed it first names: the same count, then d an object of the forecast, whose second digit
//! says which: 1 the forecast, 2 a sale, 3 a line of a basket, 4 the pieces of a product at a
//! market, 5 a charge, 6 a change of a charge, 7 a person of the staff, 8 an investment, 9 a loan,
//! a an aid, b a scenario, c a change of a scenario) and the last twelve count, written in decimal
//! digits: `70000000-0000-4000-8000-000000000105` is the fifth component of the first recipe,
//! `97000000-0000-4000-8000-000000000002` the second channel, `b0000000-0000-4000-8000-000000000903`
//! the third line of the ninth invoice, `d2000000-0000-4000-8000-000000000003` the third sale of
//! the forecast.

use uuid::Uuid;

const SUPPLIER: u128 = 1;
const ARTICLE: u128 = 2;
const OFFER: u128 = 3;
const PURCHASE_PRICE: u128 = 4;
const CATEGORY: u128 = 5;
const RECIPE: u128 = 6;
const COMPONENT: u128 = 7;
const STEP: u128 = 8;
const PROFITABILITY: u128 = 9;
const INVOICE: u128 = 0xa;
const INVOICE_LINE: u128 = 0xb;
const LABEL_CONFIRMED: u128 = 0xc;
const FORECAST: u128 = 0xd;
const FIXED_CHARGE: u128 = 1;
const FIXED_CHARGE_AMOUNT: u128 = 2;
const TARGET_HOURLY_RATE: u128 = 3;
const PRODUCTION_HOURS: u128 = 4;
const APPLIANCE: u128 = 5;
const KWH_PRICE: u128 = 6;
const CHANNEL: u128 = 7;
const SALE: u128 = 8;
const PACKAGING: u128 = 9;
const THE_FORECAST: u128 = 1;
const FORECAST_SALE: u128 = 2;
const BASKET_LINE: u128 = 3;
const MARKET_PIECES: u128 = 4;
const FORECAST_CHARGE: u128 = 5;
const CHARGE_CHANGE: u128 = 6;
const STAFF: u128 = 7;
const INVESTMENT: u128 = 8;
const LOAN: u128 = 9;
const AID: u128 = 0xa;
const SCENARIO: u128 = 0xb;
const SCENARIO_CHANGE: u128 = 0xc;
/// A recipe counts its components and its steps from 1 to 99, an invoice its lines.
const PLACES: u128 = 100;

/// The place of the first digit, the kind, in the 128 bits of a UUID.
const KIND_AT: u32 = 124;
/// The place of the second digit, which says what an object of Profitability or of the forecast
/// is.
const KIND_OF_PROFITABILITY_AT: u32 = 120;
/// The version 4 and the variant of RFC 9562, at their places: `-4000-8000-`, as the TypeScript
/// writes them, so that each identifier is a valid UUID.
const VERSION_AND_VARIANT: u128 = (0x4000 << 64) | (0x8000 << 48);
const DECIMAL_BASE: u128 = 10;
const BITS_OF_A_HEX_DIGIT: u32 = 4;

/// The count written with the digits it has in decimal, each one a hexadecimal digit, so that the
/// identifier reads as the count: 105 is `...000000000105`.
const fn in_decimal_digits(count: u128) -> u128 {
    let mut rest = count;
    let mut digits = 0;
    let mut place = 0;
    while rest > 0 {
        digits |= (rest % DECIMAL_BASE) << (BITS_OF_A_HEX_DIGIT * place);
        rest /= DECIMAL_BASE;
        place += 1;
    }
    digits
}

const fn identifier(kind: u128, count: u128) -> Uuid {
    Uuid::from_u128((kind << KIND_AT) | VERSION_AND_VARIANT | in_decimal_digits(count))
}

/// The identifier of an object of Profitability: 9, then the digit of its kind.
const fn of_profitability(kind: u128, count: u128) -> Uuid {
    Uuid::from_u128(identifier(PROFITABILITY, count).as_u128() | (kind << KIND_OF_PROFITABILITY_AT))
}

/// The identifier of an object of the forecast: d, then the digit of its kind.
const fn of_the_forecast(kind: u128, count: u128) -> Uuid {
    Uuid::from_u128(identifier(FORECAST, count).as_u128() | (kind << KIND_OF_PROFITABILITY_AT))
}

/// The suppliers.
pub mod supplier_id {
    use super::{SUPPLIER, identifier};
    use uuid::Uuid;

    pub const GROSSISTE: Uuid = identifier(SUPPLIER, 1);
    pub const LAITERIE: Uuid = identifier(SUPPLIER, 2);
    pub const MINOTERIE: Uuid = identifier(SUPPLIER, 3);
    pub const PRIMEUR: Uuid = identifier(SUPPLIER, 4);
    pub const CHOCOLATIER: Uuid = identifier(SUPPLIER, 5);
    pub const EMBALLAGES: Uuid = identifier(SUPPLIER, 6);
}

/// The articles.
pub mod article_id {
    use super::{ARTICLE, identifier};
    use uuid::Uuid;

    pub const CITRON_VERT: Uuid = identifier(ARTICLE, 1);
    pub const BEURRE: Uuid = identifier(ARTICLE, 2);
    pub const FARINE: Uuid = identifier(ARTICLE, 3);
    pub const SUCRE: Uuid = identifier(ARTICLE, 4);
    pub const OEUFS: Uuid = identifier(ARTICLE, 5);
    pub const CITRON_JAUNE: Uuid = identifier(ARTICLE, 6);
    pub const CHOCOLAT: Uuid = identifier(ARTICLE, 7);
    pub const BOITE_A_TARTELETTE: Uuid = identifier(ARTICLE, 8);
    pub const THE_VERT: Uuid = identifier(ARTICLE, 9);
    pub const PUREE_DE_FRAMBOISE: Uuid = identifier(ARTICLE, 10);
    pub const SACHET_KRAFT: Uuid = identifier(ARTICLE, 11);
    pub const LIMONADE: Uuid = identifier(ARTICLE, 12);
    pub const LAIT_ENTIER: Uuid = identifier(ARTICLE, 13);
    pub const GOBELET: Uuid = identifier(ARTICLE, 14);
    pub const CAFE: Uuid = identifier(ARTICLE, 15);
    pub const CHOCOLAT_EN_POUDRE: Uuid = identifier(ARTICLE, 16);
    pub const MATCHA: Uuid = identifier(ARTICLE, 17);
}

/// The offers.
pub mod offer_id {
    use super::{OFFER, identifier};
    use uuid::Uuid;

    pub const BEURRE_LAITERIE: Uuid = identifier(OFFER, 1);
    pub const BEURRE_GROSSISTE: Uuid = identifier(OFFER, 2);
    pub const FARINE: Uuid = identifier(OFFER, 3);
    pub const SUCRE: Uuid = identifier(OFFER, 4);
    pub const OEUFS: Uuid = identifier(OFFER, 5);
    pub const CITRON_JAUNE: Uuid = identifier(OFFER, 6);
    pub const CHOCOLAT: Uuid = identifier(OFFER, 7);
    pub const BOITE_A_TARTELETTE: Uuid = identifier(OFFER, 8);
    pub const THE_VERT: Uuid = identifier(OFFER, 9);
    pub const CITRON_VERT: Uuid = identifier(OFFER, 10);
    pub const SACHET_KRAFT: Uuid = identifier(OFFER, 11);
    pub const LIMONADE: Uuid = identifier(OFFER, 12);
    pub const LAIT_ENTIER: Uuid = identifier(OFFER, 13);
    pub const GOBELET: Uuid = identifier(OFFER, 14);
    pub const CAFE: Uuid = identifier(OFFER, 15);
    pub const CHOCOLAT_EN_POUDRE: Uuid = identifier(OFFER, 16);
    pub const MATCHA: Uuid = identifier(OFFER, 17);
}

/// The categories.
pub mod category_id {
    use super::{CATEGORY, identifier};
    use uuid::Uuid;

    pub const TARTES_ET_FLANS: Uuid = identifier(CATEGORY, 1);
    pub const BISCUITS: Uuid = identifier(CATEGORY, 2);
    pub const CHOUX: Uuid = identifier(CATEGORY, 3);
    pub const ENTREMETS: Uuid = identifier(CATEGORY, 4);
    pub const BASES: Uuid = identifier(CATEGORY, 5);
    pub const BOISSONS: Uuid = identifier(CATEGORY, 6);
    pub const FORMULES: Uuid = identifier(CATEGORY, 7);
}

/// The recipes.
pub mod recipe_id {
    use super::{RECIPE, identifier};
    use uuid::Uuid;

    pub const CREME_PATISSIERE: Uuid = identifier(RECIPE, 1);
    pub const PATE_SUCREE: Uuid = identifier(RECIPE, 2);
    pub const CREME_CITRON: Uuid = identifier(RECIPE, 3);
    pub const MERINGUE: Uuid = identifier(RECIPE, 4);
    pub const TARTELETTE: Uuid = identifier(RECIPE, 5);
    pub const FLAN: Uuid = identifier(RECIPE, 6);
    pub const COOKIE: Uuid = identifier(RECIPE, 7);
    pub const FINANCIER: Uuid = identifier(RECIPE, 8);
    pub const PARIS_BREST: Uuid = identifier(RECIPE, 9);
    pub const ENTREMETS: Uuid = identifier(RECIPE, 10);
    pub const THE_VERT_SENCHA: Uuid = identifier(RECIPE, 11);
    pub const CAFE_CREME: Uuid = identifier(RECIPE, 12);
    pub const CHOCOLAT_CHAUD: Uuid = identifier(RECIPE, 13);
    pub const MATCHA_LATTE: Uuid = identifier(RECIPE, 14);
    pub const FORMULE_BRUNCH: Uuid = identifier(RECIPE, 15);
}

/// The identifier of a purchase price, by its count.
pub const fn purchase_price_id(count: u128) -> Uuid {
    identifier(PURCHASE_PRICE, count)
}

/// The identifier of an invoice recorded, by its count.
pub const fn invoice_id(count: u128) -> Uuid {
    identifier(INVOICE, count)
}

/// The identifier of a line of an invoice recorded, by the count of its invoice and its place on
/// it, from 1.
pub const fn invoice_line_id(invoice: u128, position: u128) -> Uuid {
    identifier(INVOICE_LINE, invoice * PLACES + position)
}

/// The identifier of the label a line of an invoice recorded confirmed first for its supplier, by
/// the identifier of that line: its count, under the kind of a label confirmed.
pub const fn label_confirmed_id(line: Uuid) -> Uuid {
    let kind_mask = 0xf << KIND_AT;
    Uuid::from_u128((line.as_u128() & !kind_mask) | (LABEL_CONFIRMED << KIND_AT))
}

/// The identifier of a component, by the count of its recipe and its place in it, from 1.
pub const fn component_id(recipe: u128, position: u128) -> Uuid {
    identifier(COMPONENT, recipe * PLACES + position)
}

/// The identifier of a step, by the count of its recipe and its place in it, from 1.
pub const fn step_id(recipe: u128, position: u128) -> Uuid {
    identifier(STEP, recipe * PLACES + position)
}

/// The fixed charges.
pub mod fixed_charge_id {
    use super::{FIXED_CHARGE, of_profitability};
    use uuid::Uuid;

    pub const LOYER: Uuid = of_profitability(FIXED_CHARGE, 1);
    pub const ASSURANCE: Uuid = of_profitability(FIXED_CHARGE, 2);
    pub const EXPERT_COMPTABLE: Uuid = of_profitability(FIXED_CHARGE, 3);
    pub const ELECTRICITE: Uuid = of_profitability(FIXED_CHARGE, 4);
    pub const EAU: Uuid = of_profitability(FIXED_CHARGE, 5);
    pub const ABONNEMENTS: Uuid = of_profitability(FIXED_CHARGE, 6);
    pub const BANQUE: Uuid = of_profitability(FIXED_CHARGE, 7);
}

/// The appliances.
pub mod appliance_id {
    use super::{APPLIANCE, of_profitability};
    use uuid::Uuid;

    pub const FOUR_VENTILE: Uuid = of_profitability(APPLIANCE, 1);
    pub const PLAQUE_A_INDUCTION: Uuid = of_profitability(APPLIANCE, 2);
    pub const BATTEUR_MELANGEUR: Uuid = of_profitability(APPLIANCE, 3);
    pub const CELLULE_DE_REFROIDISSEMENT: Uuid = of_profitability(APPLIANCE, 4);
    pub const BOUILLOIRE: Uuid = of_profitability(APPLIANCE, 5);
}

/// The channels.
pub mod channel_id {
    use super::{CHANNEL, of_profitability};
    use uuid::Uuid;

    pub const SALON_DE_THE: Uuid = of_profitability(CHANNEL, 1);
    pub const COMMANDE: Uuid = of_profitability(CHANNEL, 2);
    pub const MARCHE: Uuid = of_profitability(CHANNEL, 3);
    pub const EVENEMENT: Uuid = of_profitability(CHANNEL, 4);
}

/// The identifier of an amount of a fixed charge, by its count.
pub const fn fixed_charge_amount_id(count: u128) -> Uuid {
    of_profitability(FIXED_CHARGE_AMOUNT, count)
}

/// The identifier of a target hourly rate, by its count.
pub const fn target_hourly_rate_id(count: u128) -> Uuid {
    of_profitability(TARGET_HOURLY_RATE, count)
}

/// The identifier of production hours, by their count.
pub const fn production_hours_id(count: u128) -> Uuid {
    of_profitability(PRODUCTION_HOURS, count)
}

/// The identifier of a price of the kWh, by its count.
pub const fn kwh_price_id(count: u128) -> Uuid {
    of_profitability(KWH_PRICE, count)
}

/// The identifier of a sale, by its count.
pub const fn sale_id(count: u128) -> Uuid {
    of_profitability(SALE, count)
}

/// The identifier of a packaging, by its count.
pub const fn packaging_id(count: u128) -> Uuid {
    of_profitability(PACKAGING, count)
}

/// The forecast and its objects, each by its count in its kind.
pub mod forecast_id {
    use super::{
        AID, BASKET_LINE, CHARGE_CHANGE, FORECAST_CHARGE, FORECAST_SALE, INVESTMENT, LOAN,
        MARKET_PIECES, SCENARIO, SCENARIO_CHANGE, STAFF, THE_FORECAST, of_the_forecast,
    };
    use uuid::Uuid;

    pub const FORECAST: Uuid = of_the_forecast(THE_FORECAST, 1);

    pub const fn sale(count: u128) -> Uuid {
        of_the_forecast(FORECAST_SALE, count)
    }

    pub const fn basket_line(count: u128) -> Uuid {
        of_the_forecast(BASKET_LINE, count)
    }

    pub const fn market_pieces(count: u128) -> Uuid {
        of_the_forecast(MARKET_PIECES, count)
    }

    pub const fn charge(count: u128) -> Uuid {
        of_the_forecast(FORECAST_CHARGE, count)
    }

    pub const fn charge_change(count: u128) -> Uuid {
        of_the_forecast(CHARGE_CHANGE, count)
    }

    pub const fn staff(count: u128) -> Uuid {
        of_the_forecast(STAFF, count)
    }

    pub const fn investment(count: u128) -> Uuid {
        of_the_forecast(INVESTMENT, count)
    }

    pub const fn loan(count: u128) -> Uuid {
        of_the_forecast(LOAN, count)
    }

    pub const fn aid(count: u128) -> Uuid {
        of_the_forecast(AID, count)
    }

    pub const fn scenario(count: u128) -> Uuid {
        of_the_forecast(SCENARIO, count)
    }

    pub const fn scenario_change(count: u128) -> Uuid {
        of_the_forecast(SCENARIO_CHANGE, count)
    }
}
