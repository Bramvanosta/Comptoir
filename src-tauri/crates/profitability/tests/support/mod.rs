//! What the tests of the material cost, of the labour cost, of the energy cost and of the full cost
//! share: the builders of a recipe, a component, a step and an article to cost, valid by default
//! and changed by one call, and the amounts, quantities, conversions and unit prices an example
//! writes. Identifiers and names are examples.

pub mod channel_cost_cases;
pub mod example_set;
pub mod full_cost_cases;
pub mod margin_cases;
pub mod price_change_cases;

use comptoir_kernel::{
    Amount, CalendarDay, Conversion, Duration, Quantity, Ratio, Unit, UnitPrice,
};
use comptoir_profitability::{
    Appliance, ApplianceOfAStepToCost, ArticleId, ArticlePrice, ArticleToCost, ComponentId,
    ComponentToCost, IngredientToCost, NestedRecipeToCost, NoUnitPriceReason, OfferId, OfferToCost,
    RecipeId, RecipeToCost, StepApplianceToCost, StepToCost, VariantId, VariantToCost,
};
use uuid::Uuid;

const EXAMPLE_ARTICLE_ID: u128 = 0x0000_0000_0000_4000_8000_0000_0000_00c1;
const EXAMPLE_RECIPE_ID: u128 = 0x0000_0000_0000_4000_8000_0000_0000_00e1;
const EXAMPLE_INGREDIENT_ID: u128 = 0x0000_0000_0000_4000_8000_0000_0000_0071;
const EXAMPLE_NESTED_ID: u128 = 0x0000_0000_0000_4000_8000_0000_0000_0072;
const EXAMPLE_PRICE_CENTS: i32 = 135;

/// An example identifier, such as `id(0xc1)` for `00000000-0000-4000-8000-0000000000c1`.
pub fn id(last: u128) -> Uuid {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0000 | last)
}

/// The identifier of the line of an article or of a recipe in a recipe: its own, read as a
/// component's.
pub fn line_of(of: Uuid) -> ComponentId {
    ComponentId::from(Uuid::from_u128(of.as_u128() | (0x7 << 124)))
}

/// The amount an example writes, as a fraction of euros: `euros(135, 100)` is 1,35 €.
pub fn euros(numerator: i64, denominator: i64) -> Amount {
    Amount::of_euros(Ratio::of(numerator, denominator))
}

pub fn per_kilogram() -> Quantity {
    Quantity::of(1, Unit::Kilogram)
}

/// The unit price an example writes: an amount for a quantity above zero, such as 1,35 € per kg.
pub fn unit_price(amount: Amount, per: &Quantity) -> UnitPrice {
    UnitPrice::of(&amount, per).unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// The conversion an example writes: this much of one dimension is that much of another.
pub fn conversion(quantity: Quantity, equivalent: Quantity) -> Conversion {
    Conversion::between(quantity, equivalent)
        .unwrap_or_else(|refusal| panic!("{}", refusal.message))
}

/// An example article to cost, valid as it is: 1,35 € per kilogram, without a conversion.
pub fn an_article_to_cost() -> ArticleToCostBuilder {
    ArticleToCostBuilder(ArticleToCost {
        id: ArticleId::from(Uuid::from_u128(EXAMPLE_ARTICLE_ID)),
        name: "Sucre exemple".to_string(),
        price: Ok(unit_price(
            Amount::of_cents(EXAMPLE_PRICE_CENTS),
            &per_kilogram(),
        )),
        priced_on: None,
        conversions: Vec::new(),
        offers: Vec::new(),
        variants: Vec::new(),
    })
}

pub struct ArticleToCostBuilder(ArticleToCost);

impl ArticleToCostBuilder {
    pub fn with_id(mut self, id: Uuid) -> Self {
        self.0.id = ArticleId::from(id);
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn priced_at(mut self, price: UnitPrice) -> Self {
        self.0.price = Ok(price);
        self
    }

    /// Without a unit price, for the reason given.
    pub fn not_priced(mut self, reason: NoUnitPriceReason) -> Self {
        self.0.price = Err(reason);
        self
    }

    /// The price as given, priced or not.
    pub fn with_price(mut self, price: ArticlePrice) -> Self {
        self.0.price = price;
        self
    }

    /// An offer of the article after those given before, with the unit price at that offer.
    pub fn with_offer(mut self, offer: Uuid, price: ArticlePrice) -> Self {
        self.0.offers.push(OfferToCost {
            id: OfferId::from(offer),
            price,
            priced_on: None,
            variant_id: None,
            is_preferred: false,
            is_preferred_in_variant: false,
        });
        self
    }

    /// The day of the purchase price of its preferred offer.
    pub fn priced_on(mut self, day: CalendarDay) -> Self {
        self.0.priced_on = Some(day);
        self
    }

    /// An offer of the article after those given before, with the unit price at that offer and
    /// the day of its purchase price.
    pub fn with_offer_priced_on(
        mut self,
        offer: Uuid,
        price: ArticlePrice,
        day: CalendarDay,
    ) -> Self {
        self.0.offers.push(OfferToCost {
            id: OfferId::from(offer),
            price,
            priced_on: Some(day),
            variant_id: None,
            is_preferred: false,
            is_preferred_in_variant: false,
        });
        self
    }

    /// A variant of the article after those given before, named, with the unit price at its
    /// preferred offer and its conversions.
    pub fn with_variant(
        mut self,
        variant: Uuid,
        name: &str,
        price: ArticlePrice,
        conversions: impl IntoIterator<Item = Conversion>,
    ) -> Self {
        self.0.variants.push(VariantToCost {
            id: VariantId::from(variant),
            name: name.to_string(),
            price,
            priced_on: None,
            conversions: conversions.into_iter().collect(),
        });
        self
    }

    /// An offer of the article in the variant given, after those given before, with the unit price
    /// at that offer.
    pub fn with_offer_of_variant(
        mut self,
        offer: Uuid,
        variant: Uuid,
        price: ArticlePrice,
    ) -> Self {
        self.0.offers.push(OfferToCost {
            id: OfferId::from(offer),
            price,
            priced_on: None,
            variant_id: Some(VariantId::from(variant)),
            is_preferred: false,
            is_preferred_in_variant: false,
        });
        self
    }

    /// These conversions after those given before.
    pub fn converting(mut self, conversions: impl IntoIterator<Item = Conversion>) -> Self {
        self.0.conversions.extend(conversions);
        self
    }

    pub fn build(self) -> ArticleToCost {
        self.0
    }
}

/// An example ingredient to cost, valid as it is: 250 g bought of the example article.
pub fn an_ingredient() -> IngredientBuilder {
    IngredientBuilder(IngredientToCost {
        id: ComponentId::from(Uuid::from_u128(EXAMPLE_INGREDIENT_ID)),
        article_id: ArticleId::from(Uuid::from_u128(EXAMPLE_ARTICLE_ID)),
        quantity: Quantity::of(250, Unit::Gram),
        quantity_bought: Quantity::of(250, Unit::Gram),
        offer_id: None,
        variant_id: None,
        on_demand: false,
    })
}

pub struct IngredientBuilder(IngredientToCost);

impl IngredientBuilder {
    pub fn with_id(mut self, id: ComponentId) -> Self {
        self.0.id = id;
        self
    }

    pub fn of(mut self, article: Uuid) -> Self {
        self.0.article_id = ArticleId::from(article);
        self
    }

    /// Pinned on the offer given of its article, in place of the preferred one.
    pub fn pinned_on(mut self, offer: Uuid) -> Self {
        self.0.offer_id = Some(OfferId::from(offer));
        self
    }

    /// Asking for the variant given of its article, costed at the preferred offer of that variant.
    pub fn asking_for(mut self, variant: Uuid) -> Self {
        self.0.variant_id = Some(VariantId::from(variant));
        self
    }

    /// The quantity bought, the loss already applied, and the quantity in the recipe, without a
    /// loss.
    pub fn bought(mut self, quantity: Quantity) -> Self {
        self.0.quantity = quantity.clone();
        self.0.quantity_bought = quantity;
        self
    }

    /// The quantity in the recipe, and the quantity bought that its loss makes of it.
    pub fn weighing(mut self, quantity: Quantity, bought: Quantity) -> Self {
        self.0.quantity = quantity;
        self.0.quantity_bought = bought;
        self
    }

    /// Offered on demand, out of the cost.
    pub fn on_demand(mut self) -> Self {
        self.0.on_demand = true;
        self
    }
}

/// An example nested recipe to cost, valid as it is: 500 g of the example recipe.
pub fn a_nested_recipe() -> NestedRecipeBuilder {
    NestedRecipeBuilder(NestedRecipeToCost {
        id: ComponentId::from(Uuid::from_u128(EXAMPLE_NESTED_ID)),
        recipe_id: RecipeId::from(Uuid::from_u128(EXAMPLE_RECIPE_ID)),
        quantity: Quantity::of(500, Unit::Gram),
        on_demand: false,
    })
}

pub struct NestedRecipeBuilder(NestedRecipeToCost);

impl NestedRecipeBuilder {
    pub fn with_id(mut self, id: ComponentId) -> Self {
        self.0.id = id;
        self
    }

    pub fn of(mut self, recipe: Uuid) -> Self {
        self.0.recipe_id = RecipeId::from(recipe);
        self
    }

    /// The quantity used, in a unit of the dimension of the yield of the recipe.
    pub fn using(mut self, quantity: Quantity) -> Self {
        self.0.quantity = quantity;
        self
    }

    /// Offered on demand, out of the cost.
    pub fn on_demand(mut self) -> Self {
        self.0.on_demand = true;
        self
    }
}

impl From<IngredientBuilder> for ComponentToCost {
    fn from(builder: IngredientBuilder) -> Self {
        Self::Ingredient(builder.0)
    }
}

impl From<NestedRecipeBuilder> for ComponentToCost {
    fn from(builder: NestedRecipeBuilder) -> Self {
        Self::Recipe(builder.0)
    }
}

/// An example recipe to cost, valid as it is: it yields 8 pieces and has no component.
pub fn a_recipe_to_cost() -> RecipeToCostBuilder {
    RecipeToCostBuilder(RecipeToCost {
        id: RecipeId::from(Uuid::from_u128(EXAMPLE_RECIPE_ID)),
        name: "Recette exemple".to_string(),
        r#yield: Quantity::of(8, Unit::Piece),
        components: Vec::new(),
        steps: Vec::new(),
    })
}

#[derive(Clone)]
pub struct RecipeToCostBuilder(RecipeToCost);

impl RecipeToCostBuilder {
    pub fn with_id(mut self, id: Uuid) -> Self {
        self.0.id = RecipeId::from(id);
        self
    }

    pub fn named(mut self, name: &str) -> Self {
        self.0.name = name.to_string();
        self
    }

    pub fn yielding(mut self, quantity: Quantity) -> Self {
        self.0.r#yield = quantity;
        self
    }

    /// This component after those given before.
    pub fn with(mut self, component: impl Into<ComponentToCost>) -> Self {
        self.0.components.push(component.into());
        self
    }

    /// A step of a working time in minutes after those given before, none for a step without one.
    pub fn working(mut self, minutes: Option<i64>) -> Self {
        let working_time = minutes.map(|minutes| {
            Duration::of_minutes(minutes, "the working time of a step")
                .unwrap_or_else(|refusal| panic!("{}", refusal.message))
        });
        self.0.steps.push(StepToCost {
            working_time,
            appliance: None,
        });
        self
    }

    /// A step using the appliance for a time in minutes, without a working time, after those given
    /// before.
    pub fn using(self, appliance: &Appliance, minutes: i64) -> Self {
        self.with_a_step_of(
            ApplianceOfAStepToCost::Appliance(appliance.clone()),
            minutes,
        )
    }

    /// A step whose appliance is a name without an appliance, for a time in minutes, without a
    /// working time, after those given before.
    pub fn naming(self, name: &str, minutes: i64) -> Self {
        let name = ApplianceOfAStepToCost::NameWithoutAnAppliance(name.to_string());
        self.with_a_step_of(name, minutes)
    }

    fn with_a_step_of(mut self, appliance: ApplianceOfAStepToCost, minutes: i64) -> Self {
        let time = Duration::of_minutes(minutes, "the time of an appliance")
            .unwrap_or_else(|refusal| panic!("{}", refusal.message));
        self.0.steps.push(StepToCost {
            working_time: None,
            appliance: Some(StepApplianceToCost { appliance, time }),
        });
        self
    }

    pub fn build(self) -> RecipeToCost {
        self.0
    }
}
