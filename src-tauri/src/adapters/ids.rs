use comptoir_kernel::IdGenerator;
use uuid::Uuid;

/// The generator of identifiers of the core: UUID v7, a time to the millisecond and random bits,
/// so that two stations never make the same. Within the process they are made in increasing
/// order, also several in one millisecond (uuid's `now_v7` counts within it).
pub struct UuidV7Generator;

impl IdGenerator for UuidV7Generator {
    fn new_id(&self) -> Uuid {
        Uuid::now_v7()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn ac5_identifiers_made_one_after_the_other_are_all_different_uuids_v7() {
        let ids: Vec<Uuid> = (0..100_000).map(|_| UuidV7Generator.new_id()).collect();
        let versions: HashSet<usize> = ids.iter().map(Uuid::get_version_num).collect();
        assert_eq!(versions, HashSet::from([7]));
        let different: HashSet<&Uuid> = ids.iter().collect();
        assert_eq!(different.len(), ids.len(), "an identifier is made twice");
    }

    #[tokio::test]
    async fn ac4_the_station_made_at_the_first_opening_is_a_uuid_v7_kept_after() {
        let folder = tempfile::TempDir::new().expect("a temporary folder");
        let database = comptoir_sqlite::Database::open(folder.path())
            .await
            .expect("the first opening");
        let first = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        database.close().await;
        let database = comptoir_sqlite::Database::open(folder.path())
            .await
            .expect("the second opening");
        let again = database
            .station(&UuidV7Generator)
            .await
            .expect("the station");
        assert_eq!(first.uuid().get_version_num(), 7);
        assert_eq!(again, first);
    }
}
