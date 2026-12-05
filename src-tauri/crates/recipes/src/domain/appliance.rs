use comptoir_kernel::Name;

identifier!(
    /// The identifier of an appliance of the venue, as Profitability gives it: a step knows an
    /// appliance by it.
    ApplianceId
);

/// An appliance of the venue as a step reads it: its identifier and its name as it is written
/// now, which Profitability answers through the port of the appliances, so that a step shows the
/// name its appliance has today. Equal to another when its identifier is and its name, as
/// written.
#[derive(Debug, Clone)]
pub struct Appliance {
    pub id: ApplianceId,
    pub name: Name,
}

impl PartialEq for Appliance {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.name.value() == other.name.value()
    }
}

impl Eq for Appliance {}
