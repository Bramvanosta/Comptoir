//! The suppliers on SQLite, in the table `supplier` (migration 0004).

use comptoir_kernel::Name;
use comptoir_purchasing::{
    Supplier, SupplierAddition, SupplierDescription, SupplierId, SupplierReading,
    SupplierReplacement, SupplierRepository,
};
use sqlx::{Executor, Sqlite};

use super::{corrupted, id_of};
use crate::{SqliteStores, SqliteWriteUnit};

type SupplierRow = (String, String, Option<String>);

/// The supplier a row holds, through the domain.
fn supplier_of((id, name, note): SupplierRow) -> Result<Supplier, sqlx::Error> {
    let description = SupplierDescription {
        id: id_of("supplier", &id)?.into(),
        name,
        note,
    };
    Supplier::define(description).map_err(|refusal| corrupted("supplier", &id, &refusal.message))
}

async fn find_by_id<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    id: SupplierId,
) -> Result<Option<Supplier>, sqlx::Error> {
    let row: Option<SupplierRow> =
        sqlx::query_as("SELECT id, name, note FROM supplier WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(executor)
            .await?;
    row.map(supplier_of).transpose()
}

/// The supplier whose name is this one, whatever the case of its letters.
pub(super) async fn find_by_name<'c>(
    executor: impl Executor<'c, Database = Sqlite>,
    name: &Name,
) -> Result<Option<Supplier>, sqlx::Error> {
    let row: Option<SupplierRow> =
        sqlx::query_as("SELECT id, name, note FROM supplier WHERE folded_name = ?")
            .bind(name.folded())
            .fetch_optional(executor)
            .await?;
    row.map(supplier_of).transpose()
}

impl SupplierReading for SqliteWriteUnit {
    type Error = sqlx::Error;

    async fn find_supplier(&self, id: SupplierId) -> Result<Option<Supplier>, sqlx::Error> {
        find_by_id(self.pool(), id).await
    }

    async fn find_supplier_by_name(&self, name: &Name) -> Result<Option<Supplier>, sqlx::Error> {
        find_by_name(self.pool(), name).await
    }

    async fn list_suppliers(&self) -> Result<Vec<Supplier>, sqlx::Error> {
        let rows: Vec<SupplierRow> = sqlx::query_as("SELECT id, name, note FROM supplier")
            .fetch_all(self.pool())
            .await?;
        rows.into_iter().map(supplier_of).collect()
    }
}

/// The write lock of the unit keeps the supplier from any other change.
impl SupplierRepository for SqliteStores {
    type Error = sqlx::Error;

    async fn find_supplier_for_change(
        &mut self,
        id: SupplierId,
    ) -> Result<Option<Supplier>, sqlx::Error> {
        find_by_id(self.connection(), id).await
    }

    /// A name already used is answered by the unique constraint as a value, the statement doing
    /// nothing (`ON CONFLICT DO NOTHING`), so the unit goes on.
    async fn add_supplier(&mut self, supplier: &Supplier) -> Result<SupplierAddition, sqlx::Error> {
        let done = sqlx::query(
            "INSERT INTO supplier (id, name, folded_name, note) VALUES (?, ?, ?, ?) \
             ON CONFLICT (folded_name) DO NOTHING",
        )
        .bind(supplier.id().to_string())
        .bind(supplier.name().value())
        .bind(supplier.name().folded())
        .bind(supplier.note())
        .execute(self.connection())
        .await?;
        Ok(if done.rows_affected() == 1 {
            SupplierAddition::Added
        } else {
            SupplierAddition::NameAlreadyUsed
        })
    }

    /// The update is guarded by the name being free, and the write lock of the unit holds it free
    /// until the unit ends, so a name used is answered as a value. The unique constraint stays the
    /// last word, as an error: it fails the unit only when the guard is at fault.
    async fn replace_supplier(
        &mut self,
        supplier: &Supplier,
    ) -> Result<SupplierReplacement, sqlx::Error> {
        let id = supplier.id().to_string();
        let done = sqlx::query(
            "UPDATE supplier SET name = ?, folded_name = ?, note = ? WHERE id = ? AND NOT EXISTS \
             (SELECT 1 FROM supplier AS other WHERE other.folded_name = ? AND other.id <> ?)",
        )
        .bind(supplier.name().value())
        .bind(supplier.name().folded())
        .bind(supplier.note())
        .bind(&id)
        .bind(supplier.name().folded())
        .bind(&id)
        .execute(self.connection())
        .await?;
        if done.rows_affected() == 1 {
            return Ok(SupplierReplacement::Replaced);
        }
        let (exists,): (bool,) =
            sqlx::query_as("SELECT EXISTS (SELECT 1 FROM supplier WHERE id = ?)")
                .bind(&id)
                .fetch_one(self.connection())
                .await?;
        Ok(if exists {
            SupplierReplacement::NameAlreadyUsed
        } else {
            SupplierReplacement::UnknownSupplier
        })
    }

    async fn remove_supplier(&mut self, id: SupplierId) -> Result<bool, sqlx::Error> {
        let done = sqlx::query("DELETE FROM supplier WHERE id = ?")
            .bind(id.to_string())
            .execute(self.connection())
            .await?;
        Ok(done.rows_affected() == 1)
    }
}
