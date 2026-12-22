/// The colour of a venue, one of a set of eight (decisions.md, "The choices of the tickets of M4",
/// choice 20): the logo is an icon in white on it, and the PDF dossier takes it for its cover, its
/// rules and its charts. Each is dark enough for white on it at a contrast of 4.5 at least, and for
/// its grey, printed in black and white, to stay visible against the white of the page. The plum
/// is the first, and the colour of a venue that has none. The tokens `venue-<key>` of Prune A hold
/// the same values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VenueColour {
    Plum,
    Raspberry,
    Brick,
    Caramel,
    Olive,
    Forest,
    Teal,
    Navy,
}

impl VenueColour {
    /// The set, in the order it is offered.
    pub const ALL: [Self; 8] = [
        Self::Plum,
        Self::Raspberry,
        Self::Brick,
        Self::Caramel,
        Self::Olive,
        Self::Forest,
        Self::Teal,
        Self::Navy,
    ];

    /// The colour of a venue that has none: the plum.
    pub const OF_A_VENUE_WITHOUT_ONE: Self = Self::Plum;

    /// The colour that has the key, or none.
    pub fn of(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|colour| colour.key() == key)
    }

    /// The key it is kept and sent by, the name of its token without `venue-`: `plum`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Plum => "plum",
            Self::Raspberry => "raspberry",
            Self::Brick => "brick",
            Self::Caramel => "caramel",
            Self::Olive => "olive",
            Self::Forest => "forest",
            Self::Teal => "teal",
            Self::Navy => "navy",
        }
    }

    /// Its red, green and blue in sRGB, 0 to 255.
    pub fn rgb(self) -> [u8; 3] {
        match self {
            Self::Plum => [0x5b, 0x23, 0x50],
            Self::Raspberry => [0xa3, 0x29, 0x4f],
            Self::Brick => [0xa0, 0x36, 0x1c],
            Self::Caramel => [0x8a, 0x5a, 0x12],
            Self::Olive => [0x5e, 0x61, 0x18],
            Self::Forest => [0x2e, 0x6b, 0x45],
            Self::Teal => [0x13, 0x6a, 0x73],
            Self::Navy => [0x2a, 0x4f, 0x8f],
        }
    }

    /// Its value as a page writes it: `#5b2350`.
    pub fn hex(self) -> String {
        let [red, green, blue] = self.rgb();
        format!("#{red:02x}{green:02x}{blue:02x}")
    }
}
