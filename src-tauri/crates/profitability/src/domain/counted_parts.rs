//! The parts of a full cost the station counts beside its material, which every cost counts: its
//! labour, its energy and its share of the workshop, each chosen in Réglages (Q-405, Q-1006,
//! decided on 2026-12-16). A part not counted is still computed, and shown out of the cost: the
//! full cost, the margin and its rate count only the parts counted. The costs of a channel, its
//! packaging and its flat amount, are no part of a recipe and always count.

/// Which of the labour, the energy and the share of the workshop the costs count; the material is
/// always counted, alone when none of the three is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CountedParts {
    pub labour: bool,
    pub energy: bool,
    pub workshop: bool,
}

impl CountedParts {
    /// Every part counted: what a station that chose nothing counts.
    pub const ALL: Self = Self {
        labour: true,
        energy: true,
        workshop: true,
    };

    /// The material alone, none of the three other parts counted.
    pub const MATERIAL_ALONE: Self = Self {
        labour: false,
        energy: false,
        workshop: false,
    };

    /// The same parts, labour left out.
    #[must_use]
    pub const fn without_labour(self) -> Self {
        Self {
            labour: false,
            ..self
        }
    }

    /// The same parts, energy left out.
    #[must_use]
    pub const fn without_energy(self) -> Self {
        Self {
            energy: false,
            ..self
        }
    }

    /// The same parts, the share of the workshop left out.
    #[must_use]
    pub const fn without_workshop(self) -> Self {
        Self {
            workshop: false,
            ..self
        }
    }

    /// Whether every part is counted.
    pub const fn counts_every_part(self) -> bool {
        self.labour && self.energy && self.workshop
    }
}

impl Default for CountedParts {
    fn default() -> Self {
        Self::ALL
    }
}
