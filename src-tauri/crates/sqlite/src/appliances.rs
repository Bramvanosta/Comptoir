//! The appliances of Profitability on SQLite, in the table `appliance` (migration 0023), read back
//! through the domain: a row the domain refuses, a utilisation above 100 % among them, is a
//! corrupted one, whose read fails rather than give a value half read. A unit holds the lock of
//! writing from its first statement (`BEGIN IMMEDIATE`), so a read for a change is a plain read.

use comptoir_kernel::{Ratio, RatioWireForm};
use comptoir_profitability::{
    Appliance, ApplianceAddition, ApplianceDescription, ApplianceId, ApplianceReading,
    ApplianceRemoval, ApplianceRenaming, ApplianceRepository,
};
use sqlx::{Executor, Sqlite};

use crate::rows::{corrupted, id_of};
use crate::{SqliteReadUnit, SqliteStores, SqliteWriteUnit};

/// The columns of an appliance: its identifier, its name, and the two of its power and of its
/// utilisation.
type ApplianceRow = (String, String, String, String, String, String);

/// The statement that reads appliances, its columns in the order of `ApplianceRow`, followed by
/// what it is given: a literal, so that sqlx takes it as a statement written in the code.
macro_rules! select_appliances {
    ($rest:literal) => {
        concat!(
            "SELECT id, name, power_numerator, power_denominator, utilisation_numerator, ",
            "utilisation_denominator FROM appliance ",
            $rest
        )
    };
}

/// The appliance a row holds, through the domain.
fn appliance_of(row: ApplianceRow) -> Result<Appliance, sqlx::Error> {
    let (id, name, power_numerator, power_denominator, numerator, denominator) = row;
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
             utilisation_numerator, utilisation_denominator) VALUES (?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(appliance.id().to_string())
        .bind(appliance.name().value())
        .bind(appliance.folded_name())
        .bind(power.numerator)
        .bind(power.denominator)
        .bind(utilisation.numerator)
        .bind(utilisation.denominator)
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

    /// The power and the utilisation alone: the name has its own write.
    async fn replace_appliance(&mut self, appliance: &Appliance) -> Result<bool, sqlx::Error> {
        let power = RatioWireForm::of(appliance.power());
        let utilisation = RatioWireForm::of(appliance.utilisation());
        let done = sqlx::query(
            "UPDATE appliance SET power_numerator = ?, power_denominator = ?, \
             utilisation_numerator = ?, utilisation_denominator = ? WHERE id = ?",
        )
        .bind(power.numerator)
        .bind(power.denominator)
        .bind(utilisation.numerator)
        .bind(utilisation.denominator)
        .bind(appliance.id().to_string())
        .execute(self.connection())
        .await?;
        Ok(done.rows_affected() == 1)
    }

    /// The deletion is guarded by no step of a recipe using the appliance, which the write lock of
    /// the unit holds so until it ends, so an appliance in use is answered as a value; the foreign
    /// key of the steps stays the last word, as an error.
    async fn remove_appliance(&mut self, id: ApplianceId) -> Result<ApplianceRemoval, sqlx::Error> {
        let id = id.to_string();
        let done = sqlx::query(
            "DELETE FROM appliance WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM recipe_step WHERE recipe_step.appliance_id = appliance.id)",
        )
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            return Ok(ApplianceRemoval::Removed);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM appliance WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            ApplianceRemoval::UsedByAStep
        } else {
            ApplianceRemoval::UnknownAppliance
        })
    }
}
