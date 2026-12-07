use serde::{Deserialize, Serialize};
use specta::Type;
use uuid::Uuid;

/// What kind of thing a deletion to undo removed: what a screen deletes behind its banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum DeletedKind {
    Article,
    Variant,
    Offer,
    PurchasePrice,
    Supplier,
    Recipe,
    Component,
    Step,
    FixedCharge,
    /// The sale of a product on a channel, which stopping selling it removed.
    Sale,
}

/// The deletion "Annuler" undoes: the kind of what it removed and its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeletionToUndo {
    pub kind: DeletedKind,
    pub id: Uuid,
}

/// Why the undo of a deletion is refused: nothing to undo (it is back already), its name taken
/// since, what it belongs to or names gone since, its place taken since, or an entry of the
/// journal that does not hold what it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum UndoReason {
    NothingToUndo,
    NameTaken,
    Gone,
    PlaceTaken,
    Unreadable,
}

/// The reason of a refused undo, which the screen says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeletionNotUndone {
    pub reason: UndoReason,
}
