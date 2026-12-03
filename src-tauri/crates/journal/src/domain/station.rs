use uuid::Uuid;

/// The identifier of a station: the installation of Comptoir on one machine, made at the first
/// opening of its database and kept. Each entry names the station it was written on, so that a
/// later synchronisation tells the entries of two stations apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StationId(Uuid);

impl StationId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn uuid(self) -> Uuid {
        self.0
    }
}
