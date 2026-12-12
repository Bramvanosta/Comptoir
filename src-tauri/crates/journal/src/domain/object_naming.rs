/// A field of an object that holds the identifier of another object, of a kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reference {
    pub field: &'static str,
    pub kind: &'static str,
}

/// A field of an object that holds the identifier of another object whose kind another field of
/// the object tells: the product of a sale, a recipe or an article as its `productKind` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToldReference {
    pub field: &'static str,
    /// The field that tells the kind of the object referred to.
    pub kind_field: &'static str,
    /// Each value of `kind_field`, with the kind of object it tells.
    pub kinds: &'static [(&'static str, &'static str)],
}

impl ToldReference {
    /// The kind of object a value of `kind_field` tells, if it tells one.
    pub(crate) fn kind_told(&self, value: &str) -> Option<&'static str> {
        self.kinds
            .iter()
            .find(|(told, _)| *told == value)
            .map(|(_, kind)| *kind)
    }
}

/// How the entries of one kind of object tell its name: by a field of its own, or by the names of
/// the objects some of its fields refer to, in that order. The journal reads both from its
/// entries, never from the tables of the objects, so an object renamed or deleted since keeps the
/// name it had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectNaming {
    /// The object has a name of its own among its fields: an article, a recipe.
    ItsField(&'static str),
    /// The object has none and is named by the objects its fields refer to: an offer, a step.
    TheObjectsItRefersTo(&'static [Reference]),
    /// The object has none and is named by the objects its fields refer to, then by the one a
    /// field refers to whose kind another field tells: a sale, by its channel, then by its product.
    TheObjectsItRefersToThenOfAToldKind(&'static [Reference], ToldReference),
    /// The object has none and is named by the objects the first fields refer to, then by those
    /// the second fields refer to after the entry and just before it, a reference that an entry
    /// may change: a step, by its recipe, then by its appliance after and before. Each object
    /// referred to is named as it was at the entry; one referred to by no value is left out.
    TheObjectsItRefersToThenBeforeAndAfter(&'static [Reference], &'static [Reference]),
    /// The object has none and is named by the objects its fields refer to, then by each object
    /// one of those fields referred to just before the entry when the entry changed it: an offer
    /// moved, by its article and its supplier, then by the article it left; a component pointed at
    /// another article, by its recipe and its article, then by the article it named before. An
    /// entry that changes no reference is named as `TheObjectsItRefersTo` names it.
    TheObjectsItRefersToThenThoseItLeft(&'static [Reference]),
}

impl ObjectNaming {
    /// The fields whose values name an object of the kind.
    pub(crate) fn fields(&self) -> Vec<&'static str> {
        match self {
            Self::ItsField(field) => vec![field],
            Self::TheObjectsItRefersTo(references)
            | Self::TheObjectsItRefersToThenThoseItLeft(references) => {
                references.iter().map(|reference| reference.field).collect()
            }
            Self::TheObjectsItRefersToThenOfAToldKind(references, told) => references
                .iter()
                .map(|reference| reference.field)
                .chain([told.field, told.kind_field])
                .collect(),
            Self::TheObjectsItRefersToThenBeforeAndAfter(references, changing) => references
                .iter()
                .chain(changing.iter())
                .map(|reference| reference.field)
                .collect(),
        }
    }

    /// The fields whose values just before the entry name an object of the kind too.
    pub(crate) fn fields_before(&self) -> Vec<&'static str> {
        match self {
            Self::TheObjectsItRefersToThenBeforeAndAfter(_, changing)
            | Self::TheObjectsItRefersToThenThoseItLeft(changing) => {
                changing.iter().map(|reference| reference.field).collect()
            }
            Self::ItsField(_)
            | Self::TheObjectsItRefersTo(_)
            | Self::TheObjectsItRefersToThenOfAToldKind(..) => Vec::new(),
        }
    }
}

/// How one kind of object is named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindNaming {
    pub kind: &'static str,
    pub naming: ObjectNaming,
}

/// How each kind of object is named, composed where the contexts that own them meet; a kind that
/// is not listed is named by nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectNamings(pub &'static [KindNaming]);

impl ObjectNamings {
    /// How the kind is named, if it is.
    pub fn of_kind(&self, kind: &str) -> Option<ObjectNaming> {
        self.0
            .iter()
            .find(|named| named.kind == kind)
            .map(|named| named.naming)
    }
}

/// One object an entry is named by, with the name the journal held for it then, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectName {
    pub kind: String,
    pub id: String,
    /// Nothing when no entry recorded until then holds the name.
    pub name: Option<String>,
}
