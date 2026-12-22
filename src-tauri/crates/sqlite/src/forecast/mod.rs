//! The forecast on SQLite (CPT-27.20), in the tables of migration 0040: the forecast and its
//! months, its sales with their basket lines, their pieces and their months, its charges with their
//! dated changes and the sales a share is taken on, its staff with their hours, its investments,
//! its loans and aids, and its scenarios with their changes. Each list of the forecast is read in
//! one read transaction, so at one time, in as many statements as it has tables whatever the number
//! of its objects, and back through the domain: a row the domain refuses is a corrupted one, whose
//! read fails rather than give a value half read. An object is written with its lists in its unit,
//! and replaced by its rows removed and written again at its place. A unit holds the lock of
//! writing from its first statement (`BEGIN IMMEDIATE`), so a read for a change is a plain read.

mod charges;
mod investments;
mod sales;
mod scenarios;
mod settings;

use std::collections::HashMap;

use comptoir_forecast::{AssumptionSource, MONTHS_IN_A_YEAR, Month, OfTheMonths};
use comptoir_kernel::{Amount, Ratio, RatioWireForm};
use sqlx::query::Query;
use sqlx::sqlite::{SqliteArguments, SqliteRow};
use sqlx::{Row, Sqlite};
use uuid::Uuid;

use crate::channels::{columns_of, setting_of};
use crate::rows::{column_id_of, corrupted, id_of};

/// A statement being written, its values bound in the order of its columns.
type Statement<'q> = Query<'q, Sqlite, SqliteArguments>;

/// A ratio bound as its two columns.
fn with_ratio<'q>(statement: Statement<'q>, ratio: &Ratio) -> Statement<'q> {
    let wire = RatioWireForm::of(ratio);
    statement.bind(wire.numerator).bind(wire.denominator)
}

/// A ratio that may be none bound as its two columns, both null when it is none.
fn with_optional_ratio<'q>(statement: Statement<'q>, ratio: Option<&Ratio>) -> Statement<'q> {
    let (numerator, denominator) = columns_of(ratio);
    statement.bind(numerator).bind(denominator)
}

/// What a row of an object is read with: the object it keeps, named by its kind and its identifier
/// in the failure of a value the domain refuses, never by the value.
struct ARow<'r> {
    row: &'r SqliteRow,
    object: &'static str,
    id: Uuid,
}

impl<'r> ARow<'r> {
    /// The row of an object, its identifier read first from `column`, so that a failure names an
    /// identifier the domain takes.
    fn of(row: &'r SqliteRow, object: &'static str, column: &str) -> Result<Self, sqlx::Error> {
        let text: String = row.try_get(column)?;
        let id = id_of(object, &text)?;
        Ok(Self { row, object, id })
    }

    fn id(&self) -> Uuid {
        self.id
    }

    /// The same object read on another row of one of its lists.
    fn on(&self, row: &'r SqliteRow) -> Self {
        Self {
            row,
            object: self.object,
            id: self.id,
        }
    }

    fn corrupted(&self, why: &str) -> sqlx::Error {
        corrupted(self.object, &self.id.to_string(), why)
    }

    fn text(&self, column: &str) -> Result<String, sqlx::Error> {
        self.row.try_get(column)
    }

    fn optional_text(&self, column: &str) -> Result<Option<String>, sqlx::Error> {
        self.row.try_get(column)
    }

    fn optional_whole(&self, column: &str) -> Result<Option<i64>, sqlx::Error> {
        self.row.try_get(column)
    }

    /// A whole number of the row that is no count, a month of the year or a number of months: a
    /// corrupted row when it is none or does not fit.
    fn count(&self, column: &str) -> Result<u32, sqlx::Error> {
        let whole = self
            .optional_whole(column)?
            .ok_or_else(|| self.corrupted(&format!("its {column} is missing")))?;
        u32::try_from(whole).map_err(|_| self.corrupted(&format!("its {column} is no count")))
    }

    fn boolean(&self, column: &str) -> Result<bool, sqlx::Error> {
        let whole = self
            .optional_whole(column)?
            .ok_or_else(|| self.corrupted(&format!("its {column} is missing")))?;
        Ok(whole != 0)
    }

    fn uuid(&self, column: &str) -> Result<Uuid, sqlx::Error> {
        column_id_of(self.object, column, &self.text(column)?)
    }

    fn optional_ratio(&self, column: &str) -> Result<Option<Ratio>, sqlx::Error> {
        let numerator = self.optional_text(&format!("{column}_numerator"))?;
        let denominator = self.optional_text(&format!("{column}_denominator"))?;
        setting_of(numerator, denominator, |why| {
            self.corrupted(&format!("its {column}: {why}"))
        })
    }

    fn ratio(&self, column: &str) -> Result<Ratio, sqlx::Error> {
        self.optional_ratio(column)?
            .ok_or_else(|| self.corrupted(&format!("its {column} is missing")))
    }

    fn amount(&self, column: &str) -> Result<Amount, sqlx::Error> {
        self.ratio(column).map(Amount::of_euros)
    }

    fn optional_amount(&self, column: &str) -> Result<Option<Amount>, sqlx::Error> {
        Ok(self.optional_ratio(column)?.map(Amount::of_euros))
    }

    fn month(&self, column: &str) -> Result<Month, sqlx::Error> {
        let text = self.text(column)?;
        Month::parse(&text).ok_or_else(|| self.corrupted(&format!("its {column} is no month")))
    }

    fn source(&self) -> Result<AssumptionSource, sqlx::Error> {
        AssumptionSource::of_key(&self.text("source")?)
            .ok_or_else(|| self.corrupted("its source is not one of the domain"))
    }
}

/// The rows of the lists the objects of a table hold, by the identifier of their object, each in
/// the order it was read.
struct ByObject(HashMap<String, Vec<SqliteRow>>);

impl ByObject {
    fn of(rows: Vec<SqliteRow>, column: &str) -> Result<Self, sqlx::Error> {
        let mut by_object: HashMap<String, Vec<SqliteRow>> = HashMap::new();
        for row in rows {
            let object: String = row.try_get(column)?;
            by_object.entry(object).or_default().push(row);
        }
        Ok(Self(by_object))
    }

    /// The rows of an object, taken: none when it holds none.
    fn take(&mut self, id: Uuid) -> Vec<SqliteRow> {
        self.0.remove(&id.to_string()).unwrap_or_default()
    }
}

/// The twelve values of the months an object holds, from rows read in the order of their places,
/// or none when it holds no month; a corrupted row when it holds some but not twelve.
fn months_of<'r, T>(
    object: &ARow<'r>,
    rows: &'r [SqliteRow],
    value: impl Fn(&ARow<'r>) -> Result<T, sqlx::Error>,
) -> Result<Option<[T; MONTHS_IN_A_YEAR]>, sqlx::Error> {
    if rows.is_empty() {
        return Ok(None);
    }
    let values = rows
        .iter()
        .map(|row| value(&object.on(row)))
        .collect::<Result<Vec<T>, sqlx::Error>>()?;
    <[T; MONTHS_IN_A_YEAR]>::try_from(values)
        .map(Some)
        .map_err(|_| object.corrupted("it holds some of the twelve months, not all"))
}

/// The twelve values of the months an object must hold.
fn all_months_of<'r>(
    object: &ARow<'r>,
    rows: &'r [SqliteRow],
    column: &str,
) -> Result<OfTheMonths, sqlx::Error> {
    months_of(object, rows, |row| row.ratio(column))?
        .ok_or_else(|| object.corrupted("it holds none of its twelve months"))
}

/// The months of the first year that each hold a value or none, all twelve together: none when
/// none holds one; a corrupted row when some do and others not.
fn optional_months(
    object: &ARow<'_>,
    values: [Option<Ratio>; MONTHS_IN_A_YEAR],
    column: &str,
) -> Result<Option<OfTheMonths>, sqlx::Error> {
    if values.iter().all(Option::is_none) {
        return Ok(None);
    }
    let held: Option<Vec<Ratio>> = values.into_iter().collect();
    held.and_then(|held| OfTheMonths::try_from(held).ok())
        .map(Some)
        .ok_or_else(|| object.corrupted(&format!("its {column} are given for some months only")))
}

/// The place of a month in a table of months, 0 for the first.
fn place(at: usize) -> i64 {
    i64::try_from(at).unwrap_or(i64::MAX)
}
