//! What a work reads of the entries it recorded, to keep it beside them (CPT-16.2): their time,
//! their station, their write and their objects. Examples of a fictional tea room.

use std::sync::Arc;

use comptoir_journal::testing::contract::{example_station, time};
use comptoir_journal::testing::{AdvancingClock, IdsInOrder};
use comptoir_journal::{
    Actor, ChangeAction, ChangeRecorder, FieldChange, ObjectChange, Source, WriteId,
};
use serde_json::json;
use uuid::Uuid;

fn created(kind: &str, id: &str) -> ObjectChange {
    ObjectChange {
        object_kind: kind.to_string(),
        object_id: id.to_string(),
        action: ChangeAction::Created,
        fields: vec![FieldChange::created("name", json!("Thé exemple"))],
    }
}

#[test]
fn a_work_reads_the_time_the_station_the_write_and_the_objects_of_its_entries() {
    // A clock a second ahead at each reading: read twice, the entries would not share the time.
    let recorder = ChangeRecorder::new(
        Arc::new(AdvancingClock::from(time("2026-12-04T15:40:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let mut entries = recorder.entries_for(&Actor::Person);

    let before_any = entries.write();
    let at = entries.time();
    entries.record(created("article", "a-1"));
    let first = entries.write();
    entries.record_lead(created("recipe", "r-1"));
    entries.record(created("article", "a-1"));
    let lead = entries.write();
    let objects: Vec<(String, String)> = entries
        .made()
        .iter()
        .map(|entry| {
            (
                entry.object_kind().to_string(),
                entry.object_id().to_string(),
            )
        })
        .collect();
    let station = entries.station();
    let kept = entries
        .into_entries()
        .unwrap_or_else(|r| panic!("{}", r.message));

    let id = |n: u128| WriteId::new(Uuid::from_u128(n));
    assert_eq!(before_any, None);
    assert_eq!(at, time("2026-12-04T15:40:00Z"));
    assert!(kept.iter().all(|entry| entry.happened_at() == at));
    assert_eq!(first, Some(id(1)));
    assert_eq!(lead, Some(id(2)));
    assert!(kept.iter().all(|entry| entry.write() == lead));
    assert_eq!(
        objects,
        [("article", "a-1"), ("recipe", "r-1"), ("article", "a-1")]
            .map(|(kind, id)| (kind.to_string(), id.to_string()))
    );
    assert_eq!(station, example_station());
}

/// CPT-29.4: a use case whose writes always start from a source says it itself, so that no caller
/// can forget it: every entry of the unit holds it, those recorded before as those after.
#[test]
fn a_work_that_says_its_writes_start_from_an_invoice_gives_that_source_to_every_entry() {
    let recorder = ChangeRecorder::new(
        Arc::new(AdvancingClock::from(time("2026-12-04T15:40:00Z"))),
        Arc::new(IdsInOrder::default()),
        example_station(),
    );
    let mut entries = recorder.entries_for(&Actor::Person);

    entries.record(created("article", "a-1"));
    entries.from_source(Source::Invoice);
    entries.record_lead(created("invoice", "i-1"));
    let made: Vec<Option<Source>> = entries.made().iter().map(|e| e.source()).collect();
    let kept = entries
        .into_entries()
        .unwrap_or_else(|r| panic!("{}", r.message));

    assert_eq!(made, [Some(Source::Invoice), Some(Source::Invoice)]);
    assert!(kept.iter().all(|e| e.source() == Some(Source::Invoice)));
}
