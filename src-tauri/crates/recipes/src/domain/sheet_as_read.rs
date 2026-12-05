//! A sheet of a recipe as a reading read it: each part as written, and for the name, the name of
//! each component and the text of each step, what the reading proposes in its place (decisions.md,
//! "The reading of a sheet proposes", 2026-12-05). The core reads every number and checks every
//! time against what was written.

/// What the photo shows, as the reading says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhotoShows {
    /// A recipe, read below.
    ARecipe,
    /// Something else than a recipe.
    NotARecipe,
    /// Nothing the reading could make out.
    Nothing,
}

/// A part of the sheet as written, and what the reading proposes in its place: `Recette brioche`
/// written, `Brioche` proposed. Either may be none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReadAndProposed {
    pub written: Option<String>,
    pub proposed: Option<String>,
}

impl ReadAndProposed {
    /// A part taken as written, nothing proposed in its place.
    pub fn as_written(written: &str) -> Self {
        Self {
            written: Some(written.to_string()),
            proposed: None,
        }
    }

    /// A part as written and what the reading proposes in its place.
    pub fn proposing(written: &str, proposed: &str) -> Self {
        Self {
            written: Some(written.to_string()),
            proposed: Some(proposed.to_string()),
        }
    }

    /// What the draft keeps: the proposal, or else what was written, trimmed; none when both are
    /// empty.
    pub fn kept(&self) -> Option<&str> {
        fn given(text: Option<&str>) -> Option<&str> {
            text.map(str::trim).filter(|text| !text.is_empty())
        }
        given(self.proposed.as_deref()).or_else(|| given(self.written.as_deref()))
    }
}

/// A line of a component as the reading read it: its text as written, and its parts as the
/// reading split them, each a text the core reads. The reading reads no number itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LineAsRead {
    /// The line as written on the sheet, which the screen quotes.
    pub written: String,
    /// The quantity as written, `250`, `1/2`, `1,5`; none when the line gives none.
    pub quantity: Option<String>,
    /// The unit as written, `g`, `cl`, `sachet`; none when the line gives none.
    pub unit: Option<String>,
    /// What the line names, an ingredient or a recipe, as written, and as the reading proposes
    /// it: a known name, or the name of a new article with its capital (`farine` read, `Farine`).
    pub name: ReadAndProposed,
    /// What follows the name, `fondu`, `tamisée`, `dont 25 g pour la cuisson`.
    pub note: Option<String>,
    /// Whether the reading could make the line out.
    pub is_legible: bool,
}

/// A time of a step as the reading read it: the words of the sheet it comes from (`1 h à 1 h 15`),
/// and the whole minutes it proposes (`75`), which the core checks against those words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeAsRead {
    pub written: String,
    pub minutes: i64,
}

/// The appliance of a step as the reading names it (`Pétrin`, `Four ventilé`), and its time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplianceAsRead {
    pub name: String,
    pub time: TimeAsRead,
}

/// A step as the reading read it: its text as written and as a sentence of a technical sheet, and
/// its times sorted: working, resting, and an appliance with its time.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StepAsRead {
    pub text: ReadAndProposed,
    pub working: Option<TimeAsRead>,
    pub resting: Option<TimeAsRead>,
    pub appliance: Option<ApplianceAsRead>,
}

/// A sheet of a recipe as the reading read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetAsRead {
    pub shows: PhotoShows,
    /// The name as written (`Recette brioche`) and the name of the recipe alone (`Brioche`).
    pub name: ReadAndProposed,
    /// The yield as written, `2 cakes`, `24 pièces`, `1,2 kg`.
    pub r#yield: Option<String>,
    /// The category the reading proposes, a known one or a new one; none when it proposes none.
    pub category: Option<String>,
    pub lines: Vec<LineAsRead>,
    pub steps: Vec<StepAsRead>,
}
