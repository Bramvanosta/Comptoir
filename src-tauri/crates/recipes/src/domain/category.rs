use comptoir_icons::IconKey;
use comptoir_kernel::{Name, NameOutcome, Refusal};

identifier!(
    /// The identifier of a category, made by the core (UUID v7).
    CategoryId
);

/// The hues a category can take: the eight hues of Prune A a category is given, named after the
/// colour each is (the token of `amber` is `--hue-amber`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryColour {
    Amber,
    Gold,
    Copper,
    Rose,
    Lavender,
    Green,
    Blue,
    Slate,
}

impl CategoryColour {
    /// Every colour, in the order a message lists them.
    pub const ALL: [Self; 8] = [
        Self::Amber,
        Self::Gold,
        Self::Copper,
        Self::Rose,
        Self::Lavender,
        Self::Green,
        Self::Blue,
        Self::Slate,
    ];

    /// The name of the colour, as it travels.
    pub fn name(self) -> &'static str {
        match self {
            Self::Amber => "amber",
            Self::Gold => "gold",
            Self::Copper => "copper",
            Self::Rose => "rose",
            Self::Lavender => "lavender",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Slate => "slate",
        }
    }
}

/// The icon of a category: a key of the catalogue of the icons, or `layers`, the icon of the bases,
/// which the interface draws and the catalogue does not hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CategoryIcon(&'static str);

impl CategoryIcon {
    /// The icon of the bases, outside the catalogue.
    pub const LAYERS: Self = Self("layers");
    /// The icons a category could take before the catalogue, each a key of it.
    pub const CAKE_SLICE: Self = Self("cake-slice");
    pub const COOKIE: Self = Self("cookie");
    pub const CITRUS: Self = Self("citrus");
    pub const CROISSANT: Self = Self("croissant");
    pub const CANDY: Self = Self("candy");
    pub const EGG: Self = Self("egg");
    pub const MILK: Self = Self("milk");

    /// The icon that has the name, `layers` or a key of the catalogue, or none.
    pub fn of(name: &str) -> Option<Self> {
        if name == Self::LAYERS.0 {
            return Some(Self::LAYERS);
        }
        IconKey::of(name).map(|key| Self(key.as_str()))
    }

    /// The name of the icon, as it travels.
    pub fn name(self) -> &'static str {
        self.0
    }
}

/// The icon a new category takes when its name finds none: the first of the pastries and the
/// viennoiseries, as the form of a new category offers it.
const FIRST_ICON_OF_A_CATEGORY: &str = "tartelette";

/// The icon and the colour of a category named without them, as the form of a new category offers
/// them first: the icon the lexicon suggests for its name, or else the first its search finds, or
/// else the tartlet; and the hue the catalogue gives that icon when it is a colour of a category,
/// or else gold, the first colour the form offers. "Viennoiseries" takes the croissant, in amber.
pub fn look_of_a_new_category(name: &str) -> (CategoryIcon, CategoryColour) {
    let icon = comptoir_icons::suggested_for(name)
        .or_else(|| {
            (!name.trim().is_empty())
                .then(|| comptoir_icons::searched(name).into_iter().next())
                .flatten()
        })
        .or_else(|| IconKey::of(FIRST_ICON_OF_A_CATEGORY))
        .expect("the tartlet is an icon of the catalogue");
    let colour = CategoryColour::ALL
        .into_iter()
        .find(|colour| colour.name() == icon.hue())
        .unwrap_or(CategoryColour::Gold);
    (CategoryIcon(icon.as_str()), colour)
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
        let icon = CategoryIcon::of(&description.icon).ok_or_else(|| Refusal {
            outcome: CategoryOutcome::InvalidIcon,
            message: "the icon of a category is `layers` or a key of the catalogue of the icons"
                .to_string(),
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
