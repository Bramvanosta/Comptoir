use comptoir_kernel::{Name, NameOutcome, Refusal};

identifier!(
    /// The identifier of a category, made by the core (UUID v7).
    CategoryId
);

/// The colours a category can take: the category colours of the palette of the tokens, named
/// after the colour each is (the token of `amber` is `--cat-amber`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryColour {
    Amber,
    Gold,
    Copper,
    Rose,
    Lavender,
}

impl CategoryColour {
    /// Every colour, in the order a message lists them.
    pub const ALL: [Self; 5] = [
        Self::Amber,
        Self::Gold,
        Self::Copper,
        Self::Rose,
        Self::Lavender,
    ];

    /// The name of the colour, as it travels.
    pub fn name(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Gold => "gold",
            Self::Copper => "copper",
            Self::Rose => "rose",
            Self::Lavender => "lavender",
        }
    }
}

/// The icons a category can take, by their names in Lucide, in the order the mockup offers them:
/// the interface gives each its drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryIcon {
    CakeSlice,
    Cookie,
    Citrus,
    Croissant,
    Layers,
    Candy,
    Egg,
    Milk,
}

impl CategoryIcon {
    /// Every icon, in the order a message lists them.
    pub const ALL: [Self; 8] = [
        Self::CakeSlice,
        Self::Cookie,
        Self::Citrus,
        Self::Croissant,
        Self::Layers,
        Self::Candy,
        Self::Egg,
        Self::Milk,
    ];

    /// The name of the icon in Lucide, as it travels.
    pub fn name(self) -> &'static str {
        match self {
            Self::CakeSlice => "cake-slice",
            Self::Cookie => "cookie",
            Self::Citrus => "citrus",
            Self::Croissant => "croissant",
            Self::Layers => "layers",
            Self::Candy => "candy",
            Self::Egg => "egg",
            Self::Milk => "milk",
        }
    }
}

/// The fields of a category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryField {
    Name,
    Colour,
    Icon,
    Position,
}

/// Why a category is refused, each about one field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryOutcome {
    /// `invalid_name`, about the name.
    InvalidName,
    /// `invalid_colour`, about the colour.
    InvalidColour,
    /// `invalid_icon`, about the icon.
    InvalidIcon,
}

impl CategoryOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> CategoryField {
        match self {
            Self::InvalidName => CategoryField::Name,
            Self::InvalidColour => CategoryField::Colour,
            Self::InvalidIcon => CategoryField::Icon,
        }
    }
}

/// What a category is defined with: its colour and its icon as texts, judged against their sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryDescription {
    pub id: CategoryId,
    pub name: String,
    pub colour: String,
    pub icon: String,
    /// Its place in the order of the categories, from 1.
    pub position: i64,
}

/// What a person changes of a category: only the fields given change. Its place is moved apart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CategoryChange {
    pub name: Option<String>,
    pub colour: Option<String>,
    pub icon: Option<String>,
}

/// A category once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryChanging {
    pub category: Category,
    /// The fields whose value differs: none when every field given has the value it had.
    pub changed_fields: Vec<CategoryField>,
}

const SAID_OF_THE_NAME: &str = "the name of a category";

/// The refusal of a value outside its set, which names the set and never repeats the value.
fn outside_its_set(
    outcome: CategoryOutcome,
    said_of_the_field: &str,
    set: impl IntoIterator<Item = &'static str>,
) -> Refusal<CategoryOutcome> {
    Refusal {
        outcome,
        message: format!(
            "the {said_of_the_field} of a category is one of {}",
            set.into_iter().collect::<Vec<_>>().join(", ")
        ),
    }
}

/// A group of recipes chosen by the pastry chef, used to sort the list of recipes: a name, which
/// belongs to one category whatever the case of its letters, a colour and an icon, each one of its
/// set, and its place in the order of the categories. The order itself, a place of its own for
/// each category, is held by `CategoryOrder`. Never changed: a change gives another category.
/// Equal to another when every field is, its name compared as written.
#[derive(Debug, Clone)]
pub struct Category {
    id: CategoryId,
    name: Name,
    colour: CategoryColour,
    icon: CategoryIcon,
    position: i64,
}

impl PartialEq for Category {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.colour == other.colour
            && self.icon == other.icon
            && self.position == other.position
    }
}

impl Eq for Category {}

impl Category {
    /// The category a description defines, or the refusal of its name, then of its colour, then
    /// of its icon, in that order. Its position is taken as given: the order judges it.
    pub fn define(description: &CategoryDescription) -> Result<Self, Refusal<CategoryOutcome>> {
        let name = Name::parse(&description.name, SAID_OF_THE_NAME).map_err(|refusal| Refusal {
            outcome: match refusal.outcome {
                NameOutcome::InvalidName => CategoryOutcome::InvalidName,
            },
            message: refusal.message,
        })?;
        let colour = CategoryColour::ALL
            .into_iter()
            .find(|colour| colour.name() == description.colour)
            .ok_or_else(|| {
                outside_its_set(
                    CategoryOutcome::InvalidColour,
                    "colour",
                    CategoryColour::ALL.map(CategoryColour::name),
                )
            })?;
        let icon = CategoryIcon::ALL
            .into_iter()
            .find(|icon| icon.name() == description.icon)
            .ok_or_else(|| {
                outside_its_set(
                    CategoryOutcome::InvalidIcon,
                    "icon",
                    CategoryIcon::ALL.map(CategoryIcon::name),
                )
            })?;
        Ok(Self {
            id: description.id,
            name,
            colour,
            icon,
            position: description.position,
        })
    }

    pub fn id(&self) -> CategoryId {
        self.id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    pub fn colour(&self) -> CategoryColour {
        self.colour
    }

    pub fn icon(&self) -> CategoryIcon {
        self.icon
    }

    /// Its place in the order of the categories, from 1.
    pub fn position(&self) -> i64 {
        self.position
    }

    /// This category with the name, the colour and the icon a change gives, and which of them
    /// differ: none when every field given has the value it had, and the category is then equal
    /// to this one. Its place stays.
    pub fn changed_by(
        &self,
        change: &CategoryChange,
    ) -> Result<CategoryChanging, Refusal<CategoryOutcome>> {
        let category = Self::define(&CategoryDescription {
            id: self.id,
            name: change
                .name
                .clone()
                .unwrap_or_else(|| self.name.value().to_string()),
            colour: change
                .colour
                .clone()
                .unwrap_or_else(|| self.colour.name().to_string()),
            icon: change
                .icon
                .clone()
                .unwrap_or_else(|| self.icon.name().to_string()),
            position: self.position,
        })?;
        let changed_fields: Vec<CategoryField> = [
            (self.name.value() != category.name.value()).then_some(CategoryField::Name),
            (self.colour != category.colour).then_some(CategoryField::Colour),
            (self.icon != category.icon).then_some(CategoryField::Icon),
        ]
        .into_iter()
        .flatten()
        .collect();
        Ok(CategoryChanging {
            category,
            changed_fields,
        })
    }

    /// This category at another place of the order, which is what judges the place.
    pub(crate) fn at(&self, position: i64) -> Self {
        Self {
            position,
            ..self.clone()
        }
    }
}
