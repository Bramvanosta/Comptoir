use std::fmt;

use comptoir_kernel::{MAXIMUM_TEXT_LENGTH, Name, Refusal, optional_text_of};
use uuid::Uuid;

use super::named;

/// The most characters a note of a supplier has, counted once trimmed: the kernel's longest text.
pub const MAXIMUM_NOTE_LENGTH: usize = MAXIMUM_TEXT_LENGTH;

/// The identifier of a supplier, made by the core (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SupplierId(Uuid);

impl From<Uuid> for SupplierId {
    fn from(id: Uuid) -> Self {
        Self(id)
    }
}

impl From<SupplierId> for Uuid {
    fn from(id: SupplierId) -> Self {
        id.0
    }
}

impl fmt::Display for SupplierId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The fields of a supplier a person sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupplierField {
    Name,
    Note,
}

impl SupplierField {
    /// Every field, in the order a change lists those that differ.
    pub const ALL: [Self; 2] = [Self::Name, Self::Note];
}

/// Why a supplier is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupplierDefinitionOutcome {
    /// `invalid_name`: the text is not a name.
    InvalidName,
    /// `invalid_note`: the text is not a note.
    InvalidNote,
}

impl SupplierDefinitionOutcome {
    /// The field the refusal is about.
    pub fn field(self) -> SupplierField {
        match self {
            Self::InvalidName => SupplierField::Name,
            Self::InvalidNote => SupplierField::Note,
        }
    }
}

/// What a supplier is defined with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierDescription {
    pub id: SupplierId,
    pub name: String,
    /// What a person noted about the supplier. Empty once trimmed, it is no note.
    pub note: Option<String>,
}

/// What a person changes of a supplier: only the fields given change. A note given as
/// `Some(None)`, or empty, is removed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SupplierChange {
    pub name: Option<String>,
    pub note: Option<Option<String>>,
}

/// The supplier once changed, with the fields whose value differs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupplierChanging {
    pub supplier: Supplier,
    pub changed_fields: Vec<SupplierField>,
}

/// Who sells articles: a name, which belongs to one supplier whatever the case of its letters, and
/// a note when a person wrote one. Never changed: a change gives another supplier.
#[derive(Debug, Clone)]
pub struct Supplier {
    id: SupplierId,
    name: Name,
    note: Option<String>,
}

/// Two suppliers are equal when every field is, the name as it is written: `Name` alone is equal
/// whatever the case of its letters.
impl PartialEq for Supplier {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && SupplierField::ALL.iter().all(|&f| self.has_same(f, other))
    }
}

impl Eq for Supplier {}

impl Supplier {
    /// The supplier a description defines, or the refusal of a name or of a note that is not one.
    /// The note is a text of several lines by the rule of the kernel (`optional_text_of`); the
    /// refusal never repeats it.
    pub fn define(
        description: SupplierDescription,
    ) -> Result<Self, Refusal<SupplierDefinitionOutcome>> {
        let name =
            Name::parse(&description.name, named::OF_A_SUPPLIER).map_err(|refusal| Refusal {
                outcome: SupplierDefinitionOutcome::InvalidName,
                message: refusal.message,
            })?;
        let note =
            optional_text_of(description.note.as_deref(), MAXIMUM_NOTE_LENGTH).map_err(|what| {
                Refusal {
                    outcome: SupplierDefinitionOutcome::InvalidNote,
                    message: format!("the note of a supplier {what}"),
                }
            })?;
        Ok(Self {
            id: description.id,
            name,
            note,
        })
    }

    pub fn id(&self) -> SupplierId {
        self.id
    }

    pub fn name(&self) -> &Name {
        &self.name
    }

    /// The note, of 1 to 2000 characters, its lines apart by a line feed.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// This supplier with the fields a change gives, and which of them differ: none when every
    /// field given has the value it had, and the supplier is then this one. Refused as a
    /// definition is.
    pub fn changed_by(
        &self,
        change: SupplierChange,
    ) -> Result<SupplierChanging, Refusal<SupplierDefinitionOutcome>> {
        let supplier = Self::define(SupplierDescription {
            id: self.id,
            name: change.name.unwrap_or_else(|| self.name.value().to_string()),
            note: change.note.unwrap_or_else(|| self.note.clone()),
        })?;
        let changed_fields: Vec<SupplierField> = SupplierField::ALL
            .into_iter()
            .filter(|&field| !self.has_same(field, &supplier))
            .collect();
        Ok(SupplierChanging {
            supplier: if changed_fields.is_empty() {
                self.clone()
            } else {
                supplier
            },
            changed_fields,
        })
    }

    fn has_same(&self, field: SupplierField, other: &Self) -> bool {
        match field {
            SupplierField::Name => self.name.value() == other.name.value(),
            SupplierField::Note => self.note == other.note,
        }
    }
}
