//! What every adapter reads a row with: the failure of a row the domain refuses, and the
//! identifier of a row.

use uuid::Uuid;

/// The failure of a read of a row the domain refuses, naming the object, never its values.
pub(crate) fn corrupted(object: &str, id: &str, why: &str) -> sqlx::Error {
    sqlx::Error::Decode(
        format!("the {object} {id} is kept in a row the domain refuses: {why}").into(),
    )
}

/// The identifier of a row, written in lower case with hyphens, the one form the application
/// writes: any other spelling (upper case, without hyphens, braced, a URN) is a corrupted row,
/// since a read by identifier would never find it. The failure does not repeat the text.
pub(crate) fn id_of(object: &str, text: &str) -> Result<Uuid, sqlx::Error> {
    column_id_of(object, "identifier", text)
}

/// The identifier a column of a row keeps, named in the failure (`category_id`, for example)
/// without its value.
pub(crate) fn column_id_of(object: &str, column: &str, text: &str) -> Result<Uuid, sqlx::Error> {
    Uuid::parse_str(text)
        .ok()
        .filter(|id| id.hyphenated().to_string() == text)
        .ok_or_else(|| {
            sqlx::Error::Decode(
                format!("a row of the table {object} is one the domain refuses: its {column} is not a UUID")
                    .into(),
            )
        })
}
