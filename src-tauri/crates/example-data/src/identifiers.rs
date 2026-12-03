//! The identifiers of the example data: fixed UUIDs, so that the journeys and the loading command
//! name an object of the set the same way on every run. The first digit says what the object is (1
//! a supplier, 2 an article, 3 an offer, 4 a purchase price, 5 a category, 6 a recipe, 7 a
//! component, 8 a step) and the last twelve count, written in decimal digits:
//! `70000000-0000-4000-8000-000000000105` is the fifth component of the first recipe.

use uuid::Uuid;

const SUPPLIER: u128 = 1;
const ARTICLE: u128 = 2;
const OFFER: u128 = 3;
const PURCHASE_PRICE: u128 = 4;
const CATEGORY: u128 = 5;
const RECIPE: u128 = 6;
const COMPONENT: u128 = 7;
const STEP: u128 = 8;
/// A recipe counts its components and its steps from 1 to 99.
const PLACES_IN_A_RECIPE: u128 = 100;

/// The place of the first digit, the kind, in the 128 bits of a UUID.
const KIND_AT: u32 = 124;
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
}

/// The identifier of a purchase price, by its count.
pub const fn purchase_price_id(count: u128) -> Uuid {
    identifier(PURCHASE_PRICE, count)
}

/// The identifier of a component, by the count of its recipe and its place in it, from 1.
pub const fn component_id(recipe: u128, position: u128) -> Uuid {
    identifier(COMPONENT, recipe * PLACES_IN_A_RECIPE + position)
}

/// The identifier of a step, by the count of its recipe and its place in it, from 1.
pub const fn step_id(recipe: u128, position: u128) -> Uuid {
    identifier(STEP, recipe * PLACES_IN_A_RECIPE + position)
}
