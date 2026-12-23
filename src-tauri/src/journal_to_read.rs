//! What the journal is read with, from the public entries of the contexts whose objects it tells:
//! the one place where the kinds of objects of every context meet for their names.

use comptoir_forecast::{
    CHARGE_OBJECT_KIND as FORECAST_CHARGE_OBJECT_KIND, FINANCING_OBJECT_KIND, FORECAST_OBJECT_KIND,
    INVESTMENT_OBJECT_KIND, SALE_OBJECT_KIND as FORECAST_SALE_OBJECT_KIND, SCENARIO_OBJECT_KIND,
    STAFF_MEMBER_OBJECT_KIND,
};
use comptoir_journal::{KindNaming, ObjectNaming, ObjectNamings, Reference, ToldReference};
use comptoir_profitability::{
    APPLIANCE_OBJECT_KIND, CHANNEL_OBJECT_KIND, FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    FIXED_CHARGE_OBJECT_KIND, KWH_PRICE_OBJECT_KIND, PRODUCTION_HOURS_OBJECT_KIND,
    SALE_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND, TARGET_HOURLY_RATE_OBJECT_KIND,
    VENUE_OBJECT_KIND,
};
use comptoir_purchasing::{
    ARTICLE_OBJECT_KIND, INVOICE_OBJECT_KIND, OFFER_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND,
    SUPPLIER_OBJECT_KIND, VARIANT_OBJECT_KIND,
};
use comptoir_recipes::{
    CATEGORY_OBJECT_KIND, COMPONENT_OBJECT_KIND, RECIPE_OBJECT_KIND, STEP_OBJECT_KIND,
};
use comptoir_requests::REQUEST_OBJECT_KIND;

/// Each kind a request deletes or removes an object of, by the word its `objectKind` holds, which
/// is the kind itself (CPT-16.11).
const DELETED_BY_A_REQUEST: [(&str, &str); 23] = [
    (ARTICLE_OBJECT_KIND, ARTICLE_OBJECT_KIND),
    (VARIANT_OBJECT_KIND, VARIANT_OBJECT_KIND),
    (OFFER_OBJECT_KIND, OFFER_OBJECT_KIND),
    (PURCHASE_PRICE_OBJECT_KIND, PURCHASE_PRICE_OBJECT_KIND),
    (SUPPLIER_OBJECT_KIND, SUPPLIER_OBJECT_KIND),
    (RECIPE_OBJECT_KIND, RECIPE_OBJECT_KIND),
    (COMPONENT_OBJECT_KIND, COMPONENT_OBJECT_KIND),
    (STEP_OBJECT_KIND, STEP_OBJECT_KIND),
    (FIXED_CHARGE_OBJECT_KIND, FIXED_CHARGE_OBJECT_KIND),
    (
        FIXED_CHARGE_AMOUNT_OBJECT_KIND,
        FIXED_CHARGE_AMOUNT_OBJECT_KIND,
    ),
    (
        TARGET_HOURLY_RATE_OBJECT_KIND,
        TARGET_HOURLY_RATE_OBJECT_KIND,
    ),
    (PRODUCTION_HOURS_OBJECT_KIND, PRODUCTION_HOURS_OBJECT_KIND),
    (KWH_PRICE_OBJECT_KIND, KWH_PRICE_OBJECT_KIND),
    (SALE_OBJECT_KIND, SALE_OBJECT_KIND),
    (SALE_PACKAGING_OBJECT_KIND, SALE_PACKAGING_OBJECT_KIND),
    (CHANNEL_OBJECT_KIND, CHANNEL_OBJECT_KIND),
    (APPLIANCE_OBJECT_KIND, APPLIANCE_OBJECT_KIND),
    // The objects of the forecast an assistant asks to delete (CPT-27.34); a change removed from a
    // charge or a scenario has no entry of its own, and its request is named by its owner.
    (FORECAST_SALE_OBJECT_KIND, FORECAST_SALE_OBJECT_KIND),
    (FORECAST_CHARGE_OBJECT_KIND, FORECAST_CHARGE_OBJECT_KIND),
    (STAFF_MEMBER_OBJECT_KIND, STAFF_MEMBER_OBJECT_KIND),
    (INVESTMENT_OBJECT_KIND, INVESTMENT_OBJECT_KIND),
    (FINANCING_OBJECT_KIND, FINANCING_OBJECT_KIND),
    (SCENARIO_OBJECT_KIND, SCENARIO_OBJECT_KIND),
];

/// How each kind of object an entry tells is named, as it was at the entry. An object with a name
/// of its own is named by it (the venue by its name, once it has one, a fixed charge and an
/// appliance and a channel by their names), a dated value of a setting of the work or of the price
/// of the kWh by its day; the others by the objects they belong to or are made of: an amount of a
/// fixed charge by its charge, an offer by its article and its supplier, then by the article it
/// left when the entry moved it (CPT-15.11), a variant by its article,
/// its own name said by its detail, a purchase price by the offer it is a price of (so by the same
/// two), a component by its recipe and its article or nested recipe, then by the article it named
/// before when the entry pointed it at another (CPT-15.11), a step by its recipe, then by the
/// appliance of the venue it uses after the entry and the one it used before (CPT-11.10), a sale
/// by its channel and its product, a recipe or an article as its `productKind` tells, and a
/// packaging by its sale (so by the same two) and its article; a request by what it asks of: the
/// article a merge merges, then the one it keeps, the supplier of prices, the object a deletion
/// deletes, by the kind its `objectKind` tells (CPT-16.11). The
/// pack of an offer and the date of a price are not part of a name: an entry of a price holds its
/// date and its amount among its fields, and those of an offer its pack. The fields are named as
/// the contexts journal them (`Journaled`); a new journaled kind adds its naming here, and
/// `tests/journal_namings.rs` names its entries through the context.
pub const OBJECT_NAMINGS: ObjectNamings = ObjectNamings(&[
    // The forecast by its first month, which nothing says: a station keeps one; a sale of the
    // forecast by its name (CPT-27.21).
    KindNaming {
        kind: FORECAST_OBJECT_KIND,
        naming: ObjectNaming::ItsField("firstMonth"),
    },
    KindNaming {
        kind: FORECAST_SALE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    // A charge and a person of the staff of the forecast by their names (CPT-27.22).
    KindNaming {
        kind: FORECAST_CHARGE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: STAFF_MEMBER_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    // An investment, a loan and an aid of the forecast by their names (CPT-27.32).
    KindNaming {
        kind: INVESTMENT_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: FINANCING_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    // A scenario of the forecast by its name (CPT-27.24).
    KindNaming {
        kind: SCENARIO_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: ARTICLE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    // Every entry of an invoice tells its number (CPT-29.12).
    KindNaming {
        kind: INVOICE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("number"),
    },
    KindNaming {
        kind: SUPPLIER_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: OFFER_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersToThenThoseItLeft(&[
            Reference {
                field: "articleId",
                kind: ARTICLE_OBJECT_KIND,
            },
            Reference {
                field: "supplierId",
                kind: SUPPLIER_OBJECT_KIND,
            },
        ]),
    },
    KindNaming {
        kind: VARIANT_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "articleId",
            kind: ARTICLE_OBJECT_KIND,
        }]),
    },
    KindNaming {
        kind: PURCHASE_PRICE_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "offerId",
            kind: OFFER_OBJECT_KIND,
        }]),
    },
    KindNaming {
        kind: RECIPE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: COMPONENT_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersToThenThoseItLeft(&[
            Reference {
                field: "recipeId",
                kind: RECIPE_OBJECT_KIND,
            },
            Reference {
                field: "articleId",
                kind: ARTICLE_OBJECT_KIND,
            },
            Reference {
                field: "nestedRecipeId",
                kind: RECIPE_OBJECT_KIND,
            },
        ]),
    },
    KindNaming {
        kind: STEP_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersToThenBeforeAndAfter(
            &[Reference {
                field: "recipeId",
                kind: RECIPE_OBJECT_KIND,
            }],
            &[Reference {
                field: "applianceId",
                kind: APPLIANCE_OBJECT_KIND,
            }],
        ),
    },
    KindNaming {
        kind: CATEGORY_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: VENUE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: FIXED_CHARGE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: FIXED_CHARGE_AMOUNT_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[Reference {
            field: "chargeId",
            kind: FIXED_CHARGE_OBJECT_KIND,
        }]),
    },
    KindNaming {
        kind: TARGET_HOURLY_RATE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("date"),
    },
    KindNaming {
        kind: PRODUCTION_HOURS_OBJECT_KIND,
        naming: ObjectNaming::ItsField("date"),
    },
    KindNaming {
        kind: APPLIANCE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: KWH_PRICE_OBJECT_KIND,
        naming: ObjectNaming::ItsField("date"),
    },
    KindNaming {
        kind: CHANNEL_OBJECT_KIND,
        naming: ObjectNaming::ItsField("name"),
    },
    KindNaming {
        kind: SALE_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersToThenOfAToldKind(
            &[Reference {
                field: "channelId",
                kind: CHANNEL_OBJECT_KIND,
            }],
            ToldReference {
                field: "productId",
                kind_field: "productKind",
                kinds: &[
                    ("recipe", RECIPE_OBJECT_KIND),
                    ("article", ARTICLE_OBJECT_KIND),
                ],
            },
        ),
    },
    KindNaming {
        kind: SALE_PACKAGING_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersTo(&[
            Reference {
                field: "saleId",
                kind: SALE_OBJECT_KIND,
            },
            Reference {
                field: "articleId",
                kind: ARTICLE_OBJECT_KIND,
            },
        ]),
    },
    KindNaming {
        kind: REQUEST_OBJECT_KIND,
        naming: ObjectNaming::TheObjectsItRefersToThenOfAToldKind(
            &[
                Reference {
                    field: "mergedArticleId",
                    kind: ARTICLE_OBJECT_KIND,
                },
                Reference {
                    field: "keptArticleId",
                    kind: ARTICLE_OBJECT_KIND,
                },
                Reference {
                    field: "supplierId",
                    kind: SUPPLIER_OBJECT_KIND,
                },
                Reference {
                    field: "articleId",
                    kind: ARTICLE_OBJECT_KIND,
                },
            ],
            ToldReference {
                field: "objectId",
                kind_field: "objectKind",
                kinds: &DELETED_BY_A_REQUEST,
            },
        ),
    },
]);
