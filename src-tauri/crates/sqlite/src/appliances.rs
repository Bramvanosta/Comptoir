//! The appliances of Profitability on SQLite, in the table `appliance` (migrations 0023 and 0041,
//! its icon), read back
//! through the domain: a row the domain refuses, a utilisation above 100 % among them, is a
//! corrupted one, whose read fails rather than give a value half read. A unit holds the lock of
//! writing from its first statement (`BEGIN IMMEDIATE`), so a read for a change is a plain read.

use comptoir_kernel::{Ratio, RatioWireForm};
use comptoir_profitability::{
    Appliance, ApplianceAddition, ApplianceDescription, ApplianceId, ApplianceReading,
    ApplianceRenaming, ApplianceRepository, ICON_OF_AN_APPLIANCE,
};
use sqlx::{Executor, Sqlite};

use crate::rows::{corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of an appliance: its identifier, its name, the two of its power and of its
/// utilisation, and its icon.
type ApplianceRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    Option<String>,
);

/// The statement that reads appliances, its columns in the order of `ApplianceRow`, followed by
/// what it is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_appliances {
    ($rest:literal) => {
        concat!(
            "SELECT id, name, power_numerator, power_denominator, utilisation_numerator, ",
            "utilisation_denominator, icon FROM appliance ",
            $rest
        )
    };
}

/// The appliance a row holds, through the domain.
fn appliance_of(row: ApplianceRow) -> Result<Appliance, sqlx::Error> {
    let (id, name, power_numerator, power_denominator, numerator, denominator, icon) = row;
    // The identifier first: a failure that names the appliance names an identifier the domain
    // takes, never the text of a row kept past the checks.
    let id: ApplianceId = id_of("appliance", &id)?.into();
    let said = |why: &str| corrupted("appliance", &id.to_string(), why);
    let ratio = |numerator: String, denominator: String, what: &str| -> Result<Ratio, _> {
        RatioWireForm {
            numerator,
            denominator,
        }
        .read()
        .map_err(|refusal| said(&format!("{what}: {}", refusal.message)))
    };
    let power = ratio(power_numerator, power_denominator, "its power")?;
    let utilisation = ratio(numerator, denominator, "its utilisation")?;
    let description = ApplianceDescription {
        id,
        name,
        power,
        utilisation: Some(utilisation),
        // Null only between the migration that made the column and the icons given after it: the
        // domain then gives the one the name suggests, as they are given.
        icon,
    };
    Appliance::define(description).map_err(|refusal| said(&refusal.message))
}

async fn every_appliance<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
) -> Result<Vec<Appliance>, sqlx::Error> {
    let rows: Vec<ApplianceRow> = sqlx::query_as(select_appliances!(""))
        .fetch_all(executor)
        .await?;
    rows.into_iter().map(appliance_of).collect()
}

impl ApplianceReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn list_appliances(&self) -> Result<Vec<Appliance>, sqlx::Error> {
        every_appliance(self.pool()).await
    }
}

/// The appliances read at each call, outside any unit.
impl ApplianceReading for SqliteReadUnit {
    type Error = sqlx::Error;

    async fn list_appliances(&self) -> Result<Vec<Appliance>, sqlx::Error> {
        every_appliance(self.pool()).await
    }
}

/// The write lock of the unit keeps the appliances from any other change.
impl ApplianceRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_appliance_for_change(
        &mut self,
        id: ApplianceId,
    ) -> Result<Option<Appliance>, sqlx::Error> {
        let row: Option<ApplianceRow> = sqlx::query_as(select_appliances!("WHERE id = ?"))
            .bind(id.to_string())
            .fetch_optional(self.connection())
            .await?;
        row.map(appliance_of).transpose()
    }

    async fn every_appliance_for_change(&mut self) -> Result<Vec<Appliance>, sqlx::Error> {
        every_appliance(self.connection()).await
    }

    /// A name already used, whatever its accents and case, is answered by the unique constraint
    /// on the folded name as a value, the statement doing nothing (`ON CONFLICT (folded_name) DO
    /// NOTHING`), so the unit goes on. An identifier another appliance has is a failure.
    async fn add_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> Result<ApplianceAddition, sqlx::Error> {
        let power = RatioWireForm::of(appliance.power());
        let utilisation = RatioWireForm::of(appliance.utilisation());
        let done = sqlx::query(
            "INSERT INTO appliance (id, name, folded_name, power_numerator, power_denominator, \
             utilisation_numerator, utilisation_denominator, icon) VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(appliance.id().to_string())
        .bind(appliance.name().value())
        .bind(appliance.folded_name())
        .bind(power.numerator)
        .bind(power.denominator)
        .bind(utilisation.numerator)
        .bind(utilisation.denominator)
        .bind(appliance.icon().as_str())
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            ApplianceAddition::Added
        } else {
            ApplianceAddition::NameAlreadyUsed
        })
    }

    /// The update is guarded by the name being free, and the write lock of the unit holds it free
    /// until the unit ends, so a name used is answered as a value. The unique constraint stays the
    /// last word, as an error: it fails the unit only when the guard is at fault.
    async fn rename_appliance(
        &mut self,
        appliance: &Appliance,
    ) -> Result<ApplianceRenaming, sqlx::Error> {
        let id = appliance.id().to_string();
        let folded_name = appliance.folded_name();
        let done = sqlx::query(
            "UPDATE appliance SET name = ?, folded_name = ? WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM appliance AS other WHERE other.folded_name = ? AND other.id <> ?)",
        )
        .bind(appliance.name().value())
        .bind(&folded_name)
        .bind(&id)
        .bind(&folded_name)
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            return Ok(ApplianceRenaming::Renamed);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM appliance WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            ApplianceRenaming::NameAlreadyUsed
        } else {
            ApplianceRenaming::UnknownAppliance
        })
    }

    /// The power, the utilisation and the icon: the name has its own write.
    async fn replace_appliance(&mut self, appliance: &Appliance) -> Result<bool, sqlx::Error> {
        let power = RatioWireForm::of(appliance.power());
        let utilisation = RatioWireForm::of(appliance.utilisation());
        let done = sqlx::query(
            "UPDATE appliance SET power_numerator = ?, power_denominator = ?, \
             utilisation_numerator = ?, utilisation_denominator = ?, icon = ? WHERE id = ?",
        )
        .bind(power.numerator)
        .bind(power.denominator)
        .bind(utilisation.numerator)
        .bind(utilisation.denominator)
        .bind(appliance.icon().as_str())
        .bind(appliance.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    /// An appliance a step of a recipe uses fails on the foreign key of the steps, as an error:
    /// the steps are Recipes', which this store does not read.
    async fn remove_appliance(&mut self, id: ApplianceId) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM appliance WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}

/// Gives each appliance kept without an icon, one kept before its column (migration 41), the icon
/// its name suggests, or the flame, in one unit: run as the database opens after its migrations
/// and as an import brings an export to the current schema. Changes nothing of an appliance that
/// has one, and journals nothing: no person changed the appliance. Does nothing when the table has
/// no such column, as under the migrations of a test.
pub(crate) async fn give_each_appliance_its_icon(
    connection: &mut sqlx::SqliteConnection,
) -> Result<(), sqlx::Error> {
    use sqlx::Connection;

    let mut unit = connection.begin().await?;
    let has_the_column: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pragma_table_info('appliance') WHERE name = 'icon')",
    )
    .fetch_one(&mut *unit)
    .await?;
    if !has_the_column {
        return Ok(());
    }
    let without: Vec<(String, String)> =
        sqlx::query_as("SELECT id, name FROM appliance WHERE icon IS NULL")
            .fetch_all(&mut *unit)
            .await?;
    for (id, name) in without {
        let icon = comptoir_icons::suggested_for(&name)
            .map_or(ICON_OF_AN_APPLIANCE, comptoir_icons::IconKey::as_str);
        sqlx::query("UPDATE appliance SET icon = ? WHERE id = ?")
            .bind(icon)
            .bind(&id)
            .execute(&mut *unit)
            .await?;
    }
    unit.commit().await
}
