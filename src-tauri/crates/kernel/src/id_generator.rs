use uuid::Uuid;

/// What gives the identifier of a new object, or of a new entry of the change journal. A use case
/// is given one, so that a test fixes the identifiers.
pub trait IdGenerator: Send + Sync {
    /// A UUID nothing has.
    fn new_id(&self) -> Uuid;
}
