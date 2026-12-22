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
    /// An amount of a fixed charge, removed alone.
    FixedChargeAmount,
    /// A dated value of the target hourly rate, removed alone.
    TargetHourlyRate,
    /// A dated value of the production hours, removed alone.
    ProductionHours,
    /// A dated value of the price of the kWh, removed alone.
    KwhPrice,
    /// A packaging of a product on a channel, removed alone.
    Packaging,
    /// A channel that sold nothing (CPT-16.20).
    Channel,
    /// An appliance no step used (CPT-16.20).
    Appliance,
    /// A sale of the forecast (CPT-27.21).
    ForecastSale,
    /// A charge of the forecast, with its dated changes (CPT-27.22).
    ForecastCharge,
    /// A person of the staff of the forecast (CPT-27.22).
    ForecastStaffMember,
    /// An investment of the forecast (CPT-27.32).
    ForecastInvestment,
    /// A loan or an aid of the forecast (CPT-27.32).
    ForecastFinancing,
    /// A scenario of the forecast, with its changes (CPT-27.24).
    ForecastScenario,
    /// A change removed from a scenario of the forecast, by its own identifier (CPT-27.24).
    ForecastScenarioChange,
}

/// The deletion "Annuler" undoes: the kind of what it removed and its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeletionToUndo {
    pub kind: DeletedKind,
    pub id: Uuid,
}

/// Why the undo of a deletion or of a write is refused: nothing to undo (it is back already, or
/// undone already), its name taken since, what it belongs to or names gone since, its place taken
/// since, an entry of the journal that does not hold what it needs, a later write that changed one
/// of its objects (`changed_since`, undone first), a write of the system (`not_undoable`), or the
/// rules of what it would write back, which what changed since no longer meets
/// (`refused_since`): an article used since, a recipe sold since.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum UndoReason {
    NothingToUndo,
    NameTaken,
    Gone,
    PlaceTaken,
    Unreadable,
    ChangedSince,
    NotUndoable,
    RefusedSince,
}

/// The reason of a refused undo, and its sentence as the core writes it, which the screen says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeletionNotUndone {
    pub reason: UndoReason,
    /// `Son nom a été pris depuis.`
    pub said: String,
}

/// The reason of a refused undo of a write, and its sentence as the core writes it, which the
/// screen says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct WriteNotUndone {
    pub reason: UndoReason,
    /// `Ce qu'il touche a été utilisé depuis : il ne s'annule plus.`
    pub said: String,
}
