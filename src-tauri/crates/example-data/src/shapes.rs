//! The shapes of the example data: plain data, valid by the rules of the domain, which the loading
//! command gives to the use cases of the contexts. A closed list of a context is written here as
//! the keys the context gives it, for this crate lists the kernel and no context.

use comptoir_kernel::{Amount, CalendarDay, Quantity, Ratio, Unit};
use uuid::Uuid;

/// What an article is bought for: the keys of the article types of Purchasing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleArticleType {
    Ingredient,
    Packaging,
    ResoldAsItIs,
}

impl ExampleArticleType {
    /// The key Purchasing gives the type: `ingredient`, `packaging`, `resold_as_it_is`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Ingredient => "ingredient",
            Self::Packaging => "packaging",
            Self::ResoldAsItIs => "resold_as_it_is",
        }
    }
}

/// The colour of a category: the keys of the category colours of Recipes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleCategoryColour {
    Amber,
    Gold,
    Copper,
    Rose,
    Lavender,
    Green,
}

impl ExampleCategoryColour {
    pub fn key(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Gold => "gold",
            Self::Copper => "copper",
            Self::Rose => "rose",
            Self::Lavender => "lavender",
            Self::Green => "green",
        }
    }
}

/// The icon of a category: the keys of the category icons of Recipes, names in Lucide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleCategoryIcon {
    CakeSlice,
    Cookie,
    Citrus,
    Croissant,
    Layers,
    TasseThe,
}

impl ExampleCategoryIcon {
    pub fn key(self) -> &'static str {
        match self {
            Self::CakeSlice => "cake-slice",
            Self::Cookie => "cookie",
            Self::Citrus => "citrus",
            Self::Croissant => "croissant",
            Self::Layers => "layers",
            Self::TasseThe => "tasse-the",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleVenue {
    /// Its name, which the loader gives the venue the core made.
    pub name: &'static str,
    /// Its time zone, an IANA name, which says what day it is at the venue. The loader leaves the
    /// venue in the zone the core made it in.
    pub time_zone: &'static str,
    /// The key of its logo in the catalogue of the icons, which the loader gives it with its name.
    pub logo: &'static str,
    /// The key of its colour in the set, which the loader gives it with its name.
    pub colour: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleSupplier {
    pub id: Uuid,
    pub name: &'static str,
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleArticle {
    pub id: Uuid,
    pub name: &'static str,
    pub r#type: ExampleArticleType,
    /// The unit the article is dosed in.
    pub unit: Unit,
    /// What a piece of it weighs, which converts a quantity in pieces into grams.
    pub piece_weight: Option<Quantity>,
    /// Its allergens and its traces: none while they are not typed, and always for a packaging,
    /// which holds none (AL, choice 1).
    pub allergens: Option<ExampleAllergens>,
    /// Its nutrition values per 100 g and where they come from: none while they are not typed, and
    /// always for a packaging.
    pub nutrition: Option<ExampleNutrition>,
    /// Its name on the label, the words to emphasise between single asterisks, a compound
    /// article's own list in it (AL, choice 5): none for its name.
    pub label_name: Option<&'static str>,
}

/// One of the fourteen allergens of Annex II of Regulation (EU) 1169/2011, in its order: the keys
/// the allergens of Purchasing take (CPT-26.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExampleAllergen {
    Gluten,
    Crustaceans,
    Eggs,
    Fish,
    Peanuts,
    Soybeans,
    Milk,
    Nuts,
    Celery,
    Mustard,
    Sesame,
    Sulphites,
    Lupin,
    Molluscs,
}

impl ExampleAllergen {
    /// The fourteen, in the order of Annex II.
    pub const ALL: [Self; 14] = [
        Self::Gluten,
        Self::Crustaceans,
        Self::Eggs,
        Self::Fish,
        Self::Peanuts,
        Self::Soybeans,
        Self::Milk,
        Self::Nuts,
        Self::Celery,
        Self::Mustard,
        Self::Sesame,
        Self::Sulphites,
        Self::Lupin,
        Self::Molluscs,
    ];

    /// The key Purchasing gives the allergen: `gluten`, `eggs`, `milk`, `nuts`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Gluten => "gluten",
            Self::Crustaceans => "crustaceans",
            Self::Eggs => "eggs",
            Self::Fish => "fish",
            Self::Peanuts => "peanuts",
            Self::Soybeans => "soybeans",
            Self::Milk => "milk",
            Self::Nuts => "nuts",
            Self::Celery => "celery",
            Self::Mustard => "mustard",
            Self::Sesame => "sesame",
            Self::Sulphites => "sulphites",
            Self::Lupin => "lupin",
            Self::Molluscs => "molluscs",
        }
    }

    /// Its name as the screens and the papers write it, by the words of Annex II: `Œufs`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Gluten => "Gluten",
            Self::Crustaceans => "Crustacés",
            Self::Eggs => "Œufs",
            Self::Fish => "Poissons",
            Self::Peanuts => "Arachides",
            Self::Soybeans => "Soja",
            Self::Milk => "Lait",
            Self::Nuts => "Fruits à coque",
            Self::Celery => "Céleri",
            Self::Mustard => "Moutarde",
            Self::Sesame => "Sésame",
            Self::Sulphites => "Sulfites",
            Self::Lupin => "Lupin",
            Self::Molluscs => "Mollusques",
        }
    }
}

/// The allergens of an article once typed: those it contains and its traces, the "peut contenir"
/// its supplier prints, each in the order of Annex II, an allergen contained never also a trace.
/// Both empty: it contains none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleAllergens {
    pub contained: Vec<ExampleAllergen>,
    pub traces: Vec<ExampleAllergen>,
    /// For an article containing gluten, the cereals that bring it, in the order of Annex II.
    pub cereals: Vec<ExampleCereal>,
    /// For an article containing nuts, which nuts, in the order of Annex II.
    pub nuts: Vec<ExampleNut>,
}

/// A cereal containing gluten, as point 1 of Annex II lists them (decided by Bram on 2026-12-24):
/// the poster and the window labels print "Gluten (blé)".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExampleCereal {
    Wheat,
    Rye,
    Barley,
    Oats,
    Spelt,
    Kamut,
}

impl ExampleCereal {
    pub fn key(self) -> &'static str {
        match self {
            Self::Wheat => "wheat",
            Self::Rye => "rye",
            Self::Barley => "barley",
            Self::Oats => "oats",
            Self::Spelt => "spelt",
            Self::Kamut => "kamut",
        }
    }

    /// Its name as the papers print it: `blé`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Wheat => "blé",
            Self::Rye => "seigle",
            Self::Barley => "orge",
            Self::Oats => "avoine",
            Self::Spelt => "épeautre",
            Self::Kamut => "kamut",
        }
    }
}

/// A nut, as point 8 of Annex II lists them (decided by Bram on 2026-12-24): the poster and the
/// window labels print "Fruits à coque (noisettes)".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExampleNut {
    Almonds,
    Hazelnuts,
    Walnuts,
    Cashews,
    Pecans,
    BrazilNuts,
    Pistachios,
    Macadamia,
}

impl ExampleNut {
    pub fn key(self) -> &'static str {
        match self {
            Self::Almonds => "almonds",
            Self::Hazelnuts => "hazelnuts",
            Self::Walnuts => "walnuts",
            Self::Cashews => "cashews",
            Self::Pecans => "pecans",
            Self::BrazilNuts => "brazil_nuts",
            Self::Pistachios => "pistachios",
            Self::Macadamia => "macadamia",
        }
    }

    /// Its name as the papers print it: `noisettes`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Almonds => "amandes",
            Self::Hazelnuts => "noisettes",
            Self::Walnuts => "noix",
            Self::Cashews => "cajou",
            Self::Pecans => "pécan",
            Self::BrazilNuts => "Brésil",
            Self::Pistachios => "pistaches",
            Self::Macadamia => "macadamia",
        }
    }
}

/// Where the values of an article come from: the keys of the values sources of Purchasing
/// (CPT-26.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleValuesSource {
    SupplierLabel,
    SupplierSheet,
    ReferenceTable,
    Estimated,
}

impl ExampleValuesSource {
    /// The key Purchasing gives the source: `supplier_label`, `supplier_sheet`, `reference_table`
    /// or `estimated`.
    pub fn key(self) -> &'static str {
        match self {
            Self::SupplierLabel => "supplier_label",
            Self::SupplierSheet => "supplier_sheet",
            Self::ReferenceTable => "reference_table",
            Self::Estimated => "estimated",
        }
    }
}

/// The nutrition values of an article per 100 g, in the order of the declaration of article 30(1)
/// of Regulation (EU) 1169/2011, typed together, and where they come from. The energy, in kcal,
/// serves the article alone: a recipe's is calculated from its fat, carbohydrate and protein
/// (AL, choice 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleNutrition {
    /// In kcal.
    pub energy: Ratio,
    /// In grams, as each value below.
    pub fat: Ratio,
    pub saturates: Ratio,
    pub carbohydrate: Ratio,
    pub sugars: Ratio,
    pub protein: Ratio,
    pub salt: Ratio,
    pub source: ExampleValuesSource,
    /// The day they were typed.
    pub date: CalendarDay,
    /// For a supplier's label or sheet, the preferred offer of the article that day, which names
    /// its supplier and its pack; none for an article without an offer.
    pub offer_id: Option<Uuid>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleOffer {
    pub id: Uuid,
    pub article_id: Uuid,
    pub supplier_id: Uuid,
    pub pack_size: Quantity,
    pub pack_name: &'static str,
    pub is_preferred: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamplePurchasePrice {
    pub id: Uuid,
    pub offer_id: Uuid,
    /// The day the price counts from.
    pub date: CalendarDay,
    /// The amount of the pack, excluding tax.
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleCategory {
    pub id: Uuid,
    pub name: &'static str,
    pub colour: ExampleCategoryColour,
    pub icon: ExampleCategoryIcon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleIngredient {
    pub id: Uuid,
    pub article_id: Uuid,
    pub quantity: Quantity,
    pub note: Option<&'static str>,
    /// The loss, a percentage of what is bought: 60 for 60 %.
    pub loss: Option<Ratio>,
    /// Whether it is offered on demand, out of the cost (the milk of a tea).
    pub on_demand: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleNestedRecipe {
    pub id: Uuid,
    pub nested_recipe_id: Uuid,
    pub quantity: Quantity,
}

/// A component: an ingredient, or a nested recipe. Its kind is the key of the component kinds of
/// Recipes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExampleComponent {
    Ingredient(ExampleIngredient),
    Recipe(ExampleNestedRecipe),
}

impl ExampleComponent {
    /// The key Recipes gives the kind of the component: `ingredient` or `recipe`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Ingredient(_) => "ingredient",
            Self::Recipe(_) => "recipe",
        }
    }

    pub fn id(&self) -> Uuid {
        match self {
            Self::Ingredient(ingredient) => ingredient.id,
            Self::Recipe(nested) => nested.id,
        }
    }

    pub fn quantity(&self) -> &Quantity {
        match self {
            Self::Ingredient(ingredient) => &ingredient.quantity,
            Self::Recipe(nested) => &nested.quantity,
        }
    }
}

/// A step, its times in whole minutes, as a person types them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleStep {
    pub id: Uuid,
    pub text: &'static str,
    pub working_time: Option<i64>,
    pub appliance: Option<&'static str>,
    pub appliance_time: Option<i64>,
    pub resting_time: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleYield {
    pub quantity: Quantity,
    /// What a piece is called, for a yield in pieces.
    pub noun: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleRecipe {
    pub id: Uuid,
    pub name: &'static str,
    pub category_id: Uuid,
    pub r#yield: ExampleYield,
    /// The key of its icon in the catalogue of the icons; none for the one its name suggests.
    pub icon: Option<&'static str>,
    /// For a yield in pieces, what one piece weighs after baking, or the whole cake, weighed once:
    /// none until it is weighed (CPT-26.18).
    pub piece_weight_after_baking: Option<Quantity>,
    /// Whether it is marked without nutrition values, a drink whose values as sold cannot be drawn
    /// from its components: it then gives its allergens alone (AL, choice 16).
    pub without_nutrition_values: bool,
    /// In the order of the recipe.
    pub components: Vec<ExampleComponent>,
    /// In the order of the recipe.
    pub steps: Vec<ExampleStep>,
}

/// The period of an amount of a fixed charge: the keys of the charge periods of Profitability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleChargePeriod {
    Month,
    Year,
}

impl ExampleChargePeriod {
    /// The key Profitability gives the period: `month` or `year`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Month => "month",
            Self::Year => "year",
        }
    }
}

/// An amount of a fixed charge, excluding tax, from the day it applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleFixedChargeAmount {
    pub id: Uuid,
    pub date: CalendarDay,
    pub amount: Amount,
    pub period: ExampleChargePeriod,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleFixedCharge {
    pub id: Uuid,
    pub name: &'static str,
    /// In the order of their days: the first is the one the charge is created with.
    pub amounts: Vec<ExampleFixedChargeAmount>,
}

/// The target hourly rate from a day, excluding tax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleTargetHourlyRate {
    pub id: Uuid,
    pub date: CalendarDay,
    pub amount: Amount,
}

/// The production hours from a day: the hours per week and the weeks worked per year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleProductionHours {
    pub id: Uuid,
    pub date: CalendarDay,
    pub hours_per_week: Ratio,
    pub weeks_per_year: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleAppliance {
    pub id: Uuid,
    pub name: &'static str,
    /// The rated power, in kW.
    pub power: Ratio,
    /// The utilisation, in percent: 60 for 60 %.
    pub utilisation: Ratio,
}

/// The price of a kWh from a day, excluding tax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleKwhPrice {
    pub id: Uuid,
    pub date: CalendarDay,
    pub amount: Amount,
}

/// A channel and its settings, each none until it is typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleChannel {
    pub id: Uuid,
    pub name: &'static str,
    /// In percent: 5,5 for 5,5 %.
    pub default_vat_rate: Option<Ratio>,
    /// Excluding tax.
    pub flat_amount_per_piece: Option<Amount>,
    /// In percent: 35 for 35 %.
    pub target_margin_rate: Option<Ratio>,
}

/// What is sold on a channel: a recipe whose yield is in pieces, or an article resold as it is.
/// Its kind is the key of the kinds of product of Profitability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleProduct {
    Recipe(Uuid),
    Article(Uuid),
}

impl ExampleProduct {
    /// The key Profitability gives the kind of the product: `recipe` or `article`.
    pub fn kind(self) -> &'static str {
        match self {
            Self::Recipe(_) => "recipe",
            Self::Article(_) => "article",
        }
    }

    /// The identifier of the recipe or of the article.
    pub fn id(self) -> Uuid {
        match self {
            Self::Recipe(id) | Self::Article(id) => id,
        }
    }
}

/// An article of the type packaging and the quantity of it a piece sold takes, in its unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExamplePackaging {
    pub id: Uuid,
    pub article_id: Uuid,
    pub quantity_per_piece: Ratio,
}

/// A product sold on a channel at a price including tax, at its own VAT rate or else the channel's,
/// with its packaging there in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleSale {
    pub id: Uuid,
    pub channel_id: Uuid,
    pub product: ExampleProduct,
    pub price: Amount,
    /// In percent, 10 for 10 %; none for the default rate of the channel.
    pub vat_rate: Option<Ratio>,
    pub packaging: Vec<ExamplePackaging>,
}

/// A rate of VAT on an invoice and the VAT it charges at that rate, on the sum of its lines at it,
/// rounded to the cent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleVatAtRate {
    /// In percent: 5,5 for 5,5 %.
    pub rate: Ratio,
    pub amount: Amount,
}

/// What a line of an invoice recorded is linked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleInvoiceLineLink {
    /// An offer, and the price of that offer dated the invoice's day, which the line gives: its
    /// recording changed the offer's price or started it.
    Gives {
        offer_id: Uuid,
        purchase_price_id: Uuid,
    },
    /// An offer, and its price on the invoice's day, dated earlier, which the line's price matches:
    /// its recording wrote no price.
    Matches {
        offer_id: Uuid,
        purchase_price_id: Uuid,
    },
    /// Left: no article, counted in the invoice's totals alone.
    Left,
}

/// A line of an invoice recorded, as the invoice prints it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleInvoiceLine {
    pub id: Uuid,
    /// The label as printed.
    pub label: &'static str,
    /// The count of packs.
    pub quantity: u32,
    /// The pack as printed, that of the offer the line is linked to; none for a line left.
    pub pack_name: Option<&'static str>,
    /// Excluding VAT.
    pub unit_price: Amount,
    /// In percent: 5,5 for 5,5 %.
    pub vat_rate: Ratio,
    /// The quantity times the unit price, excluding VAT.
    pub amount: Amount,
    pub link: ExampleInvoiceLineLink,
}

/// A supplier invoice recorded: its lines, each at the price the set has for its offer on its day,
/// and its totals as it prints them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleInvoice {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub number: &'static str,
    pub date: CalendarDay,
    /// The name of its file, a PDF of the folder `invoices` beside this crate's sources.
    pub file_name: &'static str,
    pub lines: Vec<ExampleInvoiceLine>,
    /// The sum of its lines.
    pub amount_excluding_vat: Amount,
    /// In the order the rates first come on its lines.
    pub vat: Vec<ExampleVatAtRate>,
    pub amount_including_vat: Amount,
}

impl ExampleInvoice {
    /// The prices the invoice gives, in the order of its lines.
    pub fn prices_given(&self) -> Vec<Uuid> {
        self.lines
            .iter()
            .filter_map(|line| match line.link {
                ExampleInvoiceLineLink::Gives {
                    purchase_price_id, ..
                } => Some(purchase_price_id),
                ExampleInvoiceLineLink::Matches { .. } | ExampleInvoiceLineLink::Left => None,
            })
            .collect()
    }
}

/// A line of an invoice as a reading answers it, each figure as written, without its unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleLineAsRead {
    /// The label as printed.
    pub label: &'static str,
    /// `10`.
    pub quantity: &'static str,
    /// The pack as printed, `plaque`; none when the line prints none.
    pub pack_name: Option<&'static str>,
    /// Excluding VAT: `9,60`.
    pub unit_price: &'static str,
    /// Excluding VAT: `96,00`.
    pub amount: &'static str,
    /// In percent: `5,5`.
    pub vat_rate: &'static str,
    /// The article of the set the reading proposes, by its name; none when it proposes none.
    pub article_proposed: Option<&'static str>,
    /// What the reading proposes to create of the line, each part as printed.
    pub proposal: ExampleProposal,
}

/// What a reading proposes to create of a line, each part a text as the reading writes it, empty
/// when it gives none (decisions.md, "The article a line proposes").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExampleProposal {
    /// `article`, `charge` or `discount`.
    pub kind: &'static str,
    pub name: &'static str,
    /// `ingredient`, `packaging`, `resold_as_it_is`, or empty.
    pub article_type: &'static str,
    /// `gram`, `piece` or `litre`.
    pub dosed_in: &'static str,
    pub pack_count: &'static str,
    pub pack_size: &'static str,
    /// `g`, `kg`, `ml`, `cl`, `dl`, `l` or `piece`.
    pub pack_unit: &'static str,
    pub pack_name: &'static str,
    pub reference: &'static str,
}

/// An invoice as a reading answers it: what the file shows, as written, and what the reading
/// proposes of the set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleInvoiceAsRead {
    /// Whether the file shows an invoice.
    pub is_an_invoice: bool,
    /// The supplier as the invoice writes it.
    pub supplier_written: &'static str,
    /// The supplier of the set the reading proposes, by its name.
    pub supplier_proposed: Option<&'static str>,
    pub number: &'static str,
    /// As written: `28/11/2026`.
    pub date: &'static str,
    /// Each total as written, without its unit: `126,10`.
    pub amount_excluding_vat: &'static str,
    pub vat: &'static str,
    pub amount_including_vat: &'static str,
    pub lines: Vec<ExampleLineAsRead>,
}

/// An invoice to read: its file, which a person or a journey drops, and what its reading answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleInvoiceToRead {
    /// The name of its file, a PDF of the folder `invoices` beside this crate's sources.
    pub file_name: &'static str,
    pub as_read: ExampleInvoiceAsRead,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleData {
    pub venue: ExampleVenue,
    /// The day the figures of the set are those of the mockups: a price dated later waits.
    pub today: CalendarDay,
    pub suppliers: Vec<ExampleSupplier>,
    pub articles: Vec<ExampleArticle>,
    pub offers: Vec<ExampleOffer>,
    pub purchase_prices: Vec<ExamplePurchasePrice>,
    /// In their order on the list of recipes.
    pub categories: Vec<ExampleCategory>,
    /// A recipe comes after every recipe it holds.
    pub recipes: Vec<ExampleRecipe>,
    pub fixed_charges: Vec<ExampleFixedCharge>,
    pub target_hourly_rates: Vec<ExampleTargetHourlyRate>,
    pub production_hours: Vec<ExampleProductionHours>,
    /// Written before the recipes, whose steps name them.
    pub appliances: Vec<ExampleAppliance>,
    pub kwh_prices: Vec<ExampleKwhPrice>,
    /// In the order they are created, which is the order they are read in.
    pub channels: Vec<ExampleChannel>,
    pub sales: Vec<ExampleSale>,
    /// The invoices recorded, by their day, then by their supplier's place in the set; each gives
    /// the prices it changes or starts.
    pub invoices: Vec<ExampleInvoice>,
    /// The invoice to read, which no loader records: a person or a journey drops its file.
    pub invoice_to_read: ExampleInvoiceToRead,
    /// The forecast of the venue over three years, built on the products of the set (M4).
    pub forecast: ExampleForecast,
}

/// A label a recording of the set confirms for its supplier: the first line of that supplier
/// printing it, in the order the invoices are recorded, confirms it and names it
/// (`label_confirmed_id`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleLabelConfirmed {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub label: &'static str,
    /// The line that confirms it.
    pub line_id: Uuid,
}

impl ExampleData {
    /// The labels the recordings of the invoices confirm, in the order they are confirmed: each
    /// invoice in its order, each line in its order. A line linked to an offer and a line left
    /// both confirm their label.
    pub fn labels_confirmed(&self) -> Vec<ExampleLabelConfirmed> {
        let mut confirmed: Vec<ExampleLabelConfirmed> = Vec::new();
        for invoice in &self.invoices {
            for line in &invoice.lines {
                let known = confirmed.iter().any(|label| {
                    label.supplier_id == invoice.supplier_id && label.label == line.label
                });
                if !known {
                    confirmed.push(ExampleLabelConfirmed {
                        id: crate::identifiers::label_confirmed_id(line.id),
                        supplier_id: invoice.supplier_id,
                        label: line.label,
                        line_id: line.id,
                    });
                }
            }
        }
        confirmed
    }
}

/// A month of the calendar: its year and its number, 1 for January.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExampleMonth {
    pub year: i32,
    pub month: u32,
}

/// Where an assumption of the forecast comes from: the keys of the assumption sources of Forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleSource {
    Measured,
    Contract,
    Quote,
    Survey,
    Estimated,
    ToEstimate,
}

impl ExampleSource {
    /// The key Forecast gives the source: `measured`, `contract`, `quote`, `survey`, `estimated`
    /// or `to_estimate`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Measured => "measured",
            Self::Contract => "contract",
            Self::Quote => "quote",
            Self::Survey => "survey",
            Self::Estimated => "estimated",
            Self::ToEstimate => "to_estimate",
        }
    }
}

/// What the contributions are worked out on: the keys of the contribution bases of Forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleContributionBase {
    /// The turnover: the contributions of a month are its turnover at the rate.
    Turnover,
    /// The result before contributions, worked out on the year.
    Result,
}

impl ExampleContributionBase {
    /// The key Forecast gives the base: `turnover` or `result`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Turnover => "turnover",
            Self::Result => "result",
        }
    }
}

/// The settings of the forecast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleForecastSettings {
    pub first_month: ExampleMonth,
    /// In percent: 13 for 13 %.
    pub contribution_rate: Ratio,
    pub contribution_base: ExampleContributionBase,
    /// The net pay aimed for, each month.
    pub net_pay_aimed_for: Amount,
    /// The person's hours of each month of the first year, typed month by month.
    pub hours: Vec<Ratio>,
    /// The change of the sales of years 2 and 3, each on the year before, in percent: 8 for + 8 %.
    pub changes_of_the_years: Vec<Ratio>,
}

/// The season of a month: the keys of the seasons of Forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExampleSeason {
    Winter,
    Summer,
}

impl ExampleSeason {
    /// The key Forecast gives the season: `winter` or `summer`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Winter => "winter",
            Self::Summer => "summer",
        }
    }
}

/// A month of the calendar of the first year: its days open, half days counted, and its season,
/// none for a month closed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleCalendarMonth {
    pub days_open: Ratio,
    pub season: Option<ExampleSeason>,
}

/// A product of the channel in the basket of a visitor, and the quantity of it a visitor takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleBasketLine {
    pub id: Uuid,
    pub product: ExampleProduct,
    pub quantity: Ratio,
}

/// A product of the channel sold at a market, and the pieces of it a market sells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleMarketPieces {
    pub id: Uuid,
    pub product: ExampleProduct,
    pub pieces: Ratio,
}

/// The person paid at each date of a gathering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleHelper {
    pub name: &'static str,
    pub description: &'static str,
    pub cost_per_date: Amount,
}

/// How a sale is forecast: the keys of the ways of Forecast, each with what it holds. Each list of
/// the months holds the twelve months of the first year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExampleSaleWay {
    /// Visitors a day in each season, times a basket of products of the channel.
    VisitorsAndBasket {
        visitors_in_winter: Ratio,
        visitors_in_summer: Ratio,
        basket: Vec<ExampleBasketLine>,
    },
    /// The pieces of each product a market sells and the placement of a market, times the markets
    /// of each month.
    ByMarket {
        pieces: Vec<ExampleMarketPieces>,
        placement: Amount,
        markets: Vec<Ratio>,
    },
    /// Dates times participants times a price, a recipe of the station as the formula that gives
    /// its cost a person.
    Gathering {
        price_per_person: Amount,
        people_in_winter: Ratio,
        people_in_summer: Ratio,
        formula: Uuid,
        dates: Vec<Ratio>,
        hours_per_date: Ratio,
        helper: Option<Box<ExampleHelper>>,
    },
    /// An amount over the year spread by month, its cost following the products of its channel.
    AmountOverTheYear {
        amount: Amount,
        /// In percent, making 100.
        shares: Vec<Ratio>,
        /// The hours of work for each 100 € sold.
        hours_per_100_euros: Ratio,
        /// Last year's spread, in percent, which the shares may take.
        last_year_shares: Option<Vec<Ratio>>,
    },
}

impl ExampleSaleWay {
    /// The key Forecast gives the way: `visitors_and_basket`, `by_market`, `gathering` or
    /// `amount_over_the_year`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::VisitorsAndBasket { .. } => "visitors_and_basket",
            Self::ByMarket { .. } => "by_market",
            Self::Gathering { .. } => "gathering",
            Self::AmountOverTheYear { .. } => "amount_over_the_year",
        }
    }
}

/// A sale forecast, on a channel, the way it is sold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleForecastSale {
    pub id: Uuid,
    pub name: &'static str,
    pub channel_id: Uuid,
    pub way: ExampleSaleWay,
    pub source: ExampleSource,
    pub note: Option<&'static str>,
    /// Last year's turnover of the sale, for reference.
    pub last_year: Option<Amount>,
}

/// A low and a high estimate, and the amount kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleEstimate {
    pub low: Amount,
    pub kept: Amount,
    pub high: Amount,
}

/// Another amount of a charge of each month, from a month on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleChargeChange {
    pub id: Uuid,
    pub from: ExampleMonth,
    pub amount: Amount,
}

/// What the sales a share of sales is taken on are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExampleSharedSales {
    Every,
    /// The sales named, by their identifiers, in the order of the forecast.
    Named(Vec<Uuid>),
}

/// A charge of the forecast, by its kind: the keys of the kinds of charge of Forecast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExampleChargeKind {
    EachMonth {
        estimate: ExampleEstimate,
        changes: Vec<ExampleChargeChange>,
    },
    /// Paid in its month, 1 for January.
    EachYear {
        estimate: ExampleEstimate,
        month: u32,
        is_a_tax: bool,
    },
    /// A rate in percent, 1,75 for 1,75 %, of the sales it is taken on.
    ShareOfSales {
        rate: Ratio,
        sales: ExampleSharedSales,
    },
    /// Paid at the start: a charge of the first year, or in cash only.
    Start { amount: Amount, is_a_charge: bool },
}

impl ExampleChargeKind {
    /// The key Forecast gives the kind: `each_month`, `each_year`, `share_of_sales` or `start`.
    pub fn key(&self) -> &'static str {
        match self {
            Self::EachMonth { .. } => "each_month",
            Self::EachYear { .. } => "each_year",
            Self::ShareOfSales { .. } => "share_of_sales",
            Self::Start { .. } => "start",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleForecastCharge {
    pub id: Uuid,
    pub name: &'static str,
    pub kind: ExampleChargeKind,
    pub source: ExampleSource,
    pub note: Option<&'static str>,
}

/// A person paid by the hour: an hourly cost with its contributions and the hours of each month of
/// the first year.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleStaff {
    pub id: Uuid,
    pub name: &'static str,
    pub description: &'static str,
    pub hourly_cost: Amount,
    pub hours: Vec<Ratio>,
    pub source: ExampleSource,
    pub note: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleInvestment {
    pub id: Uuid,
    pub name: &'static str,
    pub category: &'static str,
    pub estimate: ExampleEstimate,
    pub source: ExampleSource,
    pub note: Option<&'static str>,
    /// The years it is depreciated over, none for an investment not depreciated.
    pub depreciation_years: Option<u32>,
}

/// A loan: its payments start the month after the first month, or after its deferral.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleLoan {
    pub id: Uuid,
    pub name: &'static str,
    pub amount: Amount,
    /// In percent a year: 4 for 4 %.
    pub yearly_rate: Ratio,
    pub months: u32,
    pub deferral_months: u32,
    pub source: ExampleSource,
    pub note: Option<&'static str>,
}

/// An aid, paid in its month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleAid {
    pub id: Uuid,
    pub name: &'static str,
    pub amount: Amount,
    pub month: ExampleMonth,
    pub source: ExampleSource,
    pub note: Option<&'static str>,
}

/// What pays the start: the person's own contribution, the loans and the aids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleFinancing {
    pub own_contribution: Amount,
    pub loans: Vec<ExampleLoan>,
    pub aids: Vec<ExampleAid>,
}

/// What a change of a scenario changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExampleScenarioChange {
    /// Every sale's units, at a percentage: 80 for 80 %.
    EverySale { percentage: Ratio },
    /// The amount over the year of a sale.
    AmountOfASale { sale_id: Uuid, amount: Amount },
}

/// A change of a scenario, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleChangeOfAScenario {
    pub id: Uuid,
    pub change: ExampleScenarioChange,
}

/// A copy of the base with what it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleScenario {
    pub id: Uuid,
    pub name: &'static str,
    pub changes: Vec<ExampleChangeOfAScenario>,
}

/// The forecast of the venue over three years.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExampleForecast {
    pub id: Uuid,
    pub settings: ExampleForecastSettings,
    /// The twelve months of the first year, from its first month.
    pub calendar: Vec<ExampleCalendarMonth>,
    /// In the order they were added.
    pub sales: Vec<ExampleForecastSale>,
    /// By kind: each month, each year, in a share of sales, of the start.
    pub charges: Vec<ExampleForecastCharge>,
    pub staff: Vec<ExampleStaff>,
    pub investments: Vec<ExampleInvestment>,
    pub financing: ExampleFinancing,
    pub scenarios: Vec<ExampleScenario>,
}
