use super::ingredient::{ArticleId, OfferId, VariantId};
use super::loss::Loss;
use super::recipe::RecipeId;
use comptoir_kernel::{Quantity, Ratio, Refusal, Sign, Unit, optional_note_line_of};

identifier!(
    /// The identifier of a component, made by the core (UUID v7).
    ComponentId
);

/// The most characters the note of a component has.
pub const MAXIMUM_COMPONENT_NOTE_LENGTH: usize = 120;

/// What a component is a quantity of, one of the two and never both: an ingredient, the article it
/// is, or another recipe, the nested recipe. It never changes afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentContent {
    Ingredient { article_id: ArticleId },
    Recipe { nested_recipe_id: RecipeId },
}

/// What a component holds of what it is a quantity of: an ingredient with its loss when it has one,
/// or a nested recipe, which never has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComponentHeldContent {
    Ingredient {
        article_id: ArticleId,
        loss: Option<Loss>,
        /// The offer of the article the ingredient is pinned on, none for the preferred one.
        offer_id: Option<OfferId>,
        /// The variant of the article the ingredient asks for, costed at the preferred offer of
        /// that variant; none for any variant, or when it is pinned on an offer.
        variant_id: Option<VariantId>,
    },
    Recipe {
        nested_recipe_id: RecipeId,
    },
}

/// The fields of a component a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentField {
    Quantity,
    Note,
    Loss,
    /// The offer an ingredient is pinned on.
    Offer,
    /// The variant an ingredient asks for.
    Variant,
    /// Whether the component is on demand, out of the cost.
    OnDemand,
}

/// Why a component is refused, each about one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentOutcome {
    /// `invalid_quantity`, about the quantity.
    InvalidQuantity,
    /// `invalid_note`, about the note.
    InvalidNote,
    /// `invalid_loss`, about the loss.
    InvalidLoss,
    /// `invalid_offer`, about the offer: one given to a nested recipe.
    InvalidOffer,
    /// `invalid_variant`, about the variant: one given to a nested recipe, or beside an offer.
    InvalidVariant,
}

impl ComponentOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> ComponentField {
        match self {
            Self::InvalidQuantity => ComponentField::Quantity,
            Self::InvalidNote => ComponentField::Note,
            Self::InvalidLoss => ComponentField::Loss,
            Self::InvalidOffer => ComponentField::Offer,
            Self::InvalidVariant => ComponentField::Variant,
        }
    }
}

/// Which way minus and plus move the quantity of a component, and how far: one nudge of the size
/// of its value down or up, or, with the Option key held, the finest nudge of its unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuantityNudge {
    Down,
    Up,
    FineDown,
    FineUp,
}

/// What one nudge moves a quantity by, in its unit, from the value it moves from, as decided by
/// Bram on 2026-12-05: in grams or millilitres 1 under 100, 10 under 1 000, 100 from there; in
/// kilograms or litres a hundredth under 1, a tenth from there; one piece. A fine nudge is the
/// finest of these.
fn nudge_of(quantity: &Quantity, is_fine: bool) -> Ratio {
    let value = quantity.value();
    let is_under = |bound: Ratio| value.compare(&bound) == Sign::Negative;
    match quantity.unit() {
        Unit::Gram | Unit::Millilitre if is_fine || is_under(Ratio::from(100)) => Ratio::one(),
        Unit::Gram | Unit::Millilitre if is_under(Ratio::from(1000)) => Ratio::from(10),
        Unit::Gram | Unit::Millilitre => Ratio::from(100),
        Unit::Kilogram | Unit::Litre if is_fine || is_under(Ratio::one()) => Ratio::of(1, 100),
        Unit::Kilogram | Unit::Litre => Ratio::of(1, 10),
        Unit::Piece => Ratio::one(),
    }
}

/// What a component is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentDescription {
    pub id: ComponentId,
    /// The ingredient or the nested recipe the component is a quantity of.
    pub content: ComponentContent,
    /// How much of it goes into the recipe, above zero.
    pub quantity: Quantity,
    /// What a person noted on the line, such as "pour les moules". Empty once trimmed, it is none.
    pub note: Option<String>,
    /// For an ingredient, the percentage of it lost in its preparation, such as 20 for 20 %: at
    /// least 0 and below 100, and 0 is no loss. Refused for a nested recipe.
    pub loss: Option<Ratio>,
    /// For an ingredient, the offer of its article it is pinned on; none for the preferred offer.
    /// Refused for a nested recipe.
    pub offer_id: Option<OfferId>,
    /// For an ingredient, the variant of its article it asks for; none for any variant. Refused
    /// for a nested recipe, and beside an offer, whose variant is the offer's.
    pub variant_id: Option<VariantId>,
    /// Whether the component is offered on demand, the milk with a tea: it stays on the recipe
    /// with its cost, and counts in no cost of the recipe nor of a recipe that holds it.
    pub on_demand: bool,
    /// Where the component comes among those of its recipe, which alone gives it.
    pub position: i64,
}

/// What a person changes of a component: only the fields given (`Some`) change. A note given as
/// `Some(None)`, or empty, is removed; a loss given as `Some(None)`, or of 0, is removed. A loss
/// given to a nested recipe is refused, and `Some(None)` changes nothing of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComponentChange {
    pub quantity: Option<Quantity>,
    pub note: Option<Option<String>>,
    /// The percentage of the loss, such as 20 for 20 %.
    pub loss: Option<Option<Ratio>>,
    /// The offer the ingredient is pinned on; `Some(None)` pins none, so that the preferred offer
    /// of its article counts. Whether the offer is one of its article is asked of Purchasing.
    pub offer: Option<Option<OfferId>>,
    /// The variant the ingredient asks for; `Some(None)` asks for none, so that any variant counts.
    /// A variant given unpins the offer, and an offer given drops the variant, unless both are
    /// given. Whether the variant is one of its article is asked of Purchasing.
    pub variant: Option<Option<VariantId>>,
    /// Whether the component is on demand, out of the cost: `Some(true)` sets it, `Some(false)`
    /// clears it, for an ingredient as for a nested recipe.
    pub on_demand: Option<bool>,
}

/// A component once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentChanging {
    pub component: Component,
    /// The fields whose value differs: none when every field given has the value it had.
    pub changed_fields: Vec<ComponentField>,
}

/// Why an offer given to a nested recipe is refused.
pub const OFFER_OF_A_NESTED_RECIPE: &str = "an offer is pinned on an ingredient only, never on a nested recipe: its cost comes from its own components";

/// Why a variant given to a nested recipe is refused.
pub const VARIANT_OF_A_NESTED_RECIPE: &str = "a variant is asked for by an ingredient only, never by a nested recipe: its cost comes from its own components";

/// Why a variant given beside an offer is refused.
pub const VARIANT_BESIDE_AN_OFFER: &str = "an ingredient asks for a variant or is pinned on an offer, not both: the variant of an offer is the offer's";

/// Why a loss given to a nested recipe is refused, which the operations say of a body too.
pub const LOSS_OF_A_NESTED_RECIPE: &str = "a loss is set on an ingredient only, never on a nested recipe: what a recipe loses is in its yield";

/// The quantity of a component, or its refusal: a component holds a quantity above zero. Judged
/// alone before an ingredient is created for it, so that nothing is created for a quantity no
/// component takes.
pub fn judged_quantity(quantity: &Quantity) -> Result<(), Refusal<ComponentOutcome>> {
    if quantity.value().sign() == Sign::Positive {
        return Ok(());
    }
    Err(refused(
        ComponentOutcome::InvalidQuantity,
        "the quantity of a component is above zero, such as 250 g".to_string(),
    ))
}

/// The note of a component, none when it is blank, or its refusal: one line of at most
/// `MAXIMUM_COMPONENT_NOTE_LENGTH` characters. Judged alone too, before the numbers typed beside it
/// are read, so that a line a person typed is refused on its first field.
pub fn judged_note(note: Option<&str>) -> Result<Option<String>, Refusal<ComponentOutcome>> {
    optional_note_line_of(note, MAXIMUM_COMPONENT_NOTE_LENGTH).map_err(|said| {
        refused(
            ComponentOutcome::InvalidNote,
            format!("the note of a component {said}"),
        )
    })
}

/// The loss of an ingredient, or its refusal: from 0 to below 100. Judged alone too, before the
/// quantity typed beside it is read, as a line shows its loss before its quantity.
pub fn judged_loss(percentage: &Ratio) -> Result<Loss, Refusal<ComponentOutcome>> {
    Loss::of(percentage.clone())
        .map_err(|refusal| refused(ComponentOutcome::InvalidLoss, refusal.message))
}

fn refused(outcome: ComponentOutcome, message: String) -> Refusal<ComponentOutcome> {
    Refusal { outcome, message }
}

/// What a component holds of what it is a quantity of, with the loss a description gives it: none
/// for a loss of 0. The refusal of a loss outside its bounds, or of one given to a nested recipe.
fn held_content_of(
    content: ComponentContent,
    percentage: Option<&Ratio>,
    offer_id: Option<OfferId>,
    variant_id: Option<VariantId>,
) -> Result<ComponentHeldContent, Refusal<ComponentOutcome>> {
    match (content, percentage) {
        (ComponentContent::Recipe { .. }, Some(_)) => Err(refused(
            ComponentOutcome::InvalidLoss,
            LOSS_OF_A_NESTED_RECIPE.to_string(),
        )),
        (ComponentContent::Recipe { .. }, None) if offer_id.is_some() => Err(refused(
            ComponentOutcome::InvalidOffer,
            OFFER_OF_A_NESTED_RECIPE.to_string(),
        )),
        (ComponentContent::Recipe { .. }, None) if variant_id.is_some() => Err(refused(
            ComponentOutcome::InvalidVariant,
            VARIANT_OF_A_NESTED_RECIPE.to_string(),
        )),
        (ComponentContent::Recipe { nested_recipe_id }, None) => {
            Ok(ComponentHeldContent::Recipe { nested_recipe_id })
        }
        (ComponentContent::Ingredient { .. }, _) if variant_id.is_some() && offer_id.is_some() => {
            Err(refused(
                ComponentOutcome::InvalidVariant,
                VARIANT_BESIDE_AN_OFFER.to_string(),
            ))
        }
        (ComponentContent::Ingredient { article_id }, None) => {
            Ok(ComponentHeldContent::Ingredient {
                article_id,
                loss: None,
                offer_id,
                variant_id,
            })
        }
        (ComponentContent::Ingredient { article_id }, Some(percentage)) => {
            let loss = judged_loss(percentage)?;
            Ok(ComponentHeldContent::Ingredient {
                article_id,
                loss: Some(loss).filter(|loss| !loss.is_zero()),
                offer_id,
                variant_id,
            })
        }
    }
}

/// A line of a recipe: an ingredient, the article it is, or another recipe, the nested recipe,
/// with the quantity of it that goes into the recipe, a note when a person wrote one and, for an
/// ingredient, its loss when it has one. Its position among the components of its recipe is given
/// by the recipe, which alone holds that no two have the same, and which alone holds what the
/// quantity of a nested recipe is counted in. Never changed: a change gives another component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    id: ComponentId,
    content: ComponentHeldContent,
    quantity: Quantity,
    note: Option<String>,
    on_demand: bool,
    position: i64,
}

impl Component {
    /// The component a description defines, or the refusal of a quantity, of a note or of a loss,
    /// in that order.
    pub fn define(description: &ComponentDescription) -> Result<Self, Refusal<ComponentOutcome>> {
        judged_quantity(&description.quantity)?;
        let note = judged_note(description.note.as_deref())?;
        let content = held_content_of(
            description.content,
            description.loss.as_ref(),
            description.offer_id,
            description.variant_id,
        )?;
        Ok(Self {
            id: description.id,
            content,
            quantity: description.quantity.clone(),
            note,
            on_demand: description.on_demand,
            position: description.position,
        })
    }

    pub fn id(&self) -> ComponentId {
        self.id
    }

    /// This component under another identifier, the same otherwise: a line of the copy of a
    /// recipe.
    pub fn copied_as(&self, id: ComponentId) -> Self {
        Self { id, ..self.clone() }
    }

    pub fn content(&self) -> &ComponentHeldContent {
        &self.content
    }

    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    /// Its quantity moved one nudge down or up, in its unit: what minus and plus ask for. A nudge
    /// down may leave a quantity that is not above zero, which a change refuses.
    pub fn quantity_nudged(&self, nudge: QuantityNudge) -> Quantity {
        let is_fine = matches!(nudge, QuantityNudge::FineDown | QuantityNudge::FineUp);
        let by = nudge_of(&self.quantity, is_fine);
        let value = match nudge {
            QuantityNudge::Down | QuantityNudge::FineDown => self.quantity.value().minus(&by),
            QuantityNudge::Up | QuantityNudge::FineUp => self.quantity.value().plus(&by),
        };
        Quantity::of(value, self.quantity.unit())
    }

    /// Whether its quantity can take a nudge down and stay above zero: minus is refused otherwise.
    pub fn can_nudge_down(&self) -> bool {
        self.quantity_nudged(QuantityNudge::Down).value().sign() == Sign::Positive
    }

    /// The note, one line of 1 to 120 characters, which may hold an emoji sequence.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    pub fn position(&self) -> i64 {
        self.position
    }

    /// Whether the component is offered on demand, out of the cost: its own cost is known, and it
    /// counts neither in the material cost nor in the full cost of its recipe, at any depth.
    pub fn is_on_demand(&self) -> bool {
        self.on_demand
    }

    /// The article that is the ingredient, or nothing for a component that is a nested recipe.
    pub fn article_id(&self) -> Option<ArticleId> {
        match self.content {
            ComponentHeldContent::Ingredient { article_id, .. } => Some(article_id),
            ComponentHeldContent::Recipe { .. } => None,
        }
    }

    /// The nested recipe, or nothing for a component that is an ingredient.
    pub fn nested_recipe_id(&self) -> Option<RecipeId> {
        match self.content {
            ComponentHeldContent::Ingredient { .. } => None,
            ComponentHeldContent::Recipe { nested_recipe_id } => Some(nested_recipe_id),
        }
    }

    /// The loss of an ingredient, or nothing: an ingredient without one, or a nested recipe.
    pub fn loss(&self) -> Option<&Loss> {
        match &self.content {
            ComponentHeldContent::Ingredient { loss, .. } => loss.as_ref(),
            ComponentHeldContent::Recipe { .. } => None,
        }
    }

    /// The offer of its article an ingredient is pinned on, or nothing: the preferred offer counts,
    /// or the component is a nested recipe.
    pub fn offer_id(&self) -> Option<OfferId> {
        match self.content {
            ComponentHeldContent::Ingredient { offer_id, .. } => offer_id,
            ComponentHeldContent::Recipe { .. } => None,
        }
    }

    /// The variant of its article an ingredient asks for, or nothing: any variant counts, the
    /// ingredient is pinned on an offer, or the component is a nested recipe.
    pub fn variant_id(&self) -> Option<VariantId> {
        match self.content {
            ComponentHeldContent::Ingredient { variant_id, .. } => variant_id,
            ComponentHeldContent::Recipe { .. } => None,
        }
    }

    /// What is bought of an ingredient for its quantity to go into the recipe: the quantity
    /// divided by one minus its loss, the quantity itself without one, exact and in its unit.
    /// Nothing for a nested recipe, which is counted from its own recipe.
    pub fn quantity_bought(&self) -> Option<Quantity> {
        match &self.content {
            ComponentHeldContent::Ingredient { loss, .. } => Some(match loss {
                Some(loss) => loss.quantity_bought_for(&self.quantity),
                None => self.quantity.clone(),
            }),
            ComponentHeldContent::Recipe { .. } => None,
        }
    }

    /// What this component is a quantity of, without its loss.
    fn described_content(&self) -> ComponentContent {
        match self.content {
            ComponentHeldContent::Ingredient { article_id, .. } => {
                ComponentContent::Ingredient { article_id }
            }
            ComponentHeldContent::Recipe { nested_recipe_id } => {
                ComponentContent::Recipe { nested_recipe_id }
            }
        }
    }

    /// This component with the quantity, the note and the loss a change gives, and which of them
    /// differ: none when every field given has the value it had, and the component is then this
    /// one.
    pub fn changed_by(
        &self,
        change: &ComponentChange,
    ) -> Result<ComponentChanging, Refusal<ComponentOutcome>> {
        let component = Self::define(&ComponentDescription {
            id: self.id,
            content: self.described_content(),
            quantity: change
                .quantity
                .clone()
                .unwrap_or_else(|| self.quantity.clone()),
            note: change.note.clone().unwrap_or_else(|| self.note.clone()),
            loss: change
                .loss
                .clone()
                .unwrap_or_else(|| self.loss().map(|loss| loss.percentage().clone())),
            offer_id: match (change.offer, change.variant) {
                (Some(offer), _) => offer,
                (None, Some(Some(_))) => None,
                (None, _) => self.offer_id(),
            },
            variant_id: match (change.variant, change.offer) {
                (Some(variant), _) => variant,
                (None, Some(Some(_))) => None,
                (None, _) => self.variant_id(),
            },
            on_demand: change.on_demand.unwrap_or(self.on_demand),
            position: self.position,
        })?;
        let changed_fields: Vec<ComponentField> = [
            (self.quantity != component.quantity).then_some(ComponentField::Quantity),
            (self.note != component.note).then_some(ComponentField::Note),
            (self.loss() != component.loss()).then_some(ComponentField::Loss),
            (self.offer_id() != component.offer_id()).then_some(ComponentField::Offer),
            (self.variant_id() != component.variant_id()).then_some(ComponentField::Variant),
            (self.on_demand != component.on_demand).then_some(ComponentField::OnDemand),
        ]
        .into_iter()
        .flatten()
        .collect();
        Ok(ComponentChanging {
            component: if changed_fields.is_empty() {
                self.clone()
            } else {
                component
            },
            changed_fields,
        })
    }
}
