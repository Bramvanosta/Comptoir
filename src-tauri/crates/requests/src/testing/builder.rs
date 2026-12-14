//! The builder of a request, valid as it is.

use chrono::{DateTime, Utc};
use comptoir_journal::WriteId;
use comptoir_journal::testing::contract::{example_station, time};
use uuid::Uuid;

use crate::{Asked, JournalObject, Request, RequestId, RequestState};

/// The identifier of an example request: `0x…0e00` plus `number`.
pub fn a_request_id(number: u16) -> RequestId {
    Uuid::from_u128(0x0000_0000_0000_4000_8000_0000_0000_0e00 + u128::from(number)).into()
}

/// The identifier of an example write: `0x…0f00` plus `number`.
pub fn a_write_id(number: u16) -> WriteId {
    WriteId::new(Uuid::from_u128(
        0x0000_0000_0000_4000_8000_0000_0000_0f00 + u128::from(number),
    ))
}

/// The example recipe, `0x…0a01`, whose deletion the example request asks.
pub fn an_example_recipe() -> JournalObject {
    JournalObject {
        kind: "recipe".to_string(),
        id: "00000000-0000-4000-8000-000000000a01".to_string(),
    }
}

/// An example request, valid as it is: the deletion of the example recipe asked by `Assistant
/// exemple` on the example station on 4 December 2026 at 15:40, journaled in the write
/// `a_write_id(1)`, checked on an empty journal, waiting, under the identifier `a_request_id(1)`.
/// `a_request().with_id(a_request_id(2)).asking(asked).build()` gives it its own fields.
pub fn a_request() -> RequestBuilder {
    RequestBuilder {
        request: Request {
            id: a_request_id(1),
            asked_by: "Assistant exemple".to_string(),
            station: example_station(),
            asked_at: time("2026-12-04T15:40:00Z"),
            asked_in: a_write_id(1),
            asked_after: 0,
            asks: Asked::Deletion {
                object: an_example_recipe(),
            },
            objects: vec![an_example_recipe()],
            named: Vec::new(),
            referenced: Vec::new(),
            state: RequestState::Waiting,
        },
    }
}

pub struct RequestBuilder {
    request: Request,
}

impl RequestBuilder {
    pub fn with_id(mut self, id: RequestId) -> Self {
        self.request.id = id;
        self
    }

    pub fn asked_by(mut self, name: &str) -> Self {
        self.request.asked_by = name.to_string();
        self
    }

    pub fn asked_at(mut self, at: DateTime<Utc>) -> Self {
        self.request.asked_at = at;
        self
    }

    pub fn asked_in(mut self, write: WriteId) -> Self {
        self.request.asked_in = write;
        self
    }

    /// What it asks, and the objects and the identifiers it is about.
    pub fn asking(mut self, asks: Asked, objects: Vec<JournalObject>, named: Vec<String>) -> Self {
        self.request.asks = asks;
        self.request.objects = objects;
        self.request.named = named;
        self
    }

    /// The identifiers its operation named when it was checked.
    pub fn referencing(mut self, referenced: Vec<String>) -> Self {
        self.request.referenced = referenced;
        self
    }

    /// The last entry of the journal when it was checked.
    pub fn asked_after(mut self, recording_number: i64) -> Self {
        self.request.asked_after = recording_number;
        self
    }

    pub fn in_state(mut self, state: RequestState) -> Self {
        self.request.state = state;
        self
    }

    pub fn build(self) -> Request {
        self.request
    }
}
