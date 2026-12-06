use comptoir_kernel::{Name, Ratio, Refusal, Sign, folded_for_a_search, in_french_order};

identifier!(
    /// The identifier of an appliance of the venue, made by the core (UUID v7).
    ApplianceId
);

/// How the name of an appliance is called in the refusal of a text that is not a name.
const SAID_OF_THE_NAME: &str = "the name of an appliance";

/// The utilisation of an appliance whose own is not given, in percent: its whole rated power.
pub const FULL_UTILISATION_PERCENT: i32 = 100;

/// The fields of an appliance a person types, which a refusal is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplianceField {
    Name,
    Power,
    Utilisation,
}

/// Why a write of an appliance is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApplianceOutcome {
    /// `invalid_name`: the text is not a name of one line, or is empty.
    InvalidName,
    /// `name_already_used`: another appliance has the name, whatever its accents and the case of
    /// its letters.
    NameAlreadyUsed,
    /// `invalid_power`: the rated power is zero or below.
    InvalidPower,
    /// `invalid_utilisation`: the utilisation is zero or below, or above 100 %.
    InvalidUtilisation,
    /// `unknown_appliance`: no appliance has the identifier.
    UnknownAppliance,
}

impl ApplianceOutcome {
    /// The field the refusal is about, when it is about one.
    pub fn field(self) -> Option<ApplianceField> {
        match self {
            Self::InvalidName | Self::NameAlreadyUsed => Some(ApplianceField::Name),
            Self::InvalidPower => Some(ApplianceField::Power),
            Self::InvalidUtilisation => Some(ApplianceField::Utilisation),
            Self::UnknownAppliance => None,
        }
    }
}

/// The message of a name another appliance has already.
pub const APPLIANCE_NAME_ALREADY_USED_MESSAGE: &str = "the name is already used by another \
     appliance, whatever its accents and the case of its letters";

/// The message of a rated power of zero or below.
pub const POWER_NOT_ABOVE_ZERO_MESSAGE: &str =
    "the power of an appliance is above zero, in kW, such as 6 kW";

/// The message of a utilisation of zero or below, or above 100 %.
pub const UTILISATION_MESSAGE: &str =
    "the utilisation of an appliance is above 0 % and 100 % at most, such as 60 %";

pub fn unknown_appliance_message(id: ApplianceId) -> String {
    format!("no appliance has the identifier {id}")
}

fn refused<T>(outcome: ApplianceOutcome, message: &str) -> Result<T, Refusal<ApplianceOutcome>> {
    Err(Refusal {
        outcome,
        message: message.to_string(),
    })
}

/// What an appliance is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplianceDescription {
    pub id: ApplianceId,
    pub name: String,
    /// The rated power, in kW, as its plate gives it: above zero.
    pub power: Ratio,
    /// The utilisation in percent, above 0 and 100 at most; 100 when none is given.
    pub utilisation: Option<Ratio>,
}

/// An appliance once its power and its utilisation are changed: the appliance after, and which
/// of the two fields differ, none when both are those it had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplianceChange {
    pub appliance: Appliance,
    pub changed_fields: Vec<ApplianceField>,
}

/// A main machine of the venue whose energy is computed per step: a name, which belongs to one
/// appliance whatever its accents and the case of its letters, its rated power in kW, above zero,
/// and its utilisation, the share of that power it draws on average, in percent, above 0 and 100
/// at most, 100 until it is known. Never changed: a change gives another appliance.
#[derive(Debug, Clone)]
pub struct Appliance {
    id: ApplianceId,
    name: Name,
    power: Ratio,
    utilisation: Ratio,
}

/// Two appliances are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for Appliance {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name.value() == other.name.value()
            && self.power == other.power
            && self.utilisation == other.utilisation
    }
}

impl Eq for Appliance {}

impl Appliance {
    /// The appliance a description defines, 100 % of utilisation unless one is given, or the
    /// refusal of a name that is not one of one line, then of a power of zero or below, then of
    /// a utilisation of zero or below or above 100 %. A refusal never repeats the name.
    pub fn define(description: ApplianceDescription) -> Result<Self, Refusal<ApplianceOutcome>> {
        let name = name_of(&description.name)?;
        let utilisation = description
            .utilisation
            .unwrap_or_else(|| Ratio::of(FULL_UTILISATION_PERCENT, 1));
        let (power, utilisation) = power_and_utilisation(description.power, utilisation)?;
        Ok(Self {
            id: description.id,
            name,
            power,
            utilisation,
        })
    }

    pub fn id(&self) -> ApplianceId {
        self.id
    }

    /// The name, of one line of 1 to 120 characters.
    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The name as two appliances are told apart by: without its accents, in lower case, its
    /// ligatures as two letters, as a search folds it.
    pub fn folded_name(&self) -> String {
        folded_for_a_search(self.name.value())
    }

    /// Whether the two appliances have the same name, whatever its accents and the case of its
    /// letters.
    pub fn has_the_name_of(&self, other: &Self) -> bool {
        self.folded_name() == other.folded_name()
    }

    /// The rated power in kW, as it was typed.
    pub fn power(&self) -> &Ratio {
        &self.power
    }

    /// The utilisation in percent, as it was typed: 60 for 60 %.
    pub fn utilisation(&self) -> &Ratio {
        &self.utilisation
    }

    /// The share of its rated power the appliance draws on average, exact: its utilisation
    /// divided by a hundred, 3/5 for 60 %.
    pub fn share_of_its_power(&self) -> Ratio {
        self.utilisation
            .times(&Ratio::of(1, FULL_UTILISATION_PERCENT))
    }

    /// This appliance under another name, and whether its name as written differs: a change of
    /// the case of its letters is a change. Refused when the text is not a name.
    pub fn renamed(&self, name: &str) -> Result<(Self, bool), Refusal<ApplianceOutcome>> {
        let name = name_of(name)?;
        let differs = name.value() != self.name.value();
        Ok((
            Self {
                name,
                ..self.clone()
            },
            differs,
        ))
    }

    /// This appliance with another power and utilisation, its name kept, and which of the two
    /// differ: none when both are those it had, however they are written. Refused when the power
    /// is zero or below, then when the utilisation is zero or below or above 100 %.
    pub fn with_power_and_utilisation(
        &self,
        power: Ratio,
        utilisation: Ratio,
    ) -> Result<ApplianceChange, Refusal<ApplianceOutcome>> {
        let (power, utilisation) = power_and_utilisation(power, utilisation)?;
        let changed_fields: Vec<ApplianceField> = [
            (ApplianceField::Power, power != self.power),
            (ApplianceField::Utilisation, utilisation != self.utilisation),
        ]
        .into_iter()
        .filter_map(|(field, differs)| differs.then_some(field))
        .collect();
        Ok(ApplianceChange {
            appliance: Self {
                power,
                utilisation,
                ..self.clone()
            },
            changed_fields,
        })
    }
}

/// The appliances in the order they are listed: by their names in the order of French, two that
/// compare the same by their identifiers.
pub fn in_the_order_of_their_names(mut appliances: Vec<Appliance>) -> Vec<Appliance> {
    appliances.sort_by(|first, second| {
        std::cmp::Ordering::from(in_french_order(first.name.value(), second.name.value()))
            .then_with(|| first.id.to_string().cmp(&second.id.to_string()))
    });
    appliances
}

/// A power and a utilisation an appliance may hold, or the refusal of the power, then of the
/// utilisation.
pub(crate) fn power_and_utilisation(
    power: Ratio,
    utilisation: Ratio,
) -> Result<(Ratio, Ratio), Refusal<ApplianceOutcome>> {
    if power.sign() != Sign::Positive {
        return refused(ApplianceOutcome::InvalidPower, POWER_NOT_ABOVE_ZERO_MESSAGE);
    }
    let above_zero = utilisation.sign() == Sign::Positive;
    let at_most_full =
        utilisation.compare(&Ratio::of(FULL_UTILISATION_PERCENT, 1)) != Sign::Positive;
    if !(above_zero && at_most_full) {
        return refused(ApplianceOutcome::InvalidUtilisation, UTILISATION_MESSAGE);
    }
    Ok((power, utilisation))
}

fn name_of(text: &str) -> Result<Name, Refusal<ApplianceOutcome>> {
    Name::parse(text, SAID_OF_THE_NAME).map_err(|refusal| Refusal {
        outcome: ApplianceOutcome::InvalidName,
        message: refusal.message,
    })
}
